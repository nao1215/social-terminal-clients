//! Speculative threads for the current account.
use super::unread::newest;
use super::{App, Duration, Event, HashMap, Instant, Job, Jobs, Tab};
use crate::tui::worker::Thread;

const FRESH: Duration = Duration::from_secs(15);

#[derive(Default)]
pub(super) struct ReadAhead {
    dwell: terminal_kit::dwell::Dwell,
    reading: HashMap<u64, String>,
    kept: Vec<(String, Instant, Thread)>,
}

impl App {
    /// Background reads do not put a spinner on the selected timeline.
    pub(crate) fn poll_read_ahead(&mut self, now: Instant) -> Jobs {
        self.count_notifications();
        let mut jobs = Vec::new();
        if self.session.is_some() && self.notifications.waiting.is_none() && self.unread.poll(now) {
            jobs.extend(self.load_tab(Tab::Notifications, false));
            if self.unread.may_sync() {
                let job = self.job(Job::NotificationState);
                self.unread.syncing(job.0);
                jobs.push(job);
            }
        }
        if self.notifications_shown()
            && let Some(id) = self.unread.to_mark(newest(
                self.notifications.items.iter().map(|n| n.id.as_str()),
            ))
        {
            let job = self.job(Job::MarkNotifications { id: id.clone() });
            self.unread.marking(job.0, id);
            jobs.push(job);
        }
        let selected = (self.overlay.is_none()
            && !self.search.editing
            && self.threads.is_empty()
            && self.session.is_some()
            && self.tab != Tab::Chat)
            .then(|| self.selected().map(|s| s.id.clone()))
            .flatten();
        if !self
            .read_ahead
            .dwell
            .ready(selected.as_deref(), now, Duration::from_millis(400))
        {
            return jobs;
        }
        let Some(id) = selected else { return jobs };
        if self.read_ahead.reading.values().any(|s| s == &id)
            || self
                .read_ahead
                .kept
                .iter()
                .any(|(s, at, _)| s == &id && now.saturating_duration_since(*at) < FRESH)
        {
            return jobs;
        }
        let (seq, job) = self.job(Job::Thread { id: id.clone() });
        self.waiting.remove(&seq);
        self.read_ahead.reading.insert(seq, id);
        jobs.push((seq, job));
        jobs
    }

    pub(super) fn invalidate_read_ahead(&mut self) {
        self.read_ahead.kept.clear();
        for seq in self.read_ahead.reading.keys() {
            self.waiting.remove(seq);
            for th in &mut self.threads {
                if th.rows.waiting == Some(*seq) {
                    th.rows.waiting = None;
                }
            }
        }
        self.read_ahead.reading.clear();
        self.read_ahead.dwell = Default::default();
    }

    pub(super) fn read_ahead_answer(&mut self, seq: u64, ev: &Event) -> bool {
        let Some(id) = self.read_ahead.reading.remove(&seq) else {
            return false;
        };
        if let Event::Thread {
            result: Ok(thread), ..
        } = ev
        {
            self.read_ahead.kept.retain(|(s, _, _)| s != &id);
            if self.read_ahead.kept.len() == 8 {
                self.read_ahead.kept.remove(0);
            }
            self.read_ahead
                .kept
                .push((id, Instant::now(), *thread.clone()));
        }
        !self.waiting.contains(&seq)
    }

    pub(super) fn cached_thread(&mut self, id: &str) -> Option<(Thread, bool)> {
        let i = self.read_ahead.kept.iter().position(|(s, _, _)| s == id)?;
        let (_, at, thread) = self.read_ahead.kept.remove(i);
        Some((thread, at.elapsed() < FRESH))
    }

    pub(super) fn reading_thread(&self, id: &str) -> Option<u64> {
        self.read_ahead
            .reading
            .iter()
            .find_map(|(seq, s)| (s == id).then_some(*seq))
    }

    /// Count the unread notifications again from those loaded.
    pub(super) fn count_notifications(&mut self) {
        let shown = self.notifications_shown();
        let ids = self.notifications.items.iter().map(|n| n.id.as_str());
        self.unread.recount(ids, shown);
    }

    /// Whether the Notifications tab is what is on the screen.
    fn notifications_shown(&self) -> bool {
        self.tab == Tab::Notifications && self.overlay.is_none() && self.threads.is_empty()
    }
}
