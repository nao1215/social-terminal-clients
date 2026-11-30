use super::*;
use terminal_kit::test_support::keys::{Client, Place, Screen};

#[test]
fn common_keys_contract() {
    terminal_kit::test_support::keys::common_keys_contract::<App>();
}

impl Client for App {
    fn new(authenticated: bool, place: Place) -> Self {
        let mut app = logged_in(&["1", "2", "3"]);
        app.color_depth = crate::tui::theme::ColorDepth::TrueColor;
        if !authenticated {
            app.session = None;
        }
        match place {
            Place::Timeline => {}
            Place::SearchResults => {
                app.search.tab = Some(app.tab);
                app.search.return_to = Some(app.tab);
            }
            Place::Columns => {
                app.columns.add(crate::tui::columns::Source::Home);
                app.tab = Tab::Columns;
            }

            Place::Profile | Place::OtherProfile => {
                app.tab = Tab::Profile;
                app.profile.who = Some(if place == Place::OtherProfile {
                    crate::tui::worker::Who::Id("alice".into())
                } else {
                    crate::tui::worker::Who::Me
                });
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
                    Tab::Timeline(_) if self.search.tab == Some(self.tab) => Place::SearchResults,
                    Tab::Timeline(_) => Place::Timeline,
                    Tab::Profile
                        if matches!(self.profile.who, Some(crate::tui::worker::Who::Id(_))) =>
                    {
                        Place::OtherProfile
                    }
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
