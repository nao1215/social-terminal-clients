//! Borrow the normal console decoder, retaining native events and UTF-16 state.
use crate::events::windows::{Console, restore};
use crossterm::event::{Event, KeyCode, KeyEventKind};
use std::{
    io,
    ops::Range,
    time::{Duration, Instant},
};

pub(crate) struct Reader {
    console: Option<Console>,
    events: Vec<(Range<usize>, Event)>,
    offset: usize,
}
impl Reader {
    pub(crate) fn new() -> io::Result<Self> {
        Ok(Self {
            console: Some(Console::new()?),
            events: vec![],
            offset: 0,
        })
    }
    pub(crate) fn read(&mut self, wait: Duration) -> io::Result<Option<Vec<u8>>> {
        let deadline = Instant::now() + wait;
        let console = self
            .console
            .as_mut()
            .ok_or_else(|| io::Error::other("console reader closed"))?;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let Some(event) = console.next(left)? else {
                return Ok(None);
            };
            let bytes = match event {
                Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                    KeyCode::Esc => vec![0x1b],
                    KeyCode::Char(c) => c.to_string().into_bytes(),
                    _ => vec![],
                },
                _ => vec![],
            };
            let end = self.offset + bytes.len();
            self.events.push((self.offset..end, event));
            self.offset = end;
            if !bytes.is_empty() {
                return Ok(Some(bytes));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
        }
    }

    pub(super) fn preserve(&mut self, keep: &[bool]) {
        // Only characters belonging to confirmed terminal replies are removed.
        // Keep the actual native events: modifiers, mouse records, repeats and
        // their order must survive, rather than reconstructing keys from text.
        let events = self.events.drain(..).filter_map(|(range, event)| {
            (range.is_empty() || keep[range].iter().any(|kept| *kept)).then_some(event)
        });
        super::super::replay::save_events(events);
    }
}
impl Drop for Reader {
    fn drop(&mut self) {
        if let Some(console) = self.console.take() {
            restore(console);
        }
    }
}
