//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, a
//! write is sent or refused as the model's is and the notes show the
//! reactions the model says.

use std::collections::HashSet;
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

/// The model's targets, a and b, as notes on the home timeline, with the
/// reaction of the account reading them on those `server` has it on.
fn targets(server: &HashSet<(String, String)>, who: &str) -> Vec<Note> {
    ["a", "b"]
        .iter()
        .map(|id| {
            let mine = server.contains(&(who.to_string(), (*id).to_string()));
            let reaction = mine.then_some("👍");
            serde_json::from_value(json!({
                "id": id, "text": id, "user": {"username": "alice"},
                "myReaction": reaction,
                "reactions": if mine { json!({"👍": 1}) } else { json!({}) },
            }))
            .unwrap()
        })
        .collect()
}

/// The answer the server gives to `job`, sent as `who`, taken. A reaction
/// stays in `server`.
fn answer(server: &mut HashSet<(String, String)>, who: &str, job: Job) -> Event {
    match job {
        Job::Timeline { kind, until } => Event::Timeline {
            kind,
            until,
            result: Ok(if kind == TimelineKind::Home {
                targets(server, who)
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
        Job::React { id, reaction, had } => {
            server.insert((who.to_string(), id.clone()));
            Event::Reacted {
                id,
                reaction,
                had,
                result: Ok(()),
            }
        }
        Job::ReadAhead { id } => Event::ReadAhead {
            id,
            result: Ok(Box::default()),
        },
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it, the account in use and the
/// reactions the server took, by account and note.
struct Replay {
    app: App,
    who: String,
    server: HashSet<(String, String)>,
}

impl Replay {
    /// `jobs`, each with the account it is sent as.
    fn sent(&self, jobs: Jobs) -> Vec<(u64, Job, String)> {
        jobs.into_iter()
            .map(|(seq, job)| (seq, job, self.who.clone()))
            .collect()
    }
}

impl ledger::Client for Replay {
    type Sent = (u64, Job, String);

    fn select(&mut self, target: &str) {
        let list = &mut self.app.timelines[TimelineKind::Home.index()];
        list.selected = list
            .items
            .iter()
            .position(|n| n.id == target)
            .expect("the target is on home");
    }

    fn press(&mut self, key: Key) -> Vec<Self::Sent> {
        let jobs = self.app.handle_key(key.event());
        self.sent(jobs)
    }

    fn poll(&mut self, now: Instant) -> Vec<Self::Sent> {
        let jobs = self.app.poll_read_ahead(now);
        self.sent(jobs)
    }

    fn switch(&mut self, first: bool) -> Vec<Self::Sent> {
        self.who = (if first { "me" } else { "you" }).to_string();
        let jobs = self.app.switched_to(Some(account(&self.who)), ORIGIN);
        self.sent(jobs)
    }

    fn answer(&mut self, (seq, job, who): Self::Sent) -> Vec<Self::Sent> {
        let event = answer(&mut self.server, &who, job);
        let jobs = self.app.handle_answer(seq, event);
        self.sent(jobs)
    }

    fn kind((_, job, _): &Self::Sent) -> Option<Kind> {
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
        self.app.pending
    }

    fn holds_nothing(&self) -> bool {
        self.app.writes.is_empty()
    }

    fn shows(&self, target: &str) -> bool {
        self.app.timelines[TimelineKind::Home.index()]
            .items
            .iter()
            .any(|n| n.id == target && n.my_reaction.is_some())
    }
}

#[test]
fn the_ledger_model_replays() {
    ledger::replay(|| {
        let (app, jobs) = App::new(Some(account("me")), ORIGIN);
        let replay = Replay {
            app,
            who: "me".into(),
            server: HashSet::new(),
        };
        let jobs = replay.sent(jobs);
        (replay, jobs)
    });
}
