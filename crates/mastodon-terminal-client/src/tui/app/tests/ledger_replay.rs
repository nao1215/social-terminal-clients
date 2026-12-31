//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, and a
//! favourite is sent or refused as the model's write is.

use std::time::Instant;

use terminal_kit::test_support::ledger::{self, Key, Kind};

use crate::api::types::Account;
use crate::api::{Next, Page};
use crate::tui::app::{App, Event, Job, Jobs, Limits, Session, Status, TimelineKind};

const ORIGIN: &str = "http://127.0.0.1:9";

/// The two accounts the model switches between, on one server.
fn account(name: &str) -> Session {
    Session {
        service: ORIGIN.into(),
        user_id: format!("id-{name}"),
        username: name.into(),
        token: "fake-token-for-tests".into(),
        scopes: Vec::new(),
    }
}

/// The model's targets, a and b, as statuses on the home timeline.
fn targets() -> Vec<Status> {
    ["a", "b"]
        .iter()
        .map(|id| Status {
            id: (*id).into(),
            account: Account {
                id: "id-alice".into(),
                username: "alice".into(),
                acct: "alice".into(),
                ..Account::default()
            },
            content: format!("<p>{id}</p>"),
            visibility: "public".into(),
            ..Status::default()
        })
        .collect()
}

/// The answer the server gives to `job`, taken.
fn answer(job: Job) -> Event {
    match job {
        Job::Timeline { kind, max_id } => Event::Timeline {
            kind,
            max_id,
            result: Ok(Page {
                items: if kind == TimelineKind::Home {
                    targets()
                } else {
                    Vec::new()
                },
                next: Next::End,
            }),
        },
        Job::Notifications { max_id } => Event::Notifications {
            max_id,
            result: Ok(Page {
                items: Vec::new(),
                next: Next::End,
            }),
        },
        Job::NotificationState => Event::NotificationState(Ok((None, None))),
        Job::Limits => Event::Limits(Limits::default()),
        Job::Thread { id } => Event::Thread {
            id,
            result: Ok(Box::default()),
        },
        Job::Favourite { id, on } => Event::Favourited {
            id,
            on,
            result: Ok(()),
        },
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it.
struct Replay(App);

impl ledger::Client for Replay {
    type Sent = (u64, Job);

    fn select(&mut self, target: &str) {
        let list = &mut self.0.timelines[0];
        list.selected = list
            .items
            .iter()
            .position(|s| s.id == target)
            .expect("the target is on home");
    }

    fn press(&mut self, key: Key) -> Jobs {
        self.0.handle_key(key.event())
    }

    fn poll(&mut self, now: Instant) -> Jobs {
        self.0.poll_read_ahead(now)
    }

    fn switch(&mut self, first: bool) -> Jobs {
        self.0.switched(account(if first { "me" } else { "you" }))
    }

    fn answer(&mut self, (seq, job): Self::Sent) -> Jobs {
        self.0.handle_answer(seq, answer(job))
    }

    fn kind((_, job): &Self::Sent) -> Option<Kind> {
        match job {
            Job::Timeline {
                kind: TimelineKind::Home,
                max_id: None,
            } => Some(Kind::Read),
            Job::Favourite { id, .. } => Some(Kind::Write(id.clone())),
            Job::Thread { id } => Some(Kind::Ahead(id.clone())),
            _ => None,
        }
    }

    fn pending(&self) -> usize {
        self.0.pending()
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
