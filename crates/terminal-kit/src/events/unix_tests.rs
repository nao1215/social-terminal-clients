//! A private PTY and subprocess isolate crossterm's global reader and signals.
#![expect(unsafe_code, reason = "the tests open a PTY and fork with libc")]

use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::Command;

#[test]
fn a_key_ready_with_a_resize_is_delivered_without_another_key() {
    const CHILD: &str = "TERMINAL_KIT_RESIZE_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let test = "events::unix_tests::a_key_ready_with_a_resize_is_delivered_without_another_key";
        for order in ["resize-first", "key-first"] {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", test, "--nocapture"])
                .env(CHILD, order)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "PTY child ({order}) failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        return;
    }

    let (mut master, _slave, stdin, stdout) = private_pty().unwrap();
    let mut input = Input::new().unwrap();

    // Both descriptors are ready in the same poll, in either order. No sleeps or
    // further input to accidentally wake a reader that lost the key's edge.
    let mut queue_keys = || {
        master.write_all(b"jk").unwrap();
        // Wait for the line discipline to make the bytes readable without
        // consuming them or letting crossterm take either readiness event.
        let mut fd = libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd, referring to the open PTY slave.
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 1000) }, 1);
        assert_ne!(fd.revents & libc::POLLIN, 0);
    };
    let key_first = std::env::var(CHILD).unwrap() == "key-first";
    if key_first {
        queue_keys();
    }
    // SAFETY: Input::new has installed crossterm's SIGWINCH handler.
    assert_eq!(unsafe { libc::raise(libc::SIGWINCH) }, 0);
    if !key_first {
        queue_keys();
    }
    let events: Vec<_> = (0..3)
        .filter_map(|_| input.next(Duration::ZERO).unwrap())
        .collect();
    // An idle timeout must leave the reader able to wake on later input,
    // including a character whose UTF-8 encoding spans several bytes.
    assert_eq!(input.next(Duration::from_millis(2)).unwrap(), None);
    // Ratatui's Terminal::clear asks for the cursor position after deleting
    // kitty images. An idle input reader must leave that reply to the query.
    let mut terminal = master.try_clone().unwrap();
    let reply = std::thread::spawn(move || {
        let mut query = [0; 4];
        terminal.read_exact(&mut query).unwrap();
        assert_eq!(&query, b"\x1b[6n");
        terminal.write_all(b"\x1b[7;12Rz").unwrap();
    });
    assert_eq!(crossterm::cursor::position().unwrap(), (11, 6));
    reply.join().unwrap();
    // The same read may leave a key in crossterm's parser, with no tty bytes
    // left to wake the readiness poll.
    assert_eq!(
        input.next(Duration::ZERO).unwrap(),
        Some(Event::Key(KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::NONE
        )))
    );
    let resize = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(20));
        // SAFETY: both readers have installed SIGWINCH handlers. Deliver it
        // on another thread, so EINTR alone cannot wake the waiting reader.
        assert_eq!(unsafe { libc::raise(libc::SIGWINCH) }, 0);
    });
    assert_eq!(
        input.next(Duration::from_secs(1)).unwrap(),
        Some(Event::Resize(40, 16))
    );
    resize.join().unwrap();
    master.write_all("😀".as_bytes()).unwrap();
    assert_eq!(
        input.next(Duration::from_secs(1)).unwrap(),
        Some(Event::Key(KeyEvent::new(
            KeyCode::Char('😀'),
            KeyModifiers::NONE
        )))
    );
    // Login and the main TUI create consecutive Inputs. Dropping an idle
    // reader must leave the next Input able to read keys and resize events.
    assert_eq!(input.next(Duration::from_millis(2)).unwrap(), None);
    drop(input);
    let mut input = Input::new().unwrap();
    master.write_all(b"q").unwrap();
    assert_eq!(
        input.next(Duration::from_secs(1)).unwrap(),
        Some(Event::Key(KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::NONE
        )))
    );
    assert_eq!(input.next(Duration::from_millis(2)).unwrap(), None);
    drop(input);
    crossterm::terminal::disable_raw_mode().unwrap();
    // SAFETY: restore the saved descriptors before the harness prints results
    // and before closing the PTY master would make stdout return EIO.
    assert_eq!(unsafe { libc::dup2(stdin.as_raw_fd(), 0) }, 0);
    // SAFETY: the saved stdout stays open and is restored in this subprocess only.
    assert_eq!(unsafe { libc::dup2(stdout.as_raw_fd(), 1) }, 1);
    assert!(
        events.contains(&Event::Key(KeyEvent::new(
            KeyCode::Char('j'),
            KeyModifiers::NONE,
        ))),
        "key was lost: {events:?}"
    );
    assert!(
        events.contains(&Event::Key(KeyEvent::new(
            KeyCode::Char('k'),
            KeyModifiers::NONE,
        ))),
        "buffered key was lost: {events:?}"
    );
    assert!(
        events.contains(&Event::Resize(40, 16)),
        "resize was lost: {events:?}"
    );
}

