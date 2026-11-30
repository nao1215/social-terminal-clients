use super::*;
use terminal_kit::test_support::keys::{Client, Place, Screen};

#[test]
fn common_keys_contract() {
    terminal_kit::test_support::keys::common_keys_contract::<App>();
}

impl Client for App {
    fn new(authenticated: bool, place: Place) -> Self {
        let (mut app, note) = fixture();
        if !authenticated {
            app.public.clear();
        }
        match place {
            Place::Timeline => {}
            Place::SearchResults => {
                app.start_search("#test".into());
            }
            Place::Columns => {
                app.extra.columns = vec!["Home".into()];
                app.extra.column_lists = vec![app.lists[0].clone()];
                app.extra.column = Some(0);
            }

            Place::Profile | Place::OtherProfile => {
                app.tab = Tab::Profile;
                if place == Place::OtherProfile {
                    app.extra.author = Some("alice".into());
                }
            }
            Place::Notifications => app.tab = Tab::Notifications,
            Place::Chat => app.tab = Tab::Chat,
            Place::Thread => app.threads.push((note, List::default())),
        }
        app
    }
    fn key(&mut self, key: KeyCode) -> usize {
        App::key(self, KeyEvent::from(key)).len()
    }
    fn screen(&self) -> Screen {
        use crate::tui::extras::{Dialog, Purpose};
        if let Some(dialog) = &self.extra.dialog {
            return match dialog {
                Dialog::Accounts { .. } => Screen::Accounts,
                Dialog::Input {
                    purpose: Purpose::Search,
                    ..
                } => Screen::Search,
                _ => Screen::Other,
            };
        }
        match &self.overlay {
            Some(Overlay::Settings(_)) => Screen::Settings,
            Some(Overlay::Help(_)) => Screen::Help,
            Some(Overlay::Themes { .. }) => Screen::Themes,
            Some(Overlay::Compose { .. }) => Screen::Compose,
            Some(_) => Screen::Other,
            None => Screen::Content(if !self.threads.is_empty() {
                Place::Thread
            } else {
                match self.tab {
                    Tab::Home if self.searching() => Place::SearchResults,
                    Tab::Home if self.extra.column.is_some() => Place::Columns,
                    Tab::Home => Place::Timeline,
                    Tab::Profile if self.extra.author.is_some() => Place::OtherProfile,
                    Tab::Profile => Place::Profile,
                    Tab::Notifications => Place::Notifications,
                    Tab::Chat => Place::Chat,
                }
            }),
        }
    }
    fn text(&self) -> Option<String> {
        if let Some(crate::tui::extras::Dialog::Input { text, .. }) = &self.extra.dialog {
            return Some(text.text());
        }
        match &self.overlay {
            Some(Overlay::Compose { text, .. }) => Some(text.text()),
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
