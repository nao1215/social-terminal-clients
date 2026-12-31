//! The traces of `models/ledger.qnt` replayed into the App. After every
//! step the spinner counts what the model says the user waits for, a
//! like is sent or refused as the model's write is and the posts show the
//! likes the model says.

use std::collections::HashSet;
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

/// The like record `who` makes on post `target`.
fn like(who: &str, target: &str) -> String {
    format!("at://did:plc:{who}/app.bsky.feed.like/{target}")
}

/// The model's targets, a and b, as posts on the timeline, liked by the
/// account reading them where `server` has it.
fn targets(server: &HashSet<(String, String)>, who: &str) -> Vec<Post> {
    ["a", "b"]
        .iter()
        .map(|id| {
            let liked = server
                .contains(&(who.to_string(), (*id).to_string()))
                .then(|| like(who, id));
            serde_json::from_value(json!({
                "uri": format!("at://did:plc:alice/app.bsky.feed.post/{id}"), "cid": format!("cid-{id}"),
                "author": {"did": "did:plc:alice", "handle": "alice.test"},
                "record": {"text": id},
                "viewer": {"like": liked},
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

/// The answer the server gives to `job`, sent as `who`, taken. A like
/// stays in `server`.
fn answer(server: &mut HashSet<(String, String)>, who: &str, job: Job) -> Event {
    match job {
        Job::Timeline => Event::Timeline(Ok(targets(server, who).into())),
        Job::Notifications => Event::Notifications {
            seen_at: crate::api::now(),
            result: Ok(Page::from(Vec::new())),
        },
        Job::Like { subject } => {
            let target = target_of(&subject.uri);
            server.insert((who.to_string(), target.clone()));
            Event::Liked {
                post_uri: subject.uri,
                result: Ok(like(who, &target)),
            }
        }
        Job::Unlike { post_uri, .. } => {
            server.remove(&(who.to_string(), target_of(&post_uri)));
            Event::Unliked {
                post_uri,
                result: Ok(()),
            }
        }
        Job::ReadAhead(uri) => Event::ReadAhead {
            uri,
            result: Err(Error::api("not found")),
        },
        _ => panic!("a job the replay does not answer"),
    }
}

/// The App as [`ledger::replay`] drives it, numbering the jobs it sends as
/// the event loop does, with the account in use and the likes the server
/// took, by account and post.
struct Replay {
    app: App,
    who: String,
    server: HashSet<(String, String)>,
}

impl Replay {
    /// `jobs`, numbered, each with the account it is sent as.
    fn stamp(&mut self, jobs: Vec<Job>) -> Vec<(u64, Job, String)> {
        jobs.into_iter()
            .map(|j| (self.app.stamp(&j), j, self.who.clone()))
            .collect()
    }
}

impl ledger::Client for Replay {
    type Sent = (u64, Job, String);

    fn select(&mut self, target: &str) {
        let list = &mut self.app.timeline;
        list.selected = list
            .items
            .iter()
            .position(|p| p.uri == uri(target))
            .expect("the target is on the timeline");
    }

    fn press(&mut self, key: Key) -> Vec<Self::Sent> {
        let jobs = self.app.handle_key(key.event());
        self.stamp(jobs)
    }

    fn poll(&mut self, now: Instant) -> Vec<Self::Sent> {
        let jobs = self.app.poll_read_ahead(now);
        self.stamp(jobs)
    }

    fn switch(&mut self, first: bool) -> Vec<Self::Sent> {
        self.who = (if first { "me" } else { "you" }).to_string();
        let jobs = self.app.switched_to(account(&self.who));
        self.stamp(jobs)
    }

    fn answer(&mut self, (seq, job, who): Self::Sent) -> Vec<Self::Sent> {
        let event = answer(&mut self.server, &who, job);
        let jobs = self.app.handle_answer(seq, event);
        self.stamp(jobs)
    }

    fn kind((_, job, _): &Self::Sent) -> Option<Kind> {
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
        self.app.pending
    }

    fn holds_nothing(&self) -> bool {
        self.app.in_flight.is_empty()
    }

    fn shows(&self, target: &str) -> bool {
        self.app
            .timeline
            .items
            .iter()
            .any(|p| p.uri == uri(target) && p.viewer.as_ref().is_some_and(|v| v.like.is_some()))
    }
}

#[test]
fn the_ledger_model_replays() {
    ledger::replay(|| {
        let (app, jobs) = App::new(Some(account("me")), "https://bsky.social");
        let mut replay = Replay {
            app,
            who: "me".into(),
            server: HashSet::new(),
        };
        let jobs = replay.stamp(jobs);
        (replay, jobs)
    });
}