fn private_pty() -> std::io::Result<(File, File, File, File)> {
    // SAFETY: bound a deadlock in the isolated reader subprocess.
    unsafe { libc::alarm(10) };
    // SAFETY: this subprocess must not query the caller's controlling terminal.
    assert!(unsafe { libc::setsid() } >= 0);
    // SAFETY: dup has no memory preconditions; descriptor 0 is inherited stdin.
    let stdin = unsafe { libc::dup(0) };
    // SAFETY: dup has no memory preconditions; descriptor 1 is inherited stdout.
    let stdout = unsafe { libc::dup(1) };
    assert!(stdin >= 0 && stdout >= 0);
    // SAFETY: dup returned a valid owned stdin descriptor, wrapped only here.
    let stdin = unsafe { File::from_raw_fd(stdin) };
    // SAFETY: dup returned a valid owned stdout descriptor, wrapped only here.
    let stdout = unsafe { File::from_raw_fd(stdout) };
    let (mut master, mut slave) = (-1, -1);
    let size = libc::winsize {
        ws_row: 16,
        ws_col: 40,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    assert_eq!(
        // SAFETY: valid output pointers, no optional name or termios, valid size.
        unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null(),
                &size,
            )
        },
        0
    );
    // SAFETY: openpty returned a valid owned master descriptor, wrapped only here.
    let master = unsafe { File::from_raw_fd(master) };
    // SAFETY: openpty returned a valid owned slave descriptor, wrapped only here.
    let slave = unsafe { File::from_raw_fd(slave) };
    // SAFETY: only this test's subprocess changes its standard descriptors.
    // stdout is also the PTY so crossterm can obtain its size without /dev/tty.
    assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), 0) }, 0);
    // SAFETY: the slave stays open; only this subprocess changes stdout.
    assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), 1) }, 1);
    crossterm::terminal::enable_raw_mode()?;
    Ok((master, slave, stdin, stdout))
}

