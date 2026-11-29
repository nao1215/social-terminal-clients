//! A private PTY and subprocess isolate crossterm's global reader and signals.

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
    let mut master = unsafe { File::from_raw_fd(master) };
    // SAFETY: openpty returned a valid owned slave descriptor, wrapped only here.
    let slave = unsafe { File::from_raw_fd(slave) };
    // SAFETY: only this test's subprocess changes its standard descriptors.
    // stdout is also the PTY so crossterm can obtain its size without /dev/tty.
    assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), 0) }, 0);
    // SAFETY: the slave stays open; only this subprocess changes stdout.
    assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), 1) }, 1);
    crossterm::terminal::enable_raw_mode().unwrap();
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
