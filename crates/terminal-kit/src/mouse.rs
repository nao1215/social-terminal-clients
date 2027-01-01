//! Mouse targets recorded by the drawing code in terminal cells.
//!
//! A recording is local to the drawing thread and lasts for one frame. Widgets
//! outside a recording remain usable by callers that do not handle the mouse.
use std::cell::RefCell;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

/// What the visible cells do, using the client's existing key handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// An occluding surface with no mouse action.
    Block,
    /// A scrollable list, including its empty space.
    List,
    /// An item and the selected index in its list when drawn.
    Item {
        /// Index of this item.
        index: usize,
        /// Selected index when drawn.
        selected: usize,
    },
    /// A header tab, indexed from zero like the number keys.
    Tab(usize),
    /// A column background or heading.
    Column,
    /// The new posts pill.
    NewPosts,
    /// A picture viewer, where the wheel uses left and right.
    Pictures,
}

#[derive(Clone, Debug)]
struct Hit {
    area: Rect,
    target: Target,
    column: Option<usize>,
}

/// The visible targets of a completed frame, in paint order.
#[derive(Clone, Debug, Default)]
pub struct HitMap {
    area: Rect,
    hits: Vec<Hit>,
    column: Option<usize>,
}

thread_local! {
    static RECORDING: RefCell<Option<HitMap>> = const { RefCell::new(None) };
}

/// The column to focus and keys to dispatch for one mouse event.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Action {
    /// Column containing the target, if any.
    pub column: Option<usize>,
    /// Existing keyboard actions, in order.
    pub keys: Vec<KeyEvent>,
}

impl HitMap {
    /// Record the exact geometry used by `draw`, replacing any previous frame.
    pub fn capture(area: Rect, draw: impl FnOnce()) -> Self {
        struct Restore(Option<HitMap>);
        impl Drop for Restore {
            fn drop(&mut self) {
                RECORDING.with(|r| *r.borrow_mut() = self.0.take());
            }
        }
        let previous = RECORDING.with(|r| {
            r.replace(Some(Self {
                area,
                ..Self::default()
            }))
        });
        let _restore = Restore(previous);
        draw();
        RECORDING.with(|r| r.borrow_mut().take().unwrap_or_default())
    }

    /// The size of the frame the map was taken from; empty before the
    /// first frame.
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Forget the previous frame immediately when the terminal is resized.
    pub fn clear(&mut self) {
        self.hits.clear();
        self.column = None;
    }

    /// Topmost target at a terminal cell. Later paint covers earlier paint.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn lookup(&self, x: u16, y: u16) -> Option<Target> {
        self.hit(x, y).map(|hit| hit.target)
    }

    fn hit(&self, x: u16, y: u16) -> Option<&Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.area.contains(Position::new(x, y)))
    }

    /// Translate only wheel notches and unmodified left button presses.
    /// Selection uses the same movement keys as the list; an already selected
    /// item uses Enter. Motion, drag, release and other buttons do nothing.
    pub fn action(&self, event: MouseEvent) -> Action {
        if !event.modifiers.is_empty() {
            return Action::default();
        }
        let Some(hit) = self.hit(event.column, event.row) else {
            return Action::default();
        };
        let mut codes = Vec::new();
        match (event.kind, hit.target) {
            (MouseEventKind::ScrollUp, Target::Pictures) => codes.push(KeyCode::Left),
            (MouseEventKind::ScrollDown, Target::Pictures) => codes.push(KeyCode::Right),
            (MouseEventKind::ScrollUp, Target::List | Target::Item { .. } | Target::Column) => {
                codes.push(KeyCode::Char('k'));
            }
            (MouseEventKind::ScrollDown, Target::List | Target::Item { .. } | Target::Column) => {
                codes.push(KeyCode::Char('j'));
            }
            (MouseEventKind::Down(MouseButton::Left), Target::Item { index, selected }) => {
                let key = if index > selected {
                    KeyCode::Char('j')
                } else {
                    KeyCode::Char('k')
                };
                codes.resize(index.abs_diff(selected), key);
                if index == selected {
                    codes.push(KeyCode::Enter);
                }
            }
            (MouseEventKind::Down(MouseButton::Left), Target::Tab(index)) => {
                if let Some(c) = u32::try_from(index + 1)
                    .ok()
                    .and_then(|i| char::from_digit(i, 10))
                {
                    codes.push(KeyCode::Char(c));
                }
            }
            (MouseEventKind::Down(MouseButton::Left), Target::NewPosts) => {
                codes.push(KeyCode::Char('R'));
            }
            (MouseEventKind::Down(MouseButton::Left), Target::Column | Target::List) => {}
            _ => return Action::default(),
        }
        Action {
            column: hit.column,
            keys: codes
                .into_iter()
                .map(|code| KeyEvent::new(code, KeyModifiers::NONE))
                .collect(),
        }
    }
}

/// Record a target clipped to the frame. Call at the point its cells are drawn.
pub fn record(area: Rect, target: Target) {
    RECORDING.with(|r| {
        if let Some(map) = r.borrow_mut().as_mut() {
            let area = area.intersection(map.area);
            if !area.is_empty() {
                map.hits.push(Hit {
                    area,
                    target,
                    column: map.column,
                });
            }
        }
    });
}

/// Begin a column's drawing; following targets belong to this column.
pub(crate) fn column(area: Rect, index: usize) {
    RECORDING.with(|r| {
        if let Some(map) = r.borrow_mut().as_mut() {
            map.column = Some(index);
        }
    });
    record(area, Target::Column);
}

/// End column drawing before drawing other screen elements or overlays.
pub fn end_columns() {
    RECORDING.with(|r| {
        if let Some(map) = r.borrow_mut().as_mut() {
            map.column = None;
        }
    });
}