#[test]
fn startup_query_has_one_deadline_and_preserves_early_and_late_input() {
    const CHILD: &str = "TERMINAL_KIT_QUERY_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        for mode in ["reply", "timeout"] {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "events::unix_tests::startup_query_has_one_deadline_and_preserves_early_and_late_input", "--nocapture"])
                .env(CHILD, mode)
                .env_remove("LC_TERMINAL")
                .env_remove("ITERM_SESSION_ID")
                .env_remove("TERM_PROGRAM")
                .env_remove("WEZTERM_EXECUTABLE")
                .env_remove("KONSOLE_VERSION")
                .env("TERM", "xterm")
                .output().unwrap();
            assert!(
                output.status.success(),
                "{mode}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        return;
    }
    let (mut master, _slave, stdin, stdout) = private_pty().unwrap();
    let reply = std::env::var(CHILD).unwrap() == "reply";
    master.write_all(b"j").unwrap();
    let mut terminal = master.try_clone().unwrap();
    let responder = std::thread::spawn(move || {
        let mut output = vec![];
        while !output.windows(4).any(|s| s == b"\x1b[5n") {
            let mut bytes = [0; 256];
            let n = terminal.read(&mut bytes).unwrap();
            output.extend_from_slice(&bytes[..n]);
        }
        if reply {
            terminal
                .write_all(b"\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t\x1b[0nk")
                .unwrap();
        } else {
            // Activity must not restart the two-second timeout.
            for _ in 0..5 {
                std::thread::sleep(Duration::from_millis(300));
                terminal.write_all(b"k").unwrap();
            }
        }
    });
    let started = std::time::Instant::now();
    let picker = crate::terminal::detect_graphics_keeping_input(None);
    assert!(started.elapsed() < Duration::from_secs(3));
    assert_eq!(picker.is_some(), reply);
    if let Some(picker) = picker {
        assert_eq!(
            picker.protocol_type(),
            ratatui_image::picker::ProtocolType::Kitty
        );
        assert_eq!(
            (picker.font_size().width, picker.font_size().height),
            (10, 20)
        );
    }
    responder.join().unwrap();
    let mut input = Input::new().unwrap();
    // A resize between constructing Input and replaying the startup keys
    // must still reach crossterm's already-installed SIGWINCH handler.
    // SAFETY: this isolated PTY process owns the installed signal handlers.
    assert_eq!(unsafe { libc::raise(libc::SIGWINCH) }, 0);
    let count = if reply { 1 } else { 5 };
    for key in std::iter::once('j').chain(std::iter::repeat_n('k', count)) {
        assert_eq!(
            input.next(Duration::from_secs(1)).unwrap(),
            Some(Event::Key(KeyEvent::from(KeyCode::Char(key))))
        );
    }
    assert_eq!(
        input.next(Duration::from_secs(1)).unwrap(),
        Some(Event::Resize(40, 16))
    );
    // No abandoned reader may steal a key after a timeout.
    master.write_all(b"z").unwrap();
    assert_eq!(
        input.next(Duration::from_secs(1)).unwrap(),
        Some(Event::Key(KeyEvent::from(KeyCode::Char('z'))))
    );
    crossterm::terminal::disable_raw_mode().unwrap();
    // SAFETY: restore the original descriptors before the test harness prints.
    assert_eq!(unsafe { libc::dup2(stdin.as_raw_fd(), 0) }, 0);
    // SAFETY: stdout is still open and belongs to this isolated child.
    assert_eq!(unsafe { libc::dup2(stdout.as_raw_fd(), 1) }, 1);
}

