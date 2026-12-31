//! Timeline arrivals are kept outside the lists until R is pressed.
use super::{App, Duration, Event, Job, Note, Tab, TimelineKind};
use crate::tui::{
    columns::{Rows, Source},
    worker::{self, ColumnPage},
};
use terminal_kit::new_posts::{self, Sink};

fn key(note: &Note) -> String {
    note.id.clone()
}
fn order(note: &Note) -> String {
    note.created_at.clone()
}
fn visible(note: &Note) -> bool {
    !note.user.is_muted && !note.user.is_blocking && note.renote.as_ref().is_none_or(|n| visible(n))
}
fn page(event: Event) -> Result<(Vec<Note>, Option<String>), String> {
    let result = match event {
        Event::Timeline { result, .. } => result,
        Event::Column { result, .. } => result.map(|p| match p {
            ColumnPage::Notes(n) => n,
            _ => vec![],
        }),
        _ => return Err("unexpected timeline response".into()),
    };
    result
        .map(|notes| {
            let next = notes.last().map(key);
            (notes.into_iter().filter(visible).collect(), next)
        })
        .map_err(|e| e.to_string())
}
fn streaming_note(text: &str) -> Result<Vec<Note>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if value["type"] != "channel"
        || value["body"]["id"] != "new-posts"
        || value["body"]["type"] != "note"
    {
        return Ok(vec![]);
    }
    let note: Note =
        serde_json::from_value(value["body"]["body"].clone()).map_err(|e| e.to_string())?;
    Ok(if visible(&note) { vec![note] } else { vec![] })
}
fn channel(job: &Job) -> Option<(&'static str, serde_json::Value)> {
    use serde_json::json;
    Some(match job {
        Job::Timeline { kind, .. } => (
            match kind {
                TimelineKind::Home => "homeTimeline",
                TimelineKind::Local => "localTimeline",
                TimelineKind::Global => "globalTimeline",
                TimelineKind::Social => "hybridTimeline",
            },
            json!({}),
        ),
        Job::Column { source, .. } => match source {
            Source::Home => ("homeTimeline", json!({})),
            Source::List { id, .. } => ("userList", json!({"listId": id})),
            Source::Antenna { id, .. } => ("antenna", json!({"antennaId": id})),
            Source::Channel { id, .. } => ("channel", json!({"channelId": id})),
            _ => return None,
        },
        _ => return None,
    })
}
fn run(sink: Sink<Note>, origin: String, token: Option<String>, job: Job) {
    let client = crate::api::Client::new(&origin).with_token(token.clone());
    let interval = new_posts::interval(&origin);
    let fetch = || {
        new_posts::catch_up(
            &sink,
            |cursor| {
                let mut job = job.clone();
                match &mut job {
                    Job::Timeline { until, .. } | Job::Column { until, .. } => {
                        *until = cursor.map(str::to_owned);
                    }
                    _ => {}
                }
                page(worker::run(job, &client))
            },
            key,
            order,
        )
    };
    // HTTP-only atago fixtures exercise the same parsing and held-buffer path.
    if interval < Duration::from_secs(60) || channel(&job).is_none() {
        new_posts::poll(sink.clone(), interval, fetch, key, order);
        return;
    }
    let Some((name, params)) = channel(&job) else {
        return;
    };
    let query = token.as_deref().map(|t| vec![("i", t)]).unwrap_or_default();
    let Ok(url) = new_posts::stream_url(&origin, "/streaming", &query) else {
        return;
    };
    let message = serde_json::json!({"type":"connect", "body":{"channel":name,"id":"new-posts","params":params}}).to_string();
    let mut backoff = Duration::from_secs(1);
    while sink.active() {
        let result = new_posts::websocket(
            &sink,
            &url,
            None,
            std::slice::from_ref(&message),
            || {
                sink.offer(fetch()?, key, order);
                Ok(())
            },
            |text| {
                let notes = streaming_note(text)?;
                if !notes.is_empty() {
                    backoff = Duration::from_secs(1);
                }
                sink.offer(notes, key, order);
                Ok(())
            },
        );
        if let Err(why) = result {
            sink.paused(&why);
        }
        if !sink.wait(backoff) {
            break;
        }
        backoff = (backoff * 2).min(Duration::from_secs(60));
        // Recover arrivals from the interval when the connection was down.
        if let Ok(notes) = fetch() {
            sink.offer(notes, key, order);
        }
    }
}
impl App {
    fn arrival_id(&self, suffix: &str) -> String {
        format!(
            "{}:{}:{suffix}",
            self.origin,
            self.session.as_ref().map_or("", |s| s.user_id.as_str())
        )
    }
    pub(crate) fn new_posts_id(&self) -> Option<String> {
        if !self.threads.is_empty() || self.search_shown() {
            return None;
        }
        match self.tab {
            Tab::Timeline(kind) => Some(self.arrival_id(&format!("tab:{}", kind.index()))),
            Tab::Columns => self
                .columns
                .focused()
                .filter(|c| matches!(c.rows, Rows::Notes(_)))
                .map(|c| self.arrival_id(&format!("column:{}", c.id))),
            Tab::Profile => self
                .profile
                .user
                .as_ref()
                .map(|u| self.arrival_id(&format!("author:{}", u.id))),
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
    pub(crate) fn check_new_posts(&mut self) -> bool {
        let mut sources = Vec::new();
        if self.settings.check_new_posts != Some(false) {
            for kind in [
                TimelineKind::Home,
                TimelineKind::Local,
                TimelineKind::Global,
                TimelineKind::Social,
            ] {
                let list = &self.timelines[kind.index()];
                if list.loaded && (!kind.needs_login() || self.session.is_some()) {
                    sources.push((
                        self.arrival_id(&format!("tab:{}", kind.index())),
                        Job::Timeline { kind, until: None },
                        &list.items,
                    ));
                }
            }
            for c in &self.columns.items {
                if let Rows::Notes(list) = &c.rows
                    && list.loaded
                {
                    sources.push((
                        self.arrival_id(&format!("column:{}", c.id)),
                        Job::Column {
                            id: c.id,
                            source: c.source.clone(),
                            until: None,
                        },
                        &list.items,
                    ));
                }
            }
            if self.profile.notes.loaded
                && let Some(user) = &self.profile.user
            {
                sources.push((
                    self.arrival_id(&format!("author:{}", user.id)),
                    Job::Column {
                        id: 0,
                        source: Source::Author {
                            id: user.id.clone(),
                            username: user.username.clone(),
                        },
                        until: None,
                    },
                    &self.profile.notes.items,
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
        let list = match self.tab {
            Tab::Timeline(kind) => &mut self.timelines[kind.index()],
            Tab::Profile => &mut self.profile.notes,
            Tab::Columns => match self.columns.focused_mut().map(|c| &mut c.rows) {
                Some(Rows::Notes(list)) => list,
                _ => return false,
            },
            _ => return false,
        };
        if pending.load(&mut list.items, &mut list.selected, &mut list.offset, key) {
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
    fn channel_messages_keep_renote_ids_and_exclude_muted_users() {
        let message = |id: &str, muted| {
            serde_json::json!({"type":"channel","body":{"id":"new-posts","type":"note","body":{"id":id,"user":{"id":"author","isMuted":muted},"renote":{"id":"original"}}}}).to_string()
        };
        assert_eq!(
            streaming_note(&message("renote", false)).unwrap()[0].id,
            "renote"
        );
        assert!(streaming_note(&message("muted", true)).unwrap().is_empty());
        assert!(
            streaming_note(r#"{"type":"notification"}"#)
                .unwrap()
                .is_empty()
        );
    }
}
