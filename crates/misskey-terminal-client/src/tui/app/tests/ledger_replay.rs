//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, and a
//! write is sent or refused as the model's is.

use std::time::Instant;

use serde_json::json;
use terminal_kit::test_support::ledger::{self, Key, Kind};

use crate::api::types::Note;
use crate::tui::app::{App, Event, Job, Jobs, Session, TimelineKind};

const ORIGIN: &str = "https://misskey.test";

/// The two accounts the model switches between, on one server.
fn account(name: &str) -> Session {
    Session {
        service: ORIGIN.into(),
        user_id: format!("u-{name}"),
        username: name.into(),
        token: "fake-token-for-tests".into(),
        permissions: crate::miauth::PERMISSIONS
            .iter()
            .map(|p| (*p).to_string())
            .collect(),
    }
}

/// The model's targets, a and b, as notes on the home timeline.
fn targets() -> Vec<Note> {
    ["a", "b"]
        .iter()
        .map(|id| {
            serde_json::from_value(json!({"id": id, "text": id, "user": {"username": "alice"}}))
                .unwrap()
        })
        .collect()
}

/// The answer the server gives to `job`, taken.
fn answer(job: Job) -> Event {
    match job {
        Job::Timeline { kind, until } => Event::Timeline {
            kind,
            until,
            result: Ok(if kind == TimelineKind::Home {
                targets()
            } else {
                Vec::new()
            }),
        },
        Job::Notifications { until } => Event::Notifications {
            until,
            result: Ok(Vec::new()),
        },
        Job::Unread => Event::Unread(Ok((None, false))),
        Job::ChatHistory => Event::ChatHistory(Ok(Vec::new())),
        Job::React { id, reaction, had } => Event::Reacted {
            id,
            reaction,
            had,
            result: Ok(()),
        },
        Job::ReadAhead { id } => Event::ReadAhead {
            id,
            result: Ok(Box::default()),
        },
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it.
struct Replay(App);

impl ledger::Client for Replay {
    type Sent = (u64, Job);

    fn select(&mut self, target: &str) {
        let list = &mut self.0.timelines[TimelineKind::Home.index()];
        list.selected = list
            .items
            .iter()
            .position(|n| n.id == target)
            .expect("the target is on home");
    }

    fn press(&mut self, key: Key) -> Jobs {
        self.0.handle_key(key.event())
    }

    fn poll(&mut self, now: Instant) -> Jobs {
        self.0.poll_read_ahead(now)
    }

    fn switch(&mut self, first: bool) -> Jobs {
        let next = account(if first { "me" } else { "you" });
        self.0.switched_to(Some(next), ORIGIN)
    }

    fn answer(&mut self, (seq, job): Self::Sent) -> Jobs {
        self.0.handle_answer(seq, answer(job))
    }

    fn kind((_, job): &Self::Sent) -> Option<Kind> {
        match job {
            Job::Timeline {
                kind: TimelineKind::Home,
                until: None,
            } => Some(Kind::Read),
            Job::React { id, .. } => Some(Kind::Write(id.clone())),
            Job::ReadAhead { id } => Some(Kind::Ahead(id.clone())),
            _ => None,
        }
    }

    fn pending(&self) -> usize {
        self.0.pending
    }

    fn holds_nothing(&self) -> bool {
        self.0.writes.is_empty()
    }
}

#[test]
fn the_ledger_model_replays() {
    ledger::replay(|| {
        let (app, jobs) = App::new(Some(account("me")), ORIGIN);
        (Replay(app), jobs)
    });
}
