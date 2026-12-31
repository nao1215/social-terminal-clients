//! Streaming updates and polling fallback share the held-arrival buffer.
use super::{App, Duration, Event, Job, Status, Tab, TimelineKind, timeline_index};
use crate::tui::{
    columns::Source,
    worker::{self, ColumnPage},
};
use terminal_kit::new_posts::{self, Sink};

fn key(s: &Status) -> String {
    s.id.clone()
}
fn order(s: &Status) -> String {
    s.created_at.clone()
}
fn visible(mut items: Vec<Status>) -> Vec<Status> {
    items.iter_mut().for_each(Status::prepare_filters);
    items.retain(|s| !s.hidden());
    items
}
fn page(event: Event) -> std::result::Result<(Vec<Status>, Option<String>), String> {
    let result = match event {
        Event::Timeline { result, .. } => result.map(|p| {
            let next = worker::next_of(&p, |s| &s.id);
            (visible(p.items), next)
        }),
        Event::Column { result, .. } => result.map(|p| match p {
            ColumnPage::Posts((items, next)) => (visible(items), next),
            _ => (vec![], None),
        }),
        Event::Profile { result, .. } => result.map(|p| {
            let next = worker::next_of(&p.posts, |s| &s.id);
            (visible(p.posts.items), next)
        }),
        _ => return Err("unexpected timeline response".into()),
    };
    result.map_err(|e| e.to_string())
}
fn update(text: &str) -> std::result::Result<Vec<Status>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if value["event"] != "update" {
        return Ok(vec![]);
    }
    let payload = value["payload"]
        .as_str()
        .ok_or("missing streaming payload")?;
    let status = serde_json::from_str(payload).map_err(|e| e.to_string())?;
    Ok(visible(vec![status]))
}
fn stream(job: &Job) -> Option<Vec<(&'static str, String)>> {
    Some(match job {
        Job::Timeline { kind, .. } => vec![(
            "stream",
            match kind {
                TimelineKind::Home => "user",
                TimelineKind::Local => "public:local",
                TimelineKind::Public => "public",
            }
            .into(),
        )],
        Job::Column { source, .. } => match source {
            Source::Home => vec![("stream", "user".into())],
            Source::List { id, .. } => vec![("stream", "list".into()), ("list", id.clone())],
            Source::Tag(tag) => vec![("stream", "hashtag".into()), ("tag", tag.clone())],
            _ => return None,
        },
        _ => return None,
    })
}
fn run(sink: Sink<Status>, origin: String, token: Option<String>, job: Job) {
    let client = crate::api::Client::new(&origin).with_token(token.clone());
    let interval = new_posts::interval(&origin);
    let fetch = || {
        new_posts::catch_up(
            &sink,
            |cursor| {
                let mut job = job.clone();
                match &mut job {
                    Job::Timeline { max_id, .. } | Job::Profile { max_id, .. } => {
                        *max_id = cursor.map(str::to_owned);
                    }
                    Job::Column { next, .. } => *next = cursor.map(str::to_owned),
                    _ => {}
                }
                page(worker::run(job, &client))
            },
            key,
            order,
        )
    };
    if interval == Duration::from_secs(60)
        && let Some(query) = stream(&job)
    {
        // Never follow an https server's stream to plain http with the token.
        let endpoint = client
            .streaming_origin()
            .filter(|e| {
                !origin.starts_with("https:") || e.starts_with("https:") || e.starts_with("wss:")
            })
            .unwrap_or_else(|| origin.clone());
        let pairs: Vec<_> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
        if let Ok(url) = new_posts::stream_url(&endpoint, "/api/v1/streaming", &pairs) {
            let result = new_posts::websocket(
                &sink,
                &url,
                token.as_deref(),
                &[],
                || {
                    sink.offer(fetch()?, key, order);
                    Ok(())
                },
                |text| {
                    sink.offer(update(text)?, key, order);
                    Ok(())
                },
            );
            if let Err(why) = result {
                sink.paused(&why);
            }
        }
    }
    // GoToSocial and several Pleroma deployments do not expose this endpoint.
    new_posts::poll(sink.clone(), interval, fetch, key, order);
}
impl App {
    fn arrival_id(&self, source: &str) -> String {
        format!(
            "{}:{}:{source}",
            self.origin,
            self.session.as_ref().map_or("", |s| s.user_id.as_str())
        )
    }
    pub(crate) fn new_posts_id(&self) -> Option<String> {
        if !self.threads.is_empty() || self.search_results() {
            return None;
        }
        if self.in_deck() {
            let c = self.deck.columns.get(self.deck.focus)?;
            return (c.source != Source::Notifications)
                .then(|| self.arrival_id(&format!("column:{}", c.id)));
        }
        if self.tab == Tab::Profile {
            return self
                .profile
                .account
                .as_ref()
                .map(|a| self.arrival_id(&format!("author:{}", a.id)));
        }
        self.tab
            .kind()
            .map(|k| self.arrival_id(&format!("tab:{}", timeline_index(k))))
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
    pub(crate) fn check_new_posts(&mut self) -> bool {
        let mut sources = Vec::new();
        if self.settings.as_ref().and_then(|s| s.check_new_posts) != Some(false) {
            for c in &self.deck.columns {
                if c.source != Source::Notifications && c.posts.loaded {
                    sources.push((
                        self.arrival_id(&format!("column:{}", c.id)),
                        Job::Column {
                            id: c.id,
                            source: c.source.clone(),
                            next: None,
                        },
                        &c.posts.items,
                    ));
                }
            }
            for kind in [
                TimelineKind::Home,
                TimelineKind::Local,
                TimelineKind::Public,
            ] {
                let list = &self.timelines[timeline_index(kind)];
                if list.loaded {
                    sources.push((
                        self.arrival_id(&format!("tab:{}", timeline_index(kind))),
                        Job::Timeline { kind, max_id: None },
                        &list.items,
                    ));
                }
            }
            if self.profile.posts.loaded
                && let Some(account) = &self.profile.account
            {
                sources.push((
                    self.arrival_id(&format!("author:{}", account.id)),
                    Job::Profile {
                        id: Some(account.id.clone()),
                        max_id: None,
                    },
                    &self.profile.posts.items,
                ));
            }
        }
        self.new_posts
            .retain(&sources.iter().map(|s| s.0.clone()).collect::<Vec<_>>());
        for (id, job, shown) in sources {
            let origin = self.origin.clone();
            let token = self.session.as_ref().map(|s| s.token.clone());
            self.new_posts.ensure(id, shown, key, order, move |sink| {
                run(sink, origin, token, job);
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
        let list = if self.in_deck() {
            &mut self.deck.columns[self.deck.focus].posts
        } else if self.tab == Tab::Profile {
            &mut self.profile.posts
        } else if let Some(kind) = self.tab.kind() {
            &mut self.timelines[timeline_index(kind)]
        } else {
            return false;
        };
        if pending.load(&mut list.items, &mut list.selected, &mut list.offset, key) {
            list.pending_selection = None;
            return true;
        }
        list.items.clear();
        list.selected = 0;
        list.offset = 0;
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_ignores_notifications_and_keeps_boost_entry_identity() {
        assert!(
            update(r#"{"event":"notification","payload":"{}"}"#)
                .unwrap()
                .is_empty()
        );
        let text = serde_json::json!({"event":"update","payload":serde_json::json!({"id":"boost", "reblog":{"id":"original"}}).to_string()}).to_string();
        assert_eq!(update(&text).unwrap()[0].id, "boost");
        assert!(update(r#"{"event":"update","payload":"invalid"}"#).is_err());
    }
}