/// Run both constructors in isolated processes against the same PTY replies.
/// This covers the shared function used by bsky, mstdn and nstr, including
/// environment fallbacks that cannot safely be mutated in parallel unit tests.
#[test]
fn startup_detection_matches_ratatui_image() {
    use ratatui_image::picker::{Picker, ProtocolType};
    use std::os::unix::fs::PermissionsExt;

    const CHILD: &str = "TERMINAL_KIT_DETECTION_CASE";
    if std::env::var_os(CHILD).is_none() {
        let directory = tempfile::tempdir().unwrap();
        let tmux = directory.path().join("tmux");
        std::fs::write(&tmux, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&tmux, std::fs::Permissions::from_mode(0o700)).unwrap();
        for case in [
            "kitty",
            "sixel",
            "reverse",
            "negative",
            "no-font",
            "ioctl",
            "iterm",
            "iterm-no-font",
            "wezterm",
            "konsole",
            "tmux",
            "forced",
        ] {
            let mut results = Vec::new();
            for detector in ["upstream", "keeping-input"] {
                let output = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "events::unix_tests::startup_detection_matches_ratatui_image",
                        "--nocapture",
                    ])
                    .env(CHILD, case)
                    .env("TERMINAL_KIT_DETECTOR", detector)
                    // A fake tmux avoids touching any user's tmux session.
                    .env("PATH", directory.path())
                    .env(
                        "TERM",
                        if case == "tmux" {
                            "tmux-256color"
                        } else {
                            "xterm"
                        },
                    )
                    .env(
                        "TERM_PROGRAM",
                        match case {
                            "iterm" | "iterm-no-font" | "tmux" => "iTerm.app",
                            "wezterm" => "WezTerm",
                            _ => "",
                        },
                    )
                    .env(
                        "WEZTERM_EXECUTABLE",
                        if case == "wezterm" { "wezterm" } else { "" },
                    )
                    .env("KONSOLE_VERSION", if case == "konsole" { "1" } else { "" })
                    .env_remove("LC_TERMINAL")
                    .env_remove("ITERM_SESSION_ID")
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{case}/{detector}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let stdout = String::from_utf8(output.stdout).unwrap();
                results.push(
                    stdout
                        .lines()
                        .find(|line| line.starts_with("DETECTED:"))
                        .unwrap()
                        .to_owned(),
                );
            }
            assert_eq!(results[0], results[1], "case {case}");
        }
        return;
    }
    let case = std::env::var(CHILD).unwrap();
    let (mut master, slave, stdin, stdout) = private_pty().unwrap();
    if case == "ioctl" {
        let size = libc::winsize {
            ws_row: 16,
            ws_col: 40,
            ws_xpixel: 320,
            ws_ypixel: 256,
        };
        assert_eq!(
            // SAFETY: slave is open and size points to an initialized winsize.
            unsafe { libc::ioctl(slave.as_raw_fd(), libc::TIOCSWINSZ, &size) },
            0
        );
    }
    let scenario = case.clone();
    let responder = std::thread::spawn(move || {
        let mut output = Vec::new();
        while !output.windows(4).any(|bytes| bytes == b"\x1b[5n") {
            let mut bytes = [0; 256];
            let n = master.read(&mut bytes).unwrap();
            assert!(n > 0);
            output.extend_from_slice(&bytes[..n]);
        }
        let blacklisted = matches!(scenario.as_str(), "wezterm" | "konsole");
        assert_eq!(output.windows(6).any(|s| s == b"_Gi=31"), !blacklisted);
        assert_eq!(output.windows(3).any(|s| s == b"\x1b[c"), !blacklisted);
        assert_eq!(output.starts_with(b"\x1bPtmux;"), scenario == "tmux");
        let replies: &[u8] = match scenario.as_str() {
            "kitty" => b"\x1b_Gi=31;OK\x1b\\\x1b[?4c\x1b[6;20;10t",
            "reverse" => b"\x1b[?4c\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t",
            "sixel" => b"\x1b[?1;4;28c\x1b[6;16;8t",
            "negative" => b"\x1b_Gi=31;ENOENT\x1b\\\x1b[?1c\x1b[6;0;0t",
            "no-font" | "ioctl" => b"\x1b_Gi=31;OK\x1b\\",
            "iterm-no-font" | "forced" => b"",
            _ => b"\x1b[6;24;12t",
        };
        master.write_all(replies).unwrap();
        master.write_all(b"\x1b[0n").unwrap();
        master
    });
    let forced = (case == "forced").then_some(ProtocolType::Sixel);
    let picker = if std::env::var("TERMINAL_KIT_DETECTOR").unwrap() == "upstream" {
        let mut picker = Picker::from_query_stdio().unwrap();
        if let Some(protocol) = forced {
            picker.set_protocol_type(protocol);
        }
        (picker.protocol_type() != ProtocolType::Halfblocks).then_some(picker)
    } else {
        crate::terminal::detect_graphics_keeping_input(forced)
    };
    let _master = responder.join().unwrap();
    crossterm::terminal::disable_raw_mode().unwrap();
    // SAFETY: restore this child's descriptors before writing test output.
    assert_eq!(unsafe { libc::dup2(stdin.as_raw_fd(), 0) }, 0);
    // SAFETY: stdout is an owned, open duplicate of this child's original stdout.
    assert_eq!(unsafe { libc::dup2(stdout.as_raw_fd(), 1) }, 1);
    println!(
        "DETECTED:{:?}",
        picker.map(|p| (p.protocol_type(), p.font_size(), p.tmux_detected()))
    );
}