/// Record visible, single-line menu rows with the same offset as their text.
pub fn rows(area: Rect, first: usize, len: usize, selected: usize) {
    record(area, Target::List);
    for (row, index) in (first..len).take(usize::from(area.height)).enumerate() {
        record(
            Rect::new(area.x, area.y + row as u16, area.width, 1),
            Target::Item { index, selected },
        );
    }
}

/// Whether capture is on now, so restoring only turns off what was turned on.
/// Windows refuses to turn capture off before it was ever turned on
/// ("Initial console modes not set"), and a screen without mouse support,
/// such as nstr's first run setup, never turns it on.
static CAPTURED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether mouse capture is on and must be turned off on exit.
pub(crate) fn captured() -> bool {
    CAPTURED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Record that restoring the terminal turned capture off.
pub(crate) fn released() {
    CAPTURED.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// Change terminal mouse capture only when the persisted preference changes.
#[derive(Default)]
pub struct Capture(Option<bool>);

impl Capture {
    /// Apply the current preference. Restoration always disables capture.
    pub fn update(&mut self, enabled: bool) -> std::io::Result<()> {
        if self.0 != Some(enabled) {
            if enabled {
                crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
                CAPTURED.store(true, std::sync::atomic::Ordering::SeqCst);
            } else if captured() {
                crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)?;
                CAPTURED.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            self.0 = Some(enabled);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn event(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn paint_order_clipping_and_resize() {
        let area = Rect::new(0, 0, 40, 20);
        let mut map = HitMap::capture(area, || {
            record(area, Target::List);
            record(
                Rect::new(0, 3, 40, 4),
                Target::Item {
                    index: 2,
                    selected: 0,
                },
            );
            record(Rect::new(10, 2, 20, 10), Target::Block);
            rows(Rect::new(11, 3, 18, 2), 5, 10, 6);
        });
        assert_eq!(
            map.lookup(0, 3),
            Some(Target::Item {
                index: 2,
                selected: 0
            })
        );
        assert_eq!(map.lookup(10, 3), Some(Target::Block));
        assert_eq!(
            map.lookup(11, 3),
            Some(Target::Item {
                index: 5,
                selected: 6
            })
        );
        assert_eq!(map.lookup(40, 3), None);
        assert_eq!(
            map.action(event(MouseEventKind::Down(MouseButton::Left), 11, 3))
                .keys,
            [KeyEvent::from(KeyCode::Char('k'))]
        );
        map.clear();
        assert_eq!(map.lookup(11, 3), None);
        let resized = HitMap::capture(Rect::new(0, 0, 12, 4), || record(area, Target::List));
        assert_eq!(resized.lookup(11, 3), Some(Target::List));
        assert_eq!(resized.lookup(12, 3), None);
    }

    #[test]
    fn wide_tabs_use_the_cells_that_were_painted_even_when_compact() {
        for width in [18, 35, 100] {
            let mut term = Terminal::new(TestBackend::new(width, 3)).unwrap();
            let mut map = HitMap::default();
            term.draw(|f| {
                map = HitMap::capture(f.area(), || {
                    crate::chrome::header(
                        f,
                        Rect::new(0, 0, width, 1),
                        "test",
                        vec![
                            (" 1 猫👩🏽‍💻 ".into(), false),
                            (" 2 家族👨‍👩‍👧 ".into(), true),
                            (" 3 e\u{301} ".into(), false),
                        ],
                        "",
                        &crate::theme::THEMES[0],
                    );
                });
            })
            .unwrap();
            let buffer = term.backend().buffer();
            for x in 0..width {
                let symbol = buffer[(x, 0)].symbol();
                let index = match symbol {
                    "1" => 0,
                    "2" => 1,
                    "3" => 2,
                    _ => continue,
                };
                assert_eq!(
                    map.lookup(x, 0),
                    Some(Target::Tab(index)),
                    "width {width}, column {x}"
                );
            }
        }
    }

    #[test]
    fn wheel_click_columns_and_ignored_events_use_existing_keys() {
        let map = HitMap::capture(Rect::new(0, 0, 80, 20), || {
            column(Rect::new(40, 0, 40, 20), 1);
            rows(Rect::new(40, 1, 40, 3), 2, 5, 3);
            end_columns();
            record(Rect::new(0, 10, 80, 10), Target::Pictures);
        });
        for (kind, x, y, col, code) in [
            (MouseEventKind::ScrollUp, 42, 1, Some(1), KeyCode::Char('k')),
            (
                MouseEventKind::ScrollDown,
                42,
                1,
                Some(1),
                KeyCode::Char('j'),
            ),
            (
                MouseEventKind::Down(MouseButton::Left),
                42,
                2,
                Some(1),
                KeyCode::Enter,
            ),
            (MouseEventKind::ScrollUp, 42, 11, None, KeyCode::Left),
            (MouseEventKind::ScrollDown, 42, 11, None, KeyCode::Right),
        ] {
            assert_eq!(
                map.action(event(kind, x, y)),
                Action {
                    column: col,
                    keys: vec![KeyEvent::from(code)]
                }
            );
        }
        for kind in [
            MouseEventKind::Moved,
            MouseEventKind::Drag(MouseButton::Left),
            MouseEventKind::Down(MouseButton::Right),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            assert_eq!(map.action(event(kind, 42, 2)), Action::default());
        }
        assert_eq!(
            map.action(MouseEvent {
                modifiers: KeyModifiers::SHIFT,
                ..event(MouseEventKind::Down(MouseButton::Left), 42, 2)
            }),
            Action::default()
        );
    }
}
