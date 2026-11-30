use super::*;
use terminal_kit::test_support::keys::{Client, Place, Screen};

#[test]
fn common_keys_contract() {
    terminal_kit::test_support::keys::common_keys_contract::<App>();
}

impl Client for App {
    fn new(authenticated: bool, place: Place) -> Self {
        let mut app = logged_in();
        app.color_depth = ColorDepth::TrueColor;
        if !authenticated {
            app.session = None;
        }
        match place {
            Place::Timeline => {}
            Place::SearchResults => {
                app.search.active = Some(SearchMode::Accounts);
            }
            Place::Columns => {
                app.columns.add(crate::tui::columns::Source::Following);
                app.tab = Tab::Columns;
            }

            Place::Profile | Place::OtherProfile => {
                app.tab = Tab::Profile;
                if place == Place::OtherProfile {
                    app.profile.actor = Some("did:plc:alice".into());
                    app.profile.came_from = Some(Tab::Timeline);
                }
            }
            Place::Notifications => app.tab = Tab::Notifications,
            Place::Chat => app.tab = Tab::Chat,
            Place::Thread => app.threads.push(ThreadView::default()),
        }
        app
    }
    fn key(&mut self, key: KeyCode) -> usize {
        App::handle_key(self, KeyEvent::from(key)).len()
    }
    fn screen(&self) -> Screen {
        if self.login.is_some() {
            return Screen::Other;
        }
        match &self.overlay {
            Some(Overlay::Settings { .. }) => Screen::Settings,
            Some(Overlay::Help { .. }) => Screen::Help,
            Some(Overlay::Accounts { .. }) => Screen::Accounts,
            Some(Overlay::Themes { .. }) => Screen::Themes,
            Some(Overlay::Compose(_)) => Screen::Compose,
            Some(Overlay::Search) => Screen::Search,
            Some(_) => Screen::Other,
            None => Screen::Content(if !self.threads.is_empty() {
                Place::Thread
            } else {
                match self.tab {
                    Tab::Timeline if self.search.active.is_some() => Place::SearchResults,
                    Tab::Timeline => Place::Timeline,
                    Tab::Profile if self.profile.actor.is_some() => Place::OtherProfile,
                    Tab::Profile => Place::Profile,
                    Tab::Notifications => Place::Notifications,
                    Tab::Chat => Place::Chat,
                    Tab::Columns => Place::Columns,
                }
            }),
        }
    }
    fn text(&self) -> Option<String> {
        match &self.overlay {
            Some(Overlay::Compose(c)) => Some(c.input.text()),
            Some(Overlay::Search) => Some(self.search.input.text()),
            _ => None,
        }
    }
    fn theme(&self) -> String {
        self.theme.name.to_string()
    }
    fn quit(&self) -> bool {
        self.quit
    }
}

#[test]
fn settings_help_and_hint_are_available_from_the_timeline() {
    let app = logged_in();
    let global = crate::tui::keys::HELP
        .iter()
        .find(|s| s.title == "Global")
        .unwrap();
    assert!(global.keys.iter().any(|(key, _)| *key == "s"));
    assert!(
        crate::tui::keys::hints(&app)
            .iter()
            .any(|(key, _)| *key == "s")
    );
}
