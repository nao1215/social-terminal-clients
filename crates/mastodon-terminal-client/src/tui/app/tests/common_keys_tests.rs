use super::*;
use terminal_kit::test_support::keys::{Client, Place, Screen};

#[test]
fn common_keys_contract() {
    terminal_kit::test_support::keys::common_keys_contract::<App>();
}

impl Client for App {
    fn new(authenticated: bool, place: Place) -> Self {
        let mut app = with_home(&["1", "2", "3"]);
        app.apply_settings(Some(Settings::default()), ColorDepth::TrueColor);
        if !authenticated {
            app.session = None;
        }
        match place {
            Place::Timeline => {}
            Place::SearchResults => {
                app.search.back = Some(Tab::Home);
            }
            Place::Columns => {
                app.deck.add(crate::tui::columns::Source::Home);
            }

            Place::Profile | Place::OtherProfile => {
                app.tab = Tab::Profile;
                app.profile.id = Some(
                    if place == Place::OtherProfile {
                        "alice"
                    } else {
                        "7"
                    }
                    .into(),
                );
            }
            Place::Notifications => app.tab = Tab::Notifications,
            Place::Chat => app.tab = Tab::Chat,
            Place::Thread => app.threads.push(ThreadView {
                id: "1".into(),
                rows: List::default(),
            }),
        }
        app
    }
    fn key(&mut self, key: KeyCode) -> usize {
        App::handle_key(self, KeyEvent::from(key)).len()
    }
    fn screen(&self) -> Screen {
        match &self.overlay {
            Some(Overlay::Settings { .. }) => Screen::Settings,
            Some(Overlay::Help { .. }) => Screen::Help,
            Some(Overlay::Accounts { .. }) => Screen::Accounts,
            Some(Overlay::Themes { .. }) => Screen::Themes,
            Some(Overlay::Compose(_)) => Screen::Compose,
            Some(_) => Screen::Other,
            None if self.search.editing => Screen::Search,
            None => Screen::Content(if !self.threads.is_empty() {
                Place::Thread
            } else {
                match self.tab {
                    Tab::Home if self.search_results() => Place::SearchResults,
                    Tab::Home if self.in_deck() => Place::Columns,
                    Tab::Home | Tab::Local | Tab::Federated => Place::Timeline,
                    Tab::Profile if self.profile.id.as_deref() == Some("alice") => {
                        Place::OtherProfile
                    }
                    Tab::Profile => Place::Profile,
                    Tab::Notifications => Place::Notifications,
                    Tab::Chat => Place::Chat,
                }
            }),
        }
    }
    fn text(&self) -> Option<String> {
        match &self.overlay {
            Some(Overlay::Compose(c)) => Some(c.text.text()),
            None if self.search.editing => Some(self.search.input.text()),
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
