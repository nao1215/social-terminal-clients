//! Bluesky has no client timeline stream; poll the open feeds independently.
use super::{App, Feed, Post, Tab};
use crate::tui::{
    columns::{Rows, feed_of},
    worker::Worker,
};
use terminal_kit::new_posts;
fn key(post: &Post) -> String {
    post.uri.clone()
}
fn order(post: &Post) -> String {
    post.feed_indexed_at
        .as_ref()
        .unwrap_or(&post.indexed_at)
        .clone()
}
impl App {
    fn arrival_id(&self, source: &str) -> String {
        format!(
            "{}:{source}",
            self.session.as_ref().map_or("", |s| s.did.as_str())
        )
    }
    pub(crate) fn new_posts_id(&self) -> Option<String> {
        if !self.threads.is_empty() || self.search.active.is_some() {
            return None;
        }
        match self.tab {
            Tab::Timeline => Some(self.arrival_id("timeline")),
            Tab::Columns => self
                .columns
                .focused()
                .filter(|c| matches!(c.rows, Rows::Posts(_)))
                .map(|c| self.arrival_id(&format!("column:{}", c.id))),
            Tab::Profile => self
                .profile
                .profile
                .as_ref()
                .map(|p| self.arrival_id(&format!("author:{}", p.did))),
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
        if self.settings.check_new_posts != Some(false) && self.session.is_some() {
            if self.timeline.loaded {
                sources.push((
                    self.arrival_id("timeline"),
                    Feed::Timeline,
                    &self.timeline.items,
                ));
            }
            for c in &self.columns.items {
                if let Rows::Posts(list) = &c.rows
                    && list.loaded
                {
                    sources.push((
                        self.arrival_id(&format!("column:{}", c.id)),
                        feed_of(&c.source),
                        &list.items,
                    ));
                }
            }
            if self.profile.posts.loaded
                && let Some(p) = &self.profile.profile
            {
                sources.push((
                    self.arrival_id(&format!("author:{}", p.did)),
                    Feed::Author(p.did.clone()),
                    &self.profile.posts.items,
                ));
            }
        }
        self.new_posts
            .retain(&sources.iter().map(|s| s.0.clone()).collect::<Vec<_>>());
        let interval = new_posts::interval(self.session.as_ref().map_or("", |s| &s.service));
        for (id, feed, shown) in sources {
            let mut fetch = worker.arrivals(feed);
            self.new_posts.ensure(id, shown, key, order, move |sink| {
                let scan = sink.clone();
                new_posts::poll(
                    sink,
                    interval,
                    || new_posts::catch_up(&scan, &mut fetch, key, order),
                    key,
                    order,
                );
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
            Tab::Timeline => &mut self.timeline,
            Tab::Profile => &mut self.profile.posts,
            Tab::Columns => match self.columns.focused_mut().map(|c| &mut c.rows) {
                Some(Rows::Posts(list)) => list,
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
    fn a_custom_feed_repost_uses_its_arrival_time_and_keeps_the_existing_post_identity() {
        let raw: crate::api::types::Timeline = serde_json::from_value(serde_json::json!({"feed":[{
            "post":{"uri":"at://did:plc:me/app.bsky.feed.post/old", "indexedAt":"2026-01-01T00:00:00Z"},
            "reason":{"$type":"app.bsky.feed.defs#reasonRepost", "indexedAt":"2026-11-29T12:00:00Z"}
        }]})).unwrap();
        let posts = crate::timeline::feed_posts(raw.feed);
        assert_eq!(order(&posts[0]), "2026-11-29T12:00:00Z");
        assert_eq!(posts[0].indexed_at, "2026-01-01T00:00:00Z");
        assert_eq!(key(&posts[0]), "at://did:plc:me/app.bsky.feed.post/old");
    }
    #[test]
    fn a_polled_feed_is_parsed_with_the_same_identity_and_order_as_the_timeline() {
        let raw: crate::api::types::Timeline = serde_json::from_value(serde_json::json!({"feed":[{"post":{"uri":"at://did:plc:me/app.bsky.feed.post/new","cid":"new","author":{"did":"did:plc:me","handle":"me.test"},"indexedAt":"2026-11-29T12:00:00Z","record":{"text":"new"}}}]})).unwrap();
        let posts = crate::timeline::followed_posts(raw.feed, "did:plc:me");
        assert_eq!(key(&posts[0]), "at://did:plc:me/app.bsky.feed.post/new");
        assert_eq!(order(&posts[0]), "2026-11-29T12:00:00Z");
    }
}
