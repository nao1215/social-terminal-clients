//! Synchronous graphics queries: a single deadline and no surviving stdin reader.
use super::{Picker, ProtocolType};
use ratatui_image::picker::cap_parser::{Parser, QueryStdioOptions, Response};
use std::io::{self, Write};
use std::time::{Duration, Instant};

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;

#[derive(Default)]
struct Replies {
    sequence: Vec<u8>,
    input: Vec<u8>,
    kitty: bool,
    sixel: bool,
    font: Option<(u16, u16)>,
    done: bool,
    paste: bool,
}

impl Replies {
    fn push(&mut self, byte: u8) {
        if self.paste {
            self.input.push(byte);
            if self.input.ends_with(b"\x1b[201~") {
                self.paste = false;
            }
            return;
        }
        // A standalone Escape key can immediately precede a reply.
        if byte == 0x1b && !self.sequence.starts_with(b"\x1b_") {
            self.input.append(&mut self.sequence);
        }
        if self.done || (self.sequence.is_empty() && byte != 0x1b) {
            self.input.push(byte);
            return;
        }
        self.sequence.push(byte);
        let s = &self.sequence;
        let complete = match s.as_slice() {
            [0x1b] => false,
            [0x1b, b'[', rest @ ..] => rest.last().is_some_and(|b| (0x40..=0x7e).contains(b)),
            [0x1b, b'_', ..] => s.ends_with(b"\x1b\\"),
            _ => true,
        };
        if !complete && s.len() < 4096 {
            return;
        }
        // Consume only replies to the queries we actually sent. Everything
        // else (including keyboard CSI sequences) belongs to the app.
        if s == b"\x1b[200~" {
            self.paste = true;
        }
        let reply = s == b"\x1b[0n"
            || (s.starts_with(b"\x1b[?") && s.ends_with(b"c"))
            || (s.starts_with(b"\x1b[6;") && s.ends_with(b"t"))
            || (s.starts_with(b"\x1b_Gi=31;") && s.ends_with(b"\x1b\\"));
        if reply {
            let mut parser = Parser::new();
            for byte in s {
                for response in parser.push(char::from(*byte)) {
                    match response {
                        Response::Kitty => self.kitty = true,
                        Response::Sixel => self.sixel = true,
                        Response::CellSize(size) => self.font = size.or(self.font),
                        Response::Status => self.done = true,
                        _ => {}
                    }
                }
            }
        } else {
            self.input.extend_from_slice(s);
        }
        self.sequence.clear();
    }

    fn finish(&mut self) {
        self.input.append(&mut self.sequence);
    }

    fn protocol(&self) -> Option<ProtocolType> {
        if self.kitty {
            Some(ProtocolType::Kitty)
        } else if self.sixel {
            Some(ProtocolType::Sixel)
        } else {
            None
        }
    }
}

pub(super) fn detect(forced: Option<ProtocolType>) -> Option<Picker> {
    // This constructor preserves the dependency's tmux passthrough and iTerm2
    // environment fallbacks without starting its detached stdin thread.
    #[expect(
        deprecated,
        reason = "the only Picker constructor accepting a measured font size without reading stdin"
    )]
    let mut picker = Picker::from_fontsize((10, 20).into());
    let mut options = QueryStdioOptions::default();
    if ["WEZTERM_EXECUTABLE", "KONSOLE_VERSION"]
        .iter()
        .any(|key| std::env::var(key).is_ok_and(|s| !s.is_empty()))
    {
        options.blacklist_protocols = vec![ProtocolType::Kitty, ProtocolType::Sixel];
    }
    let mut replies = Replies::default();
    let result = collect(&mut replies, Parser::query(picker.tmux_detected(), options));
    replies.finish();
    super::replay::save(&replies.input);
    if result.is_err() {
        return None;
    }
    // Without the final status, ratatui-image discards partial capabilities.
    // A graphics protocol needs the cell size the terminal answered with;
    // like ratatui-image 12, the ioctl size is only good enough for
    // halfblocks (and for a protocol the user forces).
    let measured = replies.font.filter(|_| replies.done);
    #[expect(
        deprecated,
        reason = "construct from our synchronous query, without another stdin reader"
    )]
    if let Some(font) = measured.or_else(font_size) {
        picker = Picker::from_fontsize(font.into());
    }
    if measured.is_none() {
        picker.set_protocol_type(ProtocolType::Halfblocks);
    } else if let Some(protocol) = replies.protocol().filter(|_| replies.done) {
        picker.set_protocol_type(protocol);
    }
    if let Some(protocol) = forced {
        picker.set_protocol_type(protocol);
    }
    (picker.protocol_type() != ProtocolType::Halfblocks).then_some(picker)
}

fn collect(replies: &mut Replies, query: String) -> io::Result<()> {
    let mut reader = Reader::new()?;
    io::stdout().write_all(query.as_bytes())?;
    io::stdout().flush()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while !replies.done {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match reader.read(left) {
            Ok(Some(bytes)) => {
                for byte in bytes {
                    replies.push(byte);
                }
            }
            Ok(None) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[expect(unsafe_code, reason = "the window size comes from an ioctl on stdout")]
fn font_size() -> Option<(u16, u16)> {
    // Match ratatui-image's stdout ioctl fallback (not /dev/tty).
    // SAFETY: winsize is plain data and zero initializes all its fields.
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    // SAFETY: stdout is borrowed; size is a valid writable winsize.
    if unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) } != 0 {
        return None;
    }
    (size.ws_col > 0 && size.ws_row > 0 && size.ws_xpixel > 0 && size.ws_ypixel > 0)
        .then(|| (size.ws_xpixel / size.ws_col, size.ws_ypixel / size.ws_row))
}
struct Reader {
    stdin: std::fs::File,
}
impl Reader {
    fn new() -> io::Result<Self> {
        use std::io::IsTerminal;
        if !io::stdin().is_terminal() {
            return Err(io::Error::other("stdin is not a terminal"));
        }
        use std::os::fd::AsFd;
        Ok(Self {
            stdin: io::stdin().as_fd().try_clone_to_owned()?.into(),
        })
    }
    #[expect(
        unsafe_code,
        reason = "waiting on stdin with a deadline is a poll(2) call"
    )]
    fn read(&mut self, wait: Duration) -> io::Result<Option<Vec<u8>>> {
        use std::io::Read;
        use std::os::fd::AsRawFd;
        let mut fd = libc::pollfd {
            fd: self.stdin.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let ms = i32::try_from(wait.as_nanos().div_ceil(1_000_000)).unwrap_or(i32::MAX);
        // SAFETY: one initialized descriptor; stdin stays open during the query.
        let ready = unsafe { libc::poll(&mut fd, 1, ms) };
        if ready < 0 {
            return Err(io::Error::last_os_error());
        }
        if ready == 0 {
            return Ok(None);
        }
        let mut bytes = [0; 256];
        let n = self.stdin.read(&mut bytes)?;
        if n == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        Ok(Some(bytes[..n].to_vec()))
    }
}
