//! How many notifications are unread, by the server's read marker. The marker
//! is asked for once a minute and moved when the Notifications tab shows newer
//! ones. A move that failed is not sent again for the same notification.
use std::time::{Duration, Instant};

use crate::error::Result;

/// How long after one poll of the notifications the next is due.
const POLL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(crate) struct Unread {
    /// When the notifications were last asked for.
    polled_at: Option<Instant>,
    /// The newest notification read, as the marker or this run has it.
    seen: Option<String>,
    /// The count the server gave with its marker, until a mark replaces it.
    server_count: Option<usize>,
    /// Whether the server's marker has been read, so a mark may be sent.
    marker_ready: bool,
    /// The job asking for the marker and the count.
    syncing: Option<u64>,
    /// The job moving the marker, and the notification it moves it to.
    marking: Option<(u64, String)>,
    /// The notification whose mark failed, not sent again until the next sync.
    failed_mark: Option<String>,
    /// The number the Notifications tab shows.
    count: usize,
}

impl Unread {
    /// The number the Notifications tab shows.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Whether the notifications are due to be asked for at `now`; if so,
    /// they count as asked.
    pub(super) fn poll(&mut self, now: Instant) -> bool {
        let due = self
            .polled_at
            .is_none_or(|at| now.saturating_duration_since(at) >= POLL);
        if due {
            self.polled_at = Some(now);
        }
        due
    }

    /// Whether the marker may be asked for, with nothing about it on its way.
    pub(super) fn may_sync(&self) -> bool {
        self.syncing.is_none() && self.marking.is_none()
    }

    /// Job `seq` asks for the marker and the count. A mark that failed may be
    /// tried again once it is answered.
    pub(super) fn syncing(&mut self, seq: u64) {
        self.syncing = Some(seq);
        self.failed_mark = None;
    }

    /// The marker and count job `seq` read; an answer to an older job is
    /// dropped.
    pub(super) fn synced(&mut self, seq: u64, result: Result<(Option<String>, Option<usize>)>) {
        if self.syncing != Some(seq) {
            return;
        }
        self.syncing = None;
        if let Ok((marker, count)) = result {
            self.marker_ready = true;
            self.seen = marker;
            self.server_count = count;
        }
    }

    /// The notification to move the marker to, when `newest` is newer than
    /// the one read and nothing about the marker is on its way.
    pub(super) fn to_mark(&self, newest: Option<&str>) -> Option<String> {
        let newest = newest?;
        (self.marker_ready
            && self.may_sync()
            && self.is_new(newest)
            && self.failed_mark.as_deref() != Some(newest))
        .then(|| newest.to_string())
    }

    /// Job `seq` moves the marker to `id`; nothing counts as unread meanwhile.
    pub(super) fn marking(&mut self, seq: u64, id: String) {
        self.marking = Some((seq, id));
        self.count = 0;
    }

    /// Takes what job `seq` did to the marker at `id`, and returns the error
    /// to show when it failed. An answer to an older job is dropped.
    pub(super) fn marked(&mut self, seq: u64, id: String, result: Result<()>) -> Option<String> {
        if self.marking.as_ref().map(|(s, _)| *s) != Some(seq) {
            return None;
        }
        self.marking = None;
        match result {
            Ok(()) => {
                self.seen = Some(id);
                self.server_count = None;
                None
            }
            Err(e) => {
                self.failed_mark = Some(id);
                Some(e.message().to_string())
            }
        }
    }

    /// Count again from the notifications loaded, `ids`. Before the server's
    /// marker is read, the newest of them counts as read while `shown`.
    pub(super) fn recount<'a>(&mut self, ids: impl Iterator<Item = &'a str> + Clone, shown: bool) {
        if !self.marker_ready
            && shown
            && let Some(newest) = newest(ids.clone())
            && self.is_new(newest)
        {
            self.seen = Some(newest.to_string());
        }
        self.count = if self.marking.is_some() {
            0
        } else if let Some(count) = self.server_count {
            count
        } else {
            ids.filter(|id| self.is_new(id)).count()
        };
    }

    /// Whether notification `id` is newer than the one read.
    fn is_new(&self, id: &str) -> bool {
        self.seen
            .as_deref()
            .is_none_or(|seen| id_order(id, seen).is_gt())
    }
}

/// The newest of the notification IDs `ids`.
pub(super) fn newest<'a>(ids: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    ids.max_by(|a, b| id_order(a, b))
}

/// Mastodon's IDs are numbers in text, so a longer one is newer.
fn id_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}
