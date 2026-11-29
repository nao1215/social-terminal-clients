//! A bounded vocabulary of startup keys, replayed by the drawing thread.
use std::cell::RefCell;
use std::collections::VecDeque;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

thread_local! {
    static KEYS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

pub(super) fn save(bytes: &[u8]) {
    KEYS.with_borrow_mut(|keys| keys.extend(parse(bytes)));
}

pub(crate) fn next() -> Option<Event> {
    KEYS.with_borrow_mut(VecDeque::pop_front)
}

fn parse(mut bytes: &[u8]) -> Vec<Event> {
    let mut keys = Vec::new();
    while let Some((&byte, tail)) = bytes.split_first() {
        let mut modifiers = KeyModifiers::NONE;
        let mut consumed = 1;
        let code = match byte {
            b'\r' => Some(KeyCode::Enter),
            b'\t' => Some(KeyCode::Tab),
            127 => Some(KeyCode::Backspace),
            1..=26 => {
                modifiers = KeyModifiers::CONTROL;
                Some(KeyCode::Char(char::from(b'a' + byte - 1)))
            }
            0x1b => {
                let (code, len) = escape(tail);
                consumed += len;
                code
            }
            0x20..=0x7e => Some(KeyCode::Char(char::from(byte))),
            0xc2..=0xf4 => {
                let width = if byte < 0xe0 {
                    2
                } else if byte < 0xf0 {
                    3
                } else {
                    4
                };
                bytes
                    .get(..width)
                    .and_then(|part| std::str::from_utf8(part).ok())
                    .and_then(|text| {
                        consumed = width;
                        text.chars()
                            .next()
                            .filter(|c| !c.is_control())
                            .map(KeyCode::Char)
                    })
            }
            _ => None,
        };
        if let Some(code) = code {
            if matches!(code, KeyCode::Char(c) if c.is_uppercase()) {
                modifiers |= KeyModifiers::SHIFT;
            }
            keys.push(Event::Key(KeyEvent::new(code, modifiers)));
        }
        bytes = &bytes[consumed..];
    }
    keys
}

/// Consume unsupported escape sequences whole, so their payload is not typed.
fn escape(tail: &[u8]) -> (Option<KeyCode>, usize) {
    let Some(&prefix) = tail.first() else {
        return (Some(KeyCode::Esc), 0);
    };
    if prefix == 0x1b {
        return (Some(KeyCode::Esc), 0);
    }
    if matches!(prefix, b']' | b'P' | b'_' | b'^') {
        let end = tail
            .iter()
            .position(|b| *b == 7)
            .map(|i| i + 1)
            .into_iter()
            .chain(tail.windows(2).position(|s| s == b"\x1b\\").map(|i| i + 2))
            .min();
        return (None, end.unwrap_or(tail.len()));
    }
    if !matches!(prefix, b'[' | b'O') {
        // Alt combinations and other escape sequences are outside this parser.
        let len = std::str::from_utf8(tail)
            .ok()
            .and_then(|s| s.chars().next())
            .map_or(1, char::len_utf8);
        return (None, len);
    }
    let Some(end) = tail[1..].iter().position(|b| (0x40..=0x7e).contains(b)) else {
        return (None, tail.len());
    };
    let len = end + 2;
    let sequence = &tail[1..len];
    if prefix == b'[' && sequence == b"200~" {
        // Bracketed paste is outside the supported key vocabulary. In
        // particular, a pasted q must not become a quit command.
        return (
            None,
            tail.windows(6)
                .position(|s| s == b"\x1b[201~")
                .map_or(tail.len(), |i| i + 6),
        );
    }
    let code = match sequence {
        b"A" => Some(KeyCode::Up),
        b"B" => Some(KeyCode::Down),
        b"C" => Some(KeyCode::Right),
        b"D" => Some(KeyCode::Left),
        b"H" => Some(KeyCode::Home),
        b"F" => Some(KeyCode::End),
        b"1~" | b"7~" if prefix == b'[' => Some(KeyCode::Home),
        b"4~" | b"8~" if prefix == b'[' => Some(KeyCode::End),
        b"5~" if prefix == b'[' => Some(KeyCode::PageUp),
        b"6~" if prefix == b'[' => Some(KeyCode::PageDown),
        b"3~" if prefix == b'[' => Some(KeyCode::Delete),
        _ => None,
    };
    (code, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(codes: impl IntoIterator<Item = KeyCode>) -> Vec<Event> {
        codes
            .into_iter()
            .map(|code| Event::Key(KeyEvent::from(code)))
            .collect()
    }

    #[test]
    fn printable_utf8_and_basic_keys() {
        assert_eq!(
            parse("a z猫😀\r\t\x7f\x1b".as_bytes()),
            keys([
                KeyCode::Char('a'),
                KeyCode::Char(' '),
                KeyCode::Char('z'),
                KeyCode::Char('猫'),
                KeyCode::Char('😀'),
                KeyCode::Enter,
                KeyCode::Tab,
                KeyCode::Backspace,
                KeyCode::Esc,
            ])
        );
        for byte in (1..=26).filter(|b| ![9, 13].contains(b)) {
            assert_eq!(
                parse(&[byte]),
                vec![Event::Key(KeyEvent::new(
                    KeyCode::Char(char::from(b'a' + byte - 1)),
                    KeyModifiers::CONTROL
                ))]
            );
        }
    }

    #[test]
    fn csi_and_ss3_navigation() {
        for prefix in ["\x1b[", "\x1bO"] {
            for (suffix, code) in [
                ("A", KeyCode::Up),
                ("B", KeyCode::Down),
                ("C", KeyCode::Right),
                ("D", KeyCode::Left),
                ("H", KeyCode::Home),
                ("F", KeyCode::End),
            ] {
                assert_eq!(parse(format!("{prefix}{suffix}").as_bytes()), keys([code]));
            }
        }
        assert_eq!(
            parse(b"\x1b[1~\x1b[7~\x1b[4~\x1b[8~\x1b[5~\x1b[6~\x1b[3~"),
            keys([
                KeyCode::Home,
                KeyCode::Home,
                KeyCode::End,
                KeyCode::End,
                KeyCode::PageUp,
                KeyCode::PageDown,
                KeyCode::Delete
            ])
        );
    }

    #[test]
    fn unsupported_and_incomplete_input_is_dropped_without_losing_following_keys() {
        for input in [
            b"\x1b[99~x".as_slice(),
            b"\x1bOPx",
            b"\xff\xc0x",
            b"\x1b]title\x07x",
            b"\x1bPpayload\x1b\\x",
            b"\x1b[200~q\x1b[0n\x1b[201~x",
        ] {
            assert_eq!(parse(input), keys([KeyCode::Char('x')]));
        }
        for input in [
            b"\xe7\x8c".as_slice(),
            b"\x1b[",
            b"\x1bO",
            b"\x1b_Gi=",
            b"\x00\x1c\x1f",
        ] {
            assert!(parse(input).is_empty());
        }
        assert_eq!(parse(b"\x1b\x1b[A"), keys([KeyCode::Esc, KeyCode::Up]));
    }

    #[test]
    fn uppercase_and_raw_control_letters_match_crossterm() {
        assert_eq!(
            parse("ZÅ\x08\x0a".as_bytes()),
            vec![
                Event::Key(KeyEvent::new(KeyCode::Char('Z'), KeyModifiers::SHIFT)),
                Event::Key(KeyEvent::new(KeyCode::Char('Å'), KeyModifiers::SHIFT)),
                Event::Key(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL)),
                Event::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL)),
            ]
        );
    }

    #[test]
    fn replay_is_fifo_and_stays_on_the_calling_thread() {
        save(b"jk");
        std::thread::spawn(|| assert!(next().is_none()))
            .join()
            .unwrap();
        assert_eq!(next(), keys([KeyCode::Char('j')]).pop());
        assert_eq!(next(), keys([KeyCode::Char('k')]).pop());
        assert!(next().is_none());
    }
}
