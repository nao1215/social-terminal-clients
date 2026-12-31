//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, a
//! favourite is sent or refused as the model's write is and the statuses
//! show the favourites the model says.

use std::collections::HashSet;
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

/// The model's targets, a and b, as statuses on the home timeline, marked
/// favourited by the account reading them where `server` has it.
fn targets(server: &HashSet<(String, String)>, who: &str) -> Vec<Status> {
    ["a", "b"]
        .iter()
        .map(|id| Status {
            id: (*id).into(),
            favourited: Some(server.contains(&(who.to_string(), (*id).to_string()))),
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

/// The answer the server gives to `job`, sent as `who`, taken. A
/// favourite stays in `server`.
fn answer(server: &mut HashSet<(String, String)>, who: &str, job: Job) -> Event {
    match job {
        Job::Timeline { kind, max_id } => Event::Timeline {
            kind,
            max_id,
            result: Ok(Page {
                items: if kind == TimelineKind::Home {
                    targets(server, who)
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
        Job::Favourite { id, on } => {
            let key = (who.to_string(), id.clone());
            if on {
                server.insert(key);
            } else {
                server.remove(&key);
            }
            Event::Favourited {
                id,
                on,
                result: Ok(()),
            }
        }
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it, the account in use and the
/// favourites the server took, by account and status.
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
        let list = &mut self.app.timelines[0];
        list.selected = list
            .items
            .iter()
            .position(|s| s.id == target)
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
        let jobs = self.app.switched(account(&self.who));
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
                max_id: None,
            } => Some(Kind::Read),
            Job::Favourite { id, .. } => Some(Kind::Write(id.clone())),
            Job::Thread { id } => Some(Kind::Ahead(id.clone())),
            _ => None,
        }
    }

    fn pending(&self) -> usize {
        self.app.pending()
    }

    fn holds_nothing(&self) -> bool {
        self.app.writes.is_empty()
    }

    fn shows(&self, target: &str) -> bool {
        self.app.timelines[0]
            .items
            .iter()
            .any(|s| s.id == target && s.favourited == Some(true))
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
