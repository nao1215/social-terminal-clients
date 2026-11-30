//! The full-screen navigation promised by website/content/full-screen.md.
use crossterm::event::KeyCode;

/// Content beneath a menu, without an editor, error or pending confirmation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The logged-in home timeline, or its visitor login hint.
    Timeline,
    /// Search results after leaving the query editor.
    SearchResults,
    /// A timeline with a column.
    Columns,
    /// The account's own Profile tab, or its visitor login hint.
    Profile,
    /// Another account's public profile, opened from the timeline.
    OtherProfile,
    /// The notifications tab.
    Notifications,
    /// The conversation list, without a message editor.
    Chat,
    /// A post's thread over the timeline.
    Thread,
}

/// Observable screen, independent of each client's internal overlay types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Content with no menu or editor over it.
    Content(Place),
    /// Settings menu.
    Settings,
    /// Keyboard reference.
    Help,
    /// Account picker.
    Accounts,
    /// Theme picker.
    Themes,
    /// New post editor.
    Compose,
    /// Search query editor.
    Search,
    /// Any screen outside this contract; never accepted as a tested screen.
    Other,
}

/// Minimal adapter to real App dispatch. Fixtures and returned jobs stay offline.
pub trait Client: Sized {
    /// Make a fresh in-memory app at this location, with colors enabled.
    fn new(logged_in: bool, place: Place) -> Self;
    /// Dispatch through the public input entry and return the number of jobs.
    fn key(&mut self, key: KeyCode) -> usize;
    /// Inspect the actual app state, not the last key sent.
    fn screen(&self) -> Screen;
    /// Read the active text field, if any.
    fn text(&self) -> Option<String>;
    /// Name of the currently previewed theme.
    fn theme(&self) -> String;
    /// Whether the app has requested exit.
    fn quit(&self) -> bool;
}

/// Check shared menu keys, return paths, quit and isolation of editable text.
///
/// Menus consume keys before the content beneath them. Esc dismisses each menu;
/// q also dismisses these menus; ? dismisses help.
/// No jobs are executed, and opening these menus must not enqueue any.
pub fn common_keys_contract<C: Client>() {
    for logged_in in [true, false] {
        for place in [
            Place::Timeline,
            Place::SearchResults,
            Place::Columns,
            Place::Profile,
            Place::OtherProfile,
            Place::Notifications,
            Place::Chat,
            Place::Thread,
        ] {
            for (key, screen) in [
                ('s', Screen::Settings),
                ('?', Screen::Help),
                ('A', Screen::Accounts),
                ('T', Screen::Themes),
            ] {
                let mut app = C::new(logged_in, place);
                assert_eq!(app.screen(), Screen::Content(place));
                assert_eq!(app.key(KeyCode::Char(key)), 0);
                assert_eq!(
                    app.screen(),
                    screen,
                    "logged_in={logged_in}, {place:?}, {key}"
                );
                assert!(!app.quit());
                // Unrelated global shortcuts cannot replace an open menu.
                for ignored in ['s', 'A', 'T', '?'] {
                    if ignored == key {
                        continue;
                    }
                    assert_eq!(app.key(KeyCode::Char(ignored)), 0);
                    assert_eq!(app.screen(), screen, "menu {screen:?}, {ignored}");
                }
                let theme = app.theme();
                if screen == Screen::Themes {
                    assert_eq!(app.key(KeyCode::Char('j')), 0);
                    assert_ne!(app.theme(), theme);
                }
                assert_eq!(app.key(KeyCode::Esc), 0);
                assert_eq!(app.theme(), theme);
                assert_eq!(app.screen(), Screen::Content(place));
                assert!(!app.quit());
                assert_eq!(app.key(KeyCode::Char(key)), 0);
                if screen == Screen::Themes {
                    app.key(KeyCode::Char('j'));
                }
                assert_eq!(app.key(KeyCode::Char('q')), 0);
                assert_eq!(app.theme(), theme);
                assert_eq!(app.screen(), Screen::Content(place), "q closes {screen:?}");
                assert!(!app.quit());
            }
            for close in ['q', '?'] {
                let mut app = C::new(logged_in, place);
                app.key(KeyCode::Char('?'));
                assert_eq!(app.key(KeyCode::Char(close)), 0);
                assert_eq!(app.screen(), Screen::Content(place));
                assert!(!app.quit());
            }
            let mut app = C::new(logged_in, place);
            assert_eq!(app.key(KeyCode::Char('q')), 0);
            assert!(app.quit(), "q on {place:?}");
        }
        for (open, screen) in [('/', Screen::Search), ('n', Screen::Compose)] {
            // A visitor cannot publish; search is editable in both modes.
            if !logged_in && open == 'n' {
                continue;
            }
            let mut app = C::new(logged_in, Place::Timeline);
            assert_eq!(app.key(KeyCode::Char(open)), 0);
            assert_eq!(app.screen(), screen);
            assert!(app.text().is_some(), "the editor has a text field");
            let mut expected = app.text().unwrap_or_default();
            for c in "s?ATq/nv .jkRx+".chars() {
                expected.push(c);
                assert_eq!(app.key(KeyCode::Char(c)), 0);
                assert_eq!(app.text().as_deref(), Some(expected.as_str()));
                assert_eq!(app.screen(), screen);
                assert!(!app.quit());
            }
            assert_eq!(app.key(KeyCode::Esc), 0);
            assert_eq!(app.screen(), Screen::Content(Place::Timeline));
            assert!(!app.quit());
        }
        for place in [Place::Thread, Place::SearchResults] {
            let mut app = C::new(logged_in, place);
            assert_eq!(app.key(KeyCode::Esc), 0);
            assert_eq!(app.screen(), Screen::Content(Place::Timeline));
            assert_eq!(app.key(KeyCode::Esc), 0);
            assert_eq!(app.screen(), Screen::Content(Place::Timeline));
            assert!(!app.quit());
        }
    }
}
