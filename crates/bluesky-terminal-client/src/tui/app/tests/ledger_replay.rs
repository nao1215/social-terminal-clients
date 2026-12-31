//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, and a
//! like is sent or refused as the model's write is.

use std::time::Instant;

use serde_json::json;
use terminal_kit::test_support::ledger::{self, Key, Kind};

use crate::error::Error;
use crate::tui::app::{App, Event, Job, Page, Post, Session, StrongRef};

const SERVICE: &str = "https://pds.test";

/// The two accounts the model switches between, on one server.
fn account(name: &str) -> Session {
    Session {
        service: SERVICE.into(),
        did: format!("did:plc:{name}"),
        handle: format!("{name}.test"),
        access_jwt: "a".into(),
        refresh_jwt: "r".into(),
    }
}

/// The model's targets, a and b, as posts on the timeline.
fn targets() -> Vec<Post> {
    ["a", "b"]
        .iter()
        .map(|id| {
            serde_json::from_value(json!({
                "uri": format!("at://did:plc:alice/app.bsky.feed.post/{id}"), "cid": format!("cid-{id}"),
                "author": {"did": "did:plc:alice", "handle": "alice.test"},
                "record": {"text": id},
            }))
            .unwrap()
        })
        .collect()
}

fn uri(target: &str) -> String {
    format!("at://did:plc:alice/app.bsky.feed.post/{target}")
}

/// The target `uri` is the post of.
fn target_of(uri: &str) -> String {
    uri.rsplit('/').next().unwrap_or_default().to_string()
}

/// The answer the server gives to `job`, taken.
fn answer(job: Job) -> Event {
    match job {
        Job::Timeline => Event::Timeline(Ok(targets().into())),
        Job::Notifications => Event::Notifications {
            seen_at: crate::api::now(),
            result: Ok(Page::from(Vec::new())),
        },
        Job::Like { subject } => Event::Liked {
            post_uri: subject.uri,
            result: Ok("at://did:plc:me/app.bsky.feed.like/x".into()),
        },
        Job::Unlike { post_uri, .. } => Event::Unliked {
            post_uri,
            result: Ok(()),
        },
        Job::ReadAhead(uri) => Event::ReadAhead {
            uri,
            result: Err(Error::api("not found")),
        },
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it, numbering the jobs it sends as
/// the event loop does.
struct Replay(App);

impl Replay {
    fn stamp(&mut self, jobs: Vec<Job>) -> Vec<(u64, Job)> {
        jobs.into_iter().map(|j| (self.0.stamp(&j), j)).collect()
    }
}

impl ledger::Client for Replay {
    type Sent = (u64, Job);

    fn select(&mut self, target: &str) {
        let list = &mut self.0.timeline;
        list.selected = list
            .items
            .iter()
            .position(|p| p.uri == uri(target))
            .expect("the target is on the timeline");
    }

    fn press(&mut self, key: Key) -> Vec<(u64, Job)> {
        let jobs = self.0.handle_key(key.event());
        self.stamp(jobs)
    }

    fn poll(&mut self, now: Instant) -> Vec<(u64, Job)> {
        let jobs = self.0.poll_read_ahead(now);
        self.stamp(jobs)
    }

    fn switch(&mut self, first: bool) -> Vec<(u64, Job)> {
        let jobs = self
            .0
            .switched_to(account(if first { "me" } else { "you" }));
        self.stamp(jobs)
    }

    fn answer(&mut self, (seq, job): Self::Sent) -> Vec<(u64, Job)> {
        let jobs = self.0.handle_answer(seq, answer(job));
        self.stamp(jobs)
    }

    fn kind((_, job): &Self::Sent) -> Option<Kind> {
        match job {
            Job::Timeline => Some(Kind::Read),
            Job::Like {
                subject: StrongRef { uri, .. },
            }
            | Job::Unlike { post_uri: uri, .. } => Some(Kind::Write(target_of(uri))),
            Job::ReadAhead(uri) => Some(Kind::Ahead(target_of(uri))),
            _ => None,
        }
    }

    fn pending(&self) -> usize {
        self.0.pending
    }

    fn holds_nothing(&self) -> bool {
        self.0.in_flight.is_empty()
    }
}

#[test]
fn the_ledger_model_replays() {
    ledger::replay(|| {
        let (app, jobs) = App::new(Some(account("me")), "https://bsky.social");
        let mut replay = Replay(app);
        let jobs = replay.stamp(jobs);
        (replay, jobs)
    });
}
