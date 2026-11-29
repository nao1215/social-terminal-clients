//! Preserve startup input until the application's normal event loop owns it.
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::{cell::RefCell, collections::VecDeque, io, time::Duration};
use termwiz::input::{InputEvent, InputParser, KeyCode as Key, Modifiers, MouseButtons};

thread_local! {
    static SAVED: RefCell<Saved> = RefCell::new(Saved::default());
}
#[derive(Default)]
struct Saved {
    bytes: Vec<u8>,
    events: VecDeque<Event>,
}

#[cfg(any(unix, test))]
pub(super) fn save(bytes: &[u8]) {
    SAVED.with_borrow_mut(|saved| saved.bytes.extend_from_slice(bytes));
}

#[cfg(windows)]
pub(super) fn save_events(events: impl IntoIterator<Item = Event>) {
    SAVED.with_borrow_mut(|saved| saved.events.extend(events));
}

pub(crate) fn pending() -> bool {
    SAVED.with_borrow(|s| !s.bytes.is_empty() || !s.events.is_empty())
}

pub(crate) fn next(wait: Duration) -> io::Result<Option<Event>> {
    SAVED.with_borrow_mut(|saved| {
        if let Some(event) = saved.events.pop_front() {
            return Ok(Some(event));
        }
        if saved.bytes.is_empty() {
            return Ok(None);
        }
        // A multibyte character or escape sequence may straddle the final
        // reply or the deadline. Complete it before crossterm takes stdin.
        if incomplete(&saved.bytes) {
            let mut reader = super::query::Reader::new()?;
            if let Some(bytes) = reader.read(wait)? {
                saved.bytes.extend(bytes);
            }
            if incomplete(&saved.bytes) && saved.bytes != b"\x1b" {
                return Ok(None);
            }
        }
        let mut parser = InputParser::new();
        for event in parser.parse_as_vec(&saved.bytes, false) {
            if let Some(event) = convert(event) {
                saved.events.push_back(event);
            }
        }
        saved.bytes.clear();
        Ok(saved.events.pop_front())
    })
}

fn incomplete(bytes: &[u8]) -> bool {
    if std::str::from_utf8(bytes).is_err_and(|e| e.error_len().is_none()) {
        return true;
    }
    if let Some(start) = bytes.windows(6).rposition(|s| s == b"\x1b[200~")
        && !bytes[start + 6..].windows(6).any(|s| s == b"\x1b[201~")
    {
        return true;
    }
    let Some(start) = bytes.iter().rposition(|b| *b == 0x1b) else {
        return false;
    };
    match &bytes[start..] {
        [0x1b] | [0x1b, b'O'] => true,
        [0x1b, b'[', tail @ ..] => !tail.iter().any(|b| (0x40..=0x7e).contains(b)),
        _ => false,
    }
}

fn modifiers(value: Modifiers) -> KeyModifiers {
    let mut result = KeyModifiers::empty();
    for (from, to) in [
        (Modifiers::SHIFT, KeyModifiers::SHIFT),
        (Modifiers::ALT, KeyModifiers::ALT),
        (Modifiers::CTRL, KeyModifiers::CONTROL),
        (Modifiers::SUPER, KeyModifiers::SUPER),
    ] {
        if value.contains(from) {
            result.insert(to);
        }
    }
    result
}

fn convert(event: InputEvent) -> Option<Event> {
    Some(match event {
        InputEvent::Key(key) => {
            let code = match key.key {
                Key::Char(c) => KeyCode::Char(c),
                Key::Enter => KeyCode::Enter,
                Key::Escape => KeyCode::Esc,
                Key::Backspace => KeyCode::Backspace,
                Key::Tab if key.modifiers.contains(Modifiers::SHIFT) => KeyCode::BackTab,
                Key::Tab => KeyCode::Tab,
                Key::UpArrow | Key::ApplicationUpArrow => KeyCode::Up,
                Key::DownArrow | Key::ApplicationDownArrow => KeyCode::Down,
                Key::LeftArrow | Key::ApplicationLeftArrow => KeyCode::Left,
                Key::RightArrow | Key::ApplicationRightArrow => KeyCode::Right,
                Key::Home | Key::KeyPadHome => KeyCode::Home,
                Key::End | Key::KeyPadEnd => KeyCode::End,
                Key::PageUp | Key::KeyPadPageUp => KeyCode::PageUp,
                Key::PageDown | Key::KeyPadPageDown => KeyCode::PageDown,
                Key::Insert => KeyCode::Insert,
                Key::Delete => KeyCode::Delete,
                Key::Function(n) => KeyCode::F(n),
                Key::CapsLock => KeyCode::CapsLock,
                Key::NumLock => KeyCode::NumLock,
                Key::ScrollLock => KeyCode::ScrollLock,
                Key::PrintScreen => KeyCode::PrintScreen,
                Key::Pause => KeyCode::Pause,
                Key::Menu => KeyCode::Menu,
                _ => KeyCode::Null,
            };
            Event::Key(KeyEvent::new(code, modifiers(key.modifiers)))
        }
        InputEvent::Paste(text) => Event::Paste(text),
        InputEvent::Resized { cols, rows } => Event::Resize(cols as u16, rows as u16),
        InputEvent::Mouse(mouse) => {
            let buttons = mouse.mouse_buttons;
            let positive = buttons.contains(MouseButtons::WHEEL_POSITIVE);
            let kind = if buttons.contains(MouseButtons::VERT_WHEEL) {
                if positive {
                    MouseEventKind::ScrollUp
                } else {
                    MouseEventKind::ScrollDown
                }
            } else if buttons.contains(MouseButtons::HORZ_WHEEL) {
                if positive {
                    MouseEventKind::ScrollRight
                } else {
                    MouseEventKind::ScrollLeft
                }
            } else if buttons.contains(MouseButtons::LEFT) {
                MouseEventKind::Down(MouseButton::Left)
            } else if buttons.contains(MouseButtons::RIGHT) {
                MouseEventKind::Down(MouseButton::Right)
            } else if buttons.contains(MouseButtons::MIDDLE) {
                MouseEventKind::Down(MouseButton::Middle)
            } else {
                MouseEventKind::Moved
            };
            Event::Mouse(MouseEvent {
                kind,
                column: mouse.x,
                row: mouse.y,
                modifiers: modifiers(mouse.modifiers),
            })
        }
        InputEvent::PixelMouse(_) | InputEvent::Wake => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_keys_keep_unicode_modifiers_arrows_and_paste() {
        save("猫\x1b[A\x03\x1b[200~hello\x1b[201~".as_bytes());
        let mut events = vec![];
        while pending() {
            events.extend(next(Duration::ZERO).unwrap());
        }
        assert_eq!(
            events,
            [
                Event::Key(KeyEvent::new(KeyCode::Char('猫'), KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                Event::Paste("hello".into()),
            ]
        );
    }
    #[test]
    fn partial_input_stays_pending() {
        for bytes in [
            b"\xe7\x8c".as_slice(),
            b"\x1b[",
            b"\x1bO",
            b"\x1b[200~hello",
        ] {
            assert!(incomplete(bytes));
        }
        for bytes in [
            "猫".as_bytes(),
            b"\x1b[A",
            b"\x1bOP",
            b"\x1b[200~hello\x1b[201~",
        ] {
            assert!(!incomplete(bytes));
        }
    }
}
