//! The traces of the Quint model `models/ledger.qnt`, for the clients'
//! tests to replay into their App.
//!
//! The model says how the requests a full-screen client sends should be
//! counted and held back. `ledger.json`, beside this file, keeps the traces
//! `scripts/quint_models.py` took from it, so `cargo test` needs no Quint.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a trace that cannot be read, or a client that parts from the model, is a test failing"
)]

use serde_json::Value;

/// A step of the ledger model, how many answers the spinner counts after
/// it and the notes the screen shows as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// What the step does.
    pub action: Action,
    /// How many answers the spinner counts after it.
    pub pending: usize,
    /// The notes the screen shows as liked or reacted to by the account
    /// shown, after it.
    pub seen: Vec<String>,
    /// The notes the account shown is writing to, after it. A client may
    /// show them as written from the press, or only once answered.
    pub held: Vec<String>,
}

/// What a step does. A request is named by the number the model gave it,
/// which an answer names too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// The list is read again.
    Reload {
        /// The model's number for the request.
        id: u64,
    },
    /// A like or reaction is sent to a note.
    Write {
        /// The note, `a` or `b`.
        target: String,
        /// The model's number for the request.
        id: u64,
    },
    /// The same write is pressed while the account's first is out, and
    /// nothing is sent.
    WriteRefused {
        /// The note, `a` or `b`.
        target: String,
    },
    /// The thread of a note is read ahead.
    ReadAhead {
        /// The note, `a` or `b`.
        target: String,
        /// The model's number for the request.
        id: u64,
    },
    /// The thread of a note is opened while it is read ahead.
    Open {
        /// The note, `a` or `b`.
        target: String,
    },
    /// The other account is used.
    Switch,
    /// A request is answered.
    Answer {
        /// The model's number for the request.
        id: u64,
    },
}

/// The ledger's traces. Each starts where the model starts, with the first
/// account in use and nothing sent.
///
/// # Panics
///
/// When `ledger.json` is not what `scripts/quint_models.py` writes.
#[must_use]
pub fn ledger() -> Vec<Vec<Step>> {
    let file: Value =
        serde_json::from_str(include_str!("ledger.json")).expect("ledger.json is JSON");
    file["traces"]
        .as_array()
        .expect("traces")
        .iter()
        .map(|trace| {
            trace
                .as_array()
                .expect("a trace")
                .iter()
                .skip(1)
                .map(step)
                .collect()
        })
        .collect()
}

fn step(value: &Value) -> Step {
    let target = || value["target"].as_str().expect("target").to_string();
    let id = || value["id"].as_u64().expect("id");
    let action = match value["name"].as_str().expect("name") {
        "reload" => Action::Reload { id: id() },
        "write" => Action::Write {
            target: target(),
            id: id(),
        },
        "writeRefused" => Action::WriteRefused { target: target() },
        "readAhead" => Action::ReadAhead {
            target: target(),
            id: id(),
        },
        "open" => Action::Open { target: target() },
        "switch" => Action::Switch,
        "answer" => Action::Answer { id: id() },
        other => panic!("a step the replay does not know: {other}"),
    };
    let pending = value["pending"].as_u64().expect("pending");
    let notes = |key: &str| -> Vec<String> {
        value[key]
            .as_array()
            .expect("a list of notes")
            .iter()
            .map(|t| t.as_str().expect("a note").to_string())
            .collect()
    };
    Step {
        action,
        pending: usize::try_from(pending).expect("a count"),
        seen: notes("seen"),
        held: notes("held"),
    }
}

/// What a key does, for [`Client::press`] to map to the client's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Read the list shown again (`R`).
    Reload,
    /// Like or react to the note selected (`l`).
    Write,
    /// Open the thread of the note selected (`v`).
    Open,
    /// Close what was opened (Esc).
    Close,
}

impl Key {
    /// The key as the terminal sends it.
    #[must_use]
    pub fn event(self) -> crossterm::event::KeyEvent {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let code = match self {
            Key::Reload => KeyCode::Char('R'),
            Key::Write => KeyCode::Char('l'),
            Key::Open => KeyCode::Char('v'),
            Key::Close => KeyCode::Esc,
        };
        KeyEvent::new(code, KeyModifiers::NONE)
    }
}

/// Which of the model's requests a job is, and the note it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A read of the list.
    Read,
    /// A write to the note named.
    Write(String),
    /// The thread of the note named, read ahead.
    Ahead(String),
}

/// A client driven by [`replay`], through its keys and the calls its event
/// loop makes. Each method returns the jobs it sent, numbered.
pub trait Client {
    /// A job sent, with its number.
    type Sent;
    /// Put the selection on the note `target` of the list shown.
    fn select(&mut self, target: &str);
    /// Press `key`, as [`Key::event`] sends it.
    fn press(&mut self, key: Key) -> Vec<Self::Sent>;
    /// What the event loop calls each frame, at `now`.
    fn poll(&mut self, now: std::time::Instant) -> Vec<Self::Sent>;
    /// Use the first account, or the second.
    fn switch(&mut self, first: bool) -> Vec<Self::Sent>;
    /// Answer `sent` as the server takes it. The server keeps the writes it
    /// takes, by account, and a read of the list shows the ones of the
    /// account it was sent for.
    fn answer(&mut self, sent: Self::Sent) -> Vec<Self::Sent>;
    /// Which of the model's requests `sent` is, if it is one.
    fn kind(sent: &Self::Sent) -> Option<Kind>;
    /// How many answers the spinner counts.
    fn pending(&self) -> usize;
    /// Whether the client holds no write on its way.
    fn holds_nothing(&self) -> bool;
    /// Whether the note `target` of the list shown shows as liked or
    /// reacted to.
    fn shows(&self, target: &str) -> bool;
}

