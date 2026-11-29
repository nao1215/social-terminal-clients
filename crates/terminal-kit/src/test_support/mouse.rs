//! Events aimed at targets in a TestBackend frame.
use crate::mouse::{HitMap, Target};
use crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

/// Find the first visible cell of a target, without assuming widget geometry.
#[expect(
    clippy::panic,
    reason = "a missing target fails a client test with its frame still available"
)]
pub fn at(
    map: &HitMap,
    area: Rect,
    kind: MouseEventKind,
    target: impl Fn(Target) -> bool,
) -> MouseEvent {
    for row in area.y..area.bottom() {
        for column in area.x..area.right() {
            if map.lookup(column, row).is_some_and(&target) {
                return MouseEvent {
                    kind,
                    column,
                    row,
                    modifiers: KeyModifiers::NONE,
                };
            }
        }
    }
    panic!("target absent from drawn frame");
}

/// Client adapters for the same mouse and keyboard equivalence checks.
pub struct Client<A> {
    /// Fresh fixture with at least three posts and writable in-memory settings.
    pub new: fn() -> A,
    /// Draw a 120 by 40 TestBackend frame and return its text.
    pub draw: fn(&mut A) -> String,
    /// Clone the map recorded by the last draw.
    pub hits: fn(&A) -> HitMap,
    /// Dispatch a key and return the debug representation of resulting jobs.
    pub key: fn(&mut A, crossterm::event::KeyCode) -> String,
    /// Dispatch a mouse event and return the debug representation of its jobs.
    pub mouse: fn(&mut A, MouseEvent) -> String,
    /// Open the settings screen without loading files.
    pub settings: fn(&mut A),
    /// Index of the appended mouse preference.
    pub mouse_row: usize,
    /// Current capture preference.
    pub enabled: fn(&A) -> bool,
}

impl<A> Client<A> {
    /// Check real frames and dispatched jobs for scrolling, selection, Enter,
    /// tabs, theme rows, settings, disabled capture, and text input isolation.
    pub fn check(&self) {
        use crossterm::event::{KeyCode, MouseButton};
        let area = Rect::new(0, 0, 120, 40);
        let left = MouseEventKind::Down(MouseButton::Left);
        let mut pointer = (self.new)();
        let mut keyboard = (self.new)();
        for (kind, target, keys) in [
            (
                MouseEventKind::ScrollDown,
                Target::Item {
                    index: 0,
                    selected: 0,
                },
                vec![KeyCode::Char('j')],
            ),
            (
                MouseEventKind::ScrollUp,
                Target::Item {
                    index: 1,
                    selected: 1,
                },
                vec![KeyCode::Char('k')],
            ),
            (
                left,
                Target::Item {
                    index: 2,
                    selected: 0,
                },
                vec![KeyCode::Char('j'), KeyCode::Char('j')],
            ),
            (
                left,
                Target::Item {
                    index: 2,
                    selected: 2,
                },
                vec![KeyCode::Enter],
            ),
            (left, Target::Tab(1), vec![KeyCode::Char('2')]),
        ] {
            assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
            let event = at(&(self.hits)(&pointer), area, kind, |t| t == target);
            let actual = (self.mouse)(&mut pointer, event);
            let mut expected = String::new();
            for key in keys {
                expected = (self.key)(&mut keyboard, key);
            }
            // Moving more than one row may produce additional pagination jobs;
            // the final screen still has to match exactly.
            if target
                == (Target::Item {
                    index: 2,
                    selected: 2,
                })
            {
                assert_eq!(actual, expected);
            }
            assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
        }
        // A menu covers the timeline and its tabs. Selecting a new item must
        // not activate it until the next press on that selected row.
        pointer = (self.new)();
        keyboard = (self.new)();
        (self.settings)(&mut pointer);
        (self.settings)(&mut keyboard);
        (self.draw)(&mut pointer);
        let select = at(
            &(self.hits)(&pointer),
            area,
            left,
            |t| matches!(t, Target::Item { index, .. } if index == self.mouse_row),
        );
        (self.mouse)(&mut pointer, select);
        assert!((self.enabled)(&pointer));
        for _ in 0..self.mouse_row {
            (self.key)(&mut keyboard, KeyCode::Char('j'));
        }
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
        let activate = at(
            &(self.hits)(&pointer),
            area,
            left,
            |t| matches!(t, Target::Item { index, .. } if index == self.mouse_row),
        );
        (self.mouse)(&mut pointer, activate);
        (self.key)(&mut keyboard, KeyCode::Enter);
        assert!(!(self.enabled)(&pointer));
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
        (self.mouse)(&mut pointer, activate);
        assert!(!(self.enabled)(&pointer));
        (self.key)(&mut pointer, KeyCode::Enter);
        assert!((self.enabled)(&pointer));
        // Composer clicks and wheel reports do not move its cursor or insert j/k.
        pointer = (self.new)();
        (self.key)(&mut pointer, KeyCode::Char('n'));
        let before = (self.draw)(&mut pointer);
        for kind in [left, MouseEventKind::ScrollDown, MouseEventKind::ScrollUp] {
            (self.mouse)(
                &mut pointer,
                MouseEvent {
                    kind,
                    column: 10,
                    row: 5,
                    modifiers: KeyModifiers::NONE,
                },
            );
            assert_eq!((self.draw)(&mut pointer), before);
        }
        pointer = (self.new)();
        keyboard = (self.new)();
        (self.key)(&mut pointer, KeyCode::Char('T'));
        (self.key)(&mut keyboard, KeyCode::Char('T'));
        (self.draw)(&mut pointer);
        let next = at(
            &(self.hits)(&pointer),
            area,
            left,
            |t| matches!(t, Target::Item { index, selected } if index == selected + 1),
        );
        (self.mouse)(&mut pointer, next);
        (self.key)(&mut keyboard, KeyCode::Char('j'));
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
    }
}

impl<A> Client<A> {
    /// Compare column focus and wheel scrolling under an unfocused column
    /// against the existing left/right and j keys.
    pub fn check_columns(&self, setup: impl Fn(&mut A)) {
        use crossterm::event::{KeyCode, MouseButton};
        let mut pointer = (self.new)();
        let mut keyboard = (self.new)();
        setup(&mut pointer);
        setup(&mut keyboard);
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
        let right = Rect::new(60, 0, 60, 40);
        let click = at(
            &(self.hits)(&pointer),
            right,
            MouseEventKind::Down(MouseButton::Left),
            |t| t == Target::Column,
        );
        (self.mouse)(&mut pointer, click);
        (self.key)(&mut keyboard, KeyCode::Right);
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
        // Focus the left column again, then scroll the list on the right.
        (self.key)(&mut pointer, KeyCode::Left);
        (self.key)(&mut keyboard, KeyCode::Left);
        (self.draw)(&mut pointer);
        let wheel = at(
            &(self.hits)(&pointer),
            right,
            MouseEventKind::ScrollDown,
            |t| matches!(t, Target::Item { .. }),
        );
        (self.mouse)(&mut pointer, wheel);
        (self.key)(&mut keyboard, KeyCode::Right);
        (self.key)(&mut keyboard, KeyCode::Char('j'));
        assert_eq!((self.draw)(&mut pointer), (self.draw)(&mut keyboard));
    }
}
