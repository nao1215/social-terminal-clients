//! Relay subscriptions continue after EOSE and reconnect from the newest event.
use super::{App, Event, Tab};
use crate::tui::worker::{Target, Worker};
use crate::{
    api::{
        Client,
        relay::{Filter, RelayMessage},
    },
    config::Config,
};
use std::{sync::Arc, time::Duration};
use terminal_kit::new_posts::{self, Sink};
fn key(event: &Event) -> String {
    event.id.clone()
}
fn order(event: &Event) -> String {
    format!("{:020}", event.created_at)
}
fn received(text: &str, filter: &Filter) -> Result<Vec<Event>, String> {
    match RelayMessage::parse(text).map_err(|e| e.to_string())? {
        RelayMessage::Event(sub, event) if sub == "new-posts" => {
            event.verify().map_err(|e| e.to_string())?;
            Ok(if filter.matches(&event) {
                vec![event]
            } else {
                vec![]
            })
        }
        RelayMessage::Closed(sub, reason) if sub == "new-posts" => Err(reason),
        RelayMessage::Notice(reason) => Err(reason),
        _ => Ok(vec![]),
    }
}
fn run(sink: Sink<Event>, config: Arc<Config>, target: Target, since: u64) {
    let client = Client::new(&config);
    let mut filter = Filter {
        kinds: vec![1],
        since: Some(since),
        ..Filter::default()
    };
    match target {
        Target::Tab(Tab::Home) => {
            let mut delay = Duration::from_secs(1);
            loop {
                if !sink.active() {
                    return;
                }
                match client.home_filter() {
                    Ok(home) => {
                        filter = home.value;
                        filter.since = Some(since);
                        break;
                    }
                    Err(e) => {
                        sink.paused(&e.to_string());
                        if !sink.wait(delay) {
                            return;
                        }
                        delay = (delay * 2).min(Duration::from_secs(60));
                    }
                }
            }
        }
        Target::Tab(Tab::Profile) => filter.authors = vec![config.public.clone()],
        Target::Author(author) => filter.authors = vec![author],
        Target::Search(query) => {
            if let Some(tag) = query.strip_prefix('#') {
                filter.hashtags = vec![tag.into()];
            } else {
                filter.search = Some(query);
            }
        }
        _ => return,
    }
    filter.limit = new_posts::CAP + 1;
    let urls = if filter.search.is_some() {
        &config.search_relays
    } else {
        &config.relays
    };
    std::thread::scope(|scope| {
        for url in urls {
            let sink = sink.clone();
            let mut filter = filter.clone();
            let client = &client;
            scope.spawn(move || {
                let mut backoff = Duration::from_secs(1);
                while sink.active() {
                    let mut muted = match client.latest(10000) {
                        Ok(mutes) => mutes.value,
                        Err(e) => {
                            sink.paused(&e.to_string());
                            if !sink.wait(backoff) {
                                break;
                            }
                            backoff = (backoff * 2).min(Duration::from_secs(60));
                            continue;
                        }
                    };
                    let subscription = serde_json::json!(["REQ", "new-posts", filter, {"kinds":[10000], "authors":[client.config.public], "limit":1}]).to_string();
                    let mut newest = filter.since.unwrap_or(0);
                    let result = new_posts::websocket(
                        &sink,
                        url,
                        None,
                        &[subscription],
                        || Ok(()),
                        |text| {
                            if let RelayMessage::Event(sub, event) = RelayMessage::parse(text).map_err(|e| e.to_string())?
                                && sub == "new-posts" && event.kind == 10000 && event.pubkey == client.config.public {
                                event.verify().map_err(|e| e.to_string())?;
                                if muted.as_ref().is_none_or(|old| event.created_at >= old.created_at) {
                                    sink.retain(|e| !muted_event(e, &event));
                                    muted = Some(event);
                                }
                                return Ok(());
                            }
                            let mut notes = received(text, &filter)?;
                            if let Some(latest) = notes.iter().map(|e| e.created_at).max() {
                                newest = newest.max(latest);
                            }
                            if let Some(mutes) = &muted {
                                notes.retain(|e| !muted_event(e, mutes));
                            }
                            if !notes.is_empty() {
                                backoff = Duration::from_secs(1);
                            }
                            sink.offer(notes, key, order);
                            Ok(())
                        },
                    );
                    filter.since = Some(newest);
                    if let Err(why) = result {
                        sink.paused(&why);
                    }
                    if !sink.wait(backoff) {
                        break;
                    }
                    backoff = (backoff * 2).min(Duration::from_secs(60));
                }
            });
        }
    });
}
fn muted_event(event: &Event, list: &Event) -> bool {
    list.tag_values("p").any(|p| p == event.pubkey)
        || list
            .tag_values("e")
            .any(|id| id == event.id || event.tag_values("e").any(|e| e == id))
        || list
            .tag_values("word")
            .any(|w| event.content.to_lowercase().contains(&w.to_lowercase()))
        || list
            .tag_values("t")
            .any(|t| event.tag_values("t").any(|tag| tag == t))
}
impl App {
    pub(crate) fn new_posts_id(&self) -> Option<String> {
        if self.public.is_empty() || !self.threads.is_empty() || self.searching() {
            return None;
        }
        if self.tab == Tab::Home
            && let Some(i) = self.extra.column
        {
            let label = self.extra.columns.get(i)?;
            return (label != "notifications")
                .then(|| format!("{}:column:{i}:{label}", self.public));
        }
        match self.target() {
            Target::Tab(Tab::Home | Tab::Profile) | Target::Author(_) | Target::Search(_) => {
                Some(format!("{}:{:?}", self.public, self.target()))
            }
            _ => None,
        }
    }
    pub(crate) fn new_posts_count(&self) -> (usize, bool) {
        self.new_posts_id()
            .map(|id| self.new_posts.count(&id))
            .unwrap_or_default()
    }
    pub(crate) fn new_posts_reason(&self) -> Option<String> {
        self.new_posts_id()
            .and_then(|id| self.new_posts.reason(&id))
    }
    pub(crate) fn check_new_posts(&mut self, worker: &Worker) -> bool {
        let mut sources = Vec::new();
        if !self.public.is_empty() && self.settings.check_new_posts != Some(false) {
            for tab in [Tab::Home, Tab::Profile] {
                let list = &self.lists[tab.index()];
                let target = if tab == Tab::Profile {
                    self.extra
                        .author
                        .as_ref()
                        .map(|a| Target::Author(a.clone()))
                        .unwrap_or(Target::Tab(tab))
                } else {
                    Target::Tab(tab)
                };
                if list.loaded {
                    sources.push((format!("{}:{target:?}", self.public), target, &list.notes));
                }
            }
            for (i, label) in self.extra.columns.iter().enumerate() {
                if label == "notifications" {
                    continue;
                }
                let Some(list) = self.extra.column_lists.get(i).filter(|l| l.loaded) else {
                    continue;
                };
                let target = if label == "home" {
                    Target::Tab(Tab::Home)
                } else if let Some(author) = label.strip_prefix("author:") {
                    Target::Author(author.into())
                } else {
                    Target::Search(label.strip_prefix("search:").unwrap_or(label).into())
                };
                sources.push((
                    format!("{}:column:{i}:{label}", self.public),
                    target,
                    &list.notes,
                ));
            }
        }
        self.new_posts
            .retain(&sources.iter().map(|s| s.0.clone()).collect::<Vec<_>>());
        for (id, target, shown) in sources {
            let since = shown.iter().map(|e| e.created_at).max().unwrap_or(0);
            let config = worker.config();
            self.new_posts.ensure(id, shown, key, order, move |sink| {
                run(sink, config, target, since);
            });
        }
        self.new_posts.changed()
    }
    pub(super) fn load_new_posts(&mut self) -> bool {
        let Some(id) = self.new_posts_id() else {
            return false;
        };
        if self.new_posts.count(&id).0 == 0 {
            return false;
        }
        let mut pending = self.new_posts.take(&id);
        let list = self.list_mut();
        if pending.load(&mut list.notes, &mut list.selected, &mut 0, key) {
            return true;
        }
        list.notes.clear();
        list.selected = 0;
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eose_does_not_end_subscription_and_unverified_events_are_rejected() {
        let filter = Filter {
            kinds: vec![1],
            since: Some(100),
            ..Filter::default()
        };
        assert!(
            received(r#"["EOSE","new-posts"]"#, &filter)
                .unwrap()
                .is_empty()
        );
        assert!(received(r#"["CLOSED","new-posts","denied"]"#, &filter).is_err());
        let text = serde_json::json!(["EVENT","new-posts",{"id":"bad","pubkey":"bad","sig":"bad","kind":1,"created_at":101,"tags":[],"content":"new"}]).to_string();
        assert!(received(&text, &filter).is_err());
    }
}