/// The notes the model has.
const TARGETS: [&str; 2] = ["a", "b"];

/// A client being replayed, with what it sent that the model will answer
/// and the time the event loop is at.
struct Run<C: Client> {
    client: C,
    sent: std::collections::HashMap<u64, C::Sent>,
    now: std::time::Instant,
    first: bool,
}

impl<C: Client> Run<C> {
    /// Answer `jobs` and what their answers start. These are requests the
    /// model does not have, such as what a switch reads first.
    fn settle(&mut self, mut jobs: Vec<C::Sent>) {
        while let Some(job) = jobs.pop() {
            let next = self.client.answer(job);
            jobs.extend(next);
        }
    }

    /// Keep the one job of `jobs` that is a `kind` as the model's request
    /// `id`; the rest are answered.
    fn keep(&mut self, id: u64, mut jobs: Vec<C::Sent>, kind: &Kind, at: &str) {
        let mine: Vec<usize> = (0..jobs.len())
            .filter(|i| C::kind(&jobs[*i]).as_ref() == Some(kind))
            .collect();
        let [i] = mine[..] else {
            panic!("{at}: not one such job")
        };
        self.sent.insert(id, jobs.remove(i));
        assert!(
            jobs.iter().all(|j| C::kind(j).is_none()),
            "{at}: another of the model's requests sent with it"
        );
        self.settle(jobs);
    }

    fn step(&mut self, action: &Action, at: &str) {
        match action {
            Action::Reload { id } => {
                let jobs = self.client.press(Key::Reload);
                self.keep(*id, jobs, &Kind::Read, at);
            }
            Action::Write { target, id } => {
                self.client.select(target);
                let jobs = self.client.press(Key::Write);
                self.keep(*id, jobs, &Kind::Write(target.clone()), at);
            }
            Action::WriteRefused { target } => {
                self.client.select(target);
                let jobs = self.client.press(Key::Write);
                assert!(jobs.is_empty(), "{at}: sent");
            }
            Action::ReadAhead { target, id } => {
                self.client.select(target);
                let mut jobs = Vec::new();
                for _ in 0..2 {
                    self.now += std::time::Duration::from_secs(1);
                    jobs.extend(self.client.poll(self.now));
                }
                self.keep(*id, jobs, &Kind::Ahead(target.clone()), at);
            }
            Action::Open { target } => {
                self.client.select(target);
                let jobs = self.client.press(Key::Open);
                assert!(jobs.is_empty(), "{at}: asked again");
                let jobs = self.client.press(Key::Close);
                self.settle(jobs);
            }
            Action::Switch => {
                self.first = !self.first;
                let jobs = self.client.switch(self.first);
                self.settle(jobs);
            }
            Action::Answer { id } => {
                let job = self
                    .sent
                    .remove(id)
                    .expect("the model answers what it sent");
                let jobs = self.client.answer(job);
                self.settle(jobs);
            }
        }
    }
}

/// Replay every trace of the ledger into a client `new` makes, with the
/// jobs it sends at the start, checking after each step that it sends,
/// refuses and counts as the model does. At the end of a trace everything
/// still on its way is answered, and nothing may be left waited for.
///
/// # Panics
///
/// At the first step where the client and the model part.
pub fn replay<C: Client>(new: impl Fn() -> (C, Vec<C::Sent>)) {
    for (n, trace) in ledger().into_iter().enumerate() {
        let (client, jobs) = new();
        let mut run = Run {
            client,
            sent: std::collections::HashMap::new(),
            now: std::time::Instant::now(),
            first: true,
        };
        run.settle(jobs);
        for (i, step) in trace.iter().enumerate() {
            let at = format!("trace {n}, step {i}: {:?}", step.action);
            run.step(&step.action, &at);
            assert_eq!(run.client.pending(), step.pending, "{at}");
            for target in TARGETS
                .into_iter()
                .filter(|t| !step.held.iter().any(|h| h == t))
            {
                assert_eq!(
                    run.client.shows(target),
                    step.seen.iter().any(|s| s == target),
                    "{at}: note {target} shown as written"
                );
            }
        }
        let mut left: Vec<u64> = run.sent.keys().copied().collect();
        left.sort_unstable();
        for id in left {
            let job = run.sent.remove(&id).expect("kept");
            let jobs = run.client.answer(job);
            run.settle(jobs);
        }
        assert_eq!(
            run.client.pending(),
            0,
            "trace {n}: waited for after every answer"
        );
        assert!(
            run.client.holds_nothing(),
            "trace {n}: a write still held after every answer"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, ledger};

    #[test]
    fn every_trace_starts_with_a_step_and_answers_only_what_it_sent() {
        let traces = ledger();
        assert!(!traces.is_empty());
        for trace in traces {
            let mut sent = Vec::new();
            for step in trace {
                match step.action {
                    Action::Reload { id }
                    | Action::Write { id, .. }
                    | Action::ReadAhead { id, .. } => sent.push(id),
                    Action::Answer { id } => {
                        assert!(sent.contains(&id), "answer to {id}, never sent");
                    }
                    _ => {}
                }
            }
        }
    }
}
