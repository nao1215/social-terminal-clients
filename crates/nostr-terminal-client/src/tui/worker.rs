//! Blocking relay and signer sessions live outside the drawing thread.
use super::app::Tab;
use crate::{
    api::{
        Client,
        event::{Event, Unsigned},
        relay::{Filter, Outcome},
    },
    config::Config,
    error::{Error, Result},
};
use std::sync::{Arc, mpsc};
use terminal_kit::inflight::InFlight;

#[derive(Clone, Debug)]
pub(super) enum Target {
    Tab(Tab),
    Thread(Event),
    Author(String),
    Search(String),
}

#[derive(Clone)]
pub(super) enum Job {
    Task {
        seq: u64,
        operation: super::extras::Operation,
    },
    Prefetch {
        seq: u64,
        note: Event,
    },
    Load {
        seq: u64,
        target: Target,
        count: usize,
        until: Option<u64>,
    },
    Write {
        seq: u64,
        event: Unsigned,
    },
}

pub(super) struct Page {
    pub notes: Vec<Event>,
    pub profile: Option<String>,
    pub more: bool,
    pub append: bool,
    pub until: Option<u64>,
    pub boundary: usize,
}

pub(super) enum Answer {
    Task(u64, Result<serde_json::Value>),
    Prefetched(u64, Result<Outcome<Vec<Event>>>),
    Metadata(std::collections::HashMap<String, String>),
    Referenced(Vec<Event>),
    Relationship(u64, String, bool, bool),
    Marks(u64, Vec<String>, Vec<Event>),
    Loaded(u64, Result<Outcome<Page>>),
    Written(u64, Result<Outcome<usize>>),
    Authorize(String),
}

pub(super) struct Worker {
    config: Arc<Config>,
    tx: mpsc::Sender<Answer>,
    pub rx: mpsc::Receiver<Answer>,
    writes: InFlight,
}

// Created before spawning so dropping an unstarted closure also releases the write.
struct WriteGuard(InFlight);

impl WriteGuard {
    fn new(writes: InFlight) -> Self {
        writes.start();
        Self(writes)
    }
}

impl Drop for WriteGuard {
    fn drop(&mut self) {
        self.0.done();
    }
}

fn guarded(job: Job, run: impl FnOnce(Job) -> Answer) -> Answer {
    let kept = job.clone();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(job))).unwrap_or_else(|panic| {
        let why = panic
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let error = Error::network(format!("internal error: {why}"));
        match kept {
            Job::Task { seq, .. } => Answer::Task(seq, Err(error)),
            Job::Prefetch { seq, .. } => Answer::Prefetched(seq, Err(error)),
            Job::Load { seq, .. } => Answer::Loaded(seq, Err(error)),
            Job::Write { seq, .. } => Answer::Written(seq, Err(error)),
        }
    })
}

impl Worker {
    pub(super) fn config(&self) -> Arc<Config> {
        Arc::clone(&self.config)
    }
    pub(super) fn new(config: Config, writes: InFlight) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            config: Arc::new(config),
            tx,
            rx,
            writes,
        }
    }
    pub(super) fn send(&self, job: Job) -> Result<()> {
        self.send_with(job, |job, config, send| match job {
            Job::Task { seq, operation } => {
                let auth = |url: &str| {
                    if send.send(Answer::Authorize(url.into())).is_err() { /* UI closed. */ }
                };
                let mut client = Client::new(config);
                client.authorize = Some(&auth);
                Answer::Task(seq, operation.execute(&client))
            }
            Job::Prefetch { seq, note } => {
                Answer::Prefetched(seq, Client::new(config).thread(&note.id, 20))
            }
            Job::Load {
                seq,
                target,
                count,
                until,
            } => Answer::Loaded(seq, load(config, target, count, until)),
            Job::Write { seq, event } => Answer::Written(seq, publish(config, event, send)),
        })
    }

    fn send_with(
        &self,
        job: Job,
        run: impl FnOnce(Job, &Config, &mpsc::Sender<Answer>) -> Answer + Send + 'static,
    ) -> Result<()> {
        let config = Arc::clone(&self.config);
        let send = self.tx.clone();
        let write = matches!(job, Job::Write { .. } | Job::Task { .. })
            .then(|| WriteGuard::new(self.writes.clone()));
        let spawned = std::thread::Builder::new()
            .name("nstr-relay".into())
            .spawn(move || {
                let profile_author = match &job {
                    Job::Load {
                        target: Target::Author(p),
                        ..
                    } => Some(p.clone()),
                    _ => None,
                };
                let answer = guarded(job, |job| run(job, &config, &send));
                let loaded_seq = match &answer {
                    Answer::Loaded(seq, _) => *seq,
                    _ => 0,
                };
                let note_ids = match &answer {
                    Answer::Loaded(_, Ok(out)) => {
                        out.value.notes.iter().map(|e| e.id.clone()).collect()
                    }
                    _ => Vec::new(),
                };
                let authors = match &answer {
                    Answer::Loaded(_, Ok(out)) => out
                        .value
                        .notes
                        .iter()
                        .map(|e| e.pubkey.clone())
                        .collect::<std::collections::BTreeSet<_>>(),
                    _ => Default::default(),
                };
                let quotes: Vec<_> = match &answer {
                    Answer::Loaded(_, Ok(out)) => out
                        .value
                        .notes
                        .iter()
                        .flat_map(|e| e.tag_values("q"))
                        .filter(|id| crate::api::event::bytes::<32>(id).is_ok())
                        .map(str::to_owned)
                        .collect(),
                    _ => vec![],
                };
                if send.send(answer).is_err() { /* The client has already closed. */ }
                drop(write);
                if !quotes.is_empty()
                    && let Ok(out) = Client::new(&config).relays().query(
                        Filter {
                            kinds: vec![1],
                            ids: quotes,
                            ..Filter::default()
                        },
                        1000,
                    )
                    && send.send(Answer::Referenced(out.value)).is_err()
                { /* UI closed. */
                }
                if !config.public.is_empty()
                    && !note_ids.is_empty()
                    && let Ok(out) = (Client::new(&config)).active_actions(note_ids.clone())
                    && send
                        .send(Answer::Marks(loaded_seq, note_ids, out.value))
                        .is_err()
                { /* UI closed. */ }
                if !config.public.is_empty()
                    && let Some(author) = profile_author
                {
                    let client = Client::new(&config);
                    if let (Ok(follow), Ok(mute)) = (client.latest(3), client.latest(10000)) {
                        let follows = follow
                            .value
                            .is_some_and(|e| e.tag_values("p").any(|p| p == author));
                        let muted = mute
                            .value
                            .is_some_and(|e| e.tag_values("p").any(|p| p == author));
                        if send
                            .send(Answer::Relationship(loaded_seq, author, follows, muted))
                            .is_err()
                        { /* UI closed. */ }
                    }
                }
                if !authors.is_empty()
                    && let Ok(out) = (Client::new(&config)).metadata(authors)
                    && send.send(Answer::Metadata(out.value)).is_err()
                { /* UI closed. */
                }
            });
        if let Err(e) = spawned {
            return Err(Error::file(e));
        }
        Ok(())
    }
}

fn publish(
    config: &Config,
    mut unsigned: Unsigned,
    send: &mpsc::Sender<Answer>,
) -> Result<Outcome<usize>> {
    unsigned.created_at =
        u64::try_from(jiff::Timestamp::now().as_second()).map_err(Error::usage)?;
    if unsigned.kind == 6 {
        for t in &mut unsigned.tags {
            if t.first().is_some_and(|s| s == "e") {
                if t.len() == 2 {
                    t.push(config.relays[0].clone());
                } else if t[2].is_empty() {
                    t[2] = config.relays[0].clone();
                }
            }
        }
    }
    let auth = |url: &str| {
        if send.send(Answer::Authorize(url.into())).is_err() { /* UI closed. */ }
    };
    let mut client = Client::new(config);
    client.authorize = Some(&auth);
    let signed = client.sign(unsigned)?;
    client.relays().publish(&signed, Some(&client))
}

fn load(
    config: &Config,
    target: Target,
    count: usize,
    until: Option<u64>,
) -> Result<Outcome<Page>> {
    std::thread::scope(|scope| {
        // Fetch mutes alongside contacts/posts, but filter before the first draw.
        // This avoids an extra relay round trip without briefly exposing muted notes.
        let muted = matches!(target, Target::Tab(Tab::Home | Tab::Notifications))
            .then(|| scope.spawn(|| Client::new(config).latest(10000)));
        load_page(config, target, count, until, muted)
    })
}

fn load_page(
    config: &Config,
    target: Target,
    count: usize,
    until: Option<u64>,
    muted: Option<std::thread::ScopedJoinHandle<'_, Result<Outcome<Option<Event>>>>>,
) -> Result<Outcome<Page>> {
    let client = Client::new(config);
    let mut warnings = Vec::new();
    let mut prefix = Vec::new();
    let mut profile = None;
    let mut filter = Filter {
        kinds: vec![1],
        ..Filter::default()
    };
    match &target {
        Target::Search(text) => {
            let out = client.search_page(text, count, until)?;
            let more = out.value.len() >= count;
            let next_until = out.value.iter().map(|e| e.created_at).min();
            let boundary = out
                .value
                .iter()
                .filter(|e| Some(e.created_at) == next_until)
                .count();
            return Ok(Outcome {
                answered: out.answered,
                warnings: out.warnings,
                value: Page {
                    notes: out.value,
                    profile: None,
                    more,
                    append: until.is_some(),
                    until: next_until,
                    boundary,
                },
            });
        }
        Target::Author(author) => {
            let metadata = client.profile(author)?;
            profile = metadata.value.map(|e| e.content);
            warnings.extend(metadata.warnings);
            filter.authors = vec![author.clone()];
        }
        Target::Tab(Tab::Chat) => {
            return Err(Error::usage("select a chat first"));
        }
        Target::Tab(Tab::Home) => {
            let home = client.home_filter()?;
            warnings.extend(home.warnings);
            filter = home.value;
        }
        Target::Tab(Tab::Notifications) => {
            filter.kinds = vec![1, 3, 6, 7, 16];
            filter.mentions = vec![config.public.clone()];
        }
        Target::Tab(Tab::Profile) => {
            let metadata = client.latest(0)?;
            warnings.extend(metadata.warnings);
            profile = Some(
                metadata
                    .value
                    .map(|event| event.content)
                    .unwrap_or_default(),
            );
            filter.authors = vec![config.public.clone()];
        }
        Target::Thread(note) => {
            if until.is_none() {
                let out = client.thread(&note.id, count)?;
                let replies: Vec<_> = out
                    .value
                    .iter()
                    .filter(|e| e.reply_id() == Some(note.id.as_str()))
                    .collect();
                let more = replies.len() >= count;
                let until = replies.iter().map(|e| e.created_at).min();
                let boundary = replies
                    .iter()
                    .filter(|e| Some(e.created_at) == until)
                    .count();
                return Ok(Outcome {
                    answered: out.answered,
                    warnings: out.warnings,
                    value: Page {
                        notes: out.value,
                        profile: None,
                        more,
                        append: false,
                        until,
                        boundary,
                    },
                });
            }
            filter.references = vec![note.id.clone()];
        }
    }
    // The next page starts at the previous oldest timestamp. Its limit
    // includes that boundary's events, so ties cannot crowd out older notes.
    filter.until = until;
    let mut found = client.relays().query(filter, count)?;
    let more = found.value.len() >= count;
    let next_until = found.value.iter().map(|e| e.created_at).min();
    let boundary = found
        .value
        .iter()
        .filter(|e| Some(e.created_at) == next_until)
        .count();
    if let Some(muted) = muted {
        let muted = muted
            .join()
            .unwrap_or_else(|_| Err(Error::network("mute list worker failed")));
        found = crate::api::actions::filter_muted(found, muted);
    }
    if let Target::Thread(note) = target {
        found
            .value
            .retain(|e| e.reply_id() == Some(note.id.as_str()));
    }
    prefix.extend(found.value);
    let mut seen = std::collections::HashSet::new();
    prefix.retain(|e| seen.insert(e.id.clone()));
    warnings.extend(found.warnings);
    Ok(Outcome {
        answered: found.answered,
        warnings,
        value: Page {
            notes: prefix,
            profile,
            more,
            append: until.is_some(),
            until: next_until,
            boundary,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn config() -> Config {
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        Config::test_key(&key, dir.path())
    }

    fn write() -> Job {
        Job::Write {
            seq: 7,
            event: Unsigned {
                created_at: 0,
                kind: 1,
                tags: vec![],
                content: String::new(),
            },
        }
    }

    fn task() -> Job {
        Job::Task {
            seq: 8,
            operation: super::super::extras::Operation::RemoveColumn(0),
        }
    }

    fn assert_released(writes: &InFlight) {
        let start = Instant::now();
        writes.wait(Duration::from_secs(1));
        assert!(start.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn quit_waits_for_a_write_started_before_an_account_switch() {
        let writes = InFlight::default();
        let mut worker = Worker::new(config(), writes.clone());
        let (started, running) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        worker
            .send_with(write(), move |_, _, _| {
                started.send(()).unwrap();
                blocked.recv().unwrap();
                Answer::Written(7, Err(Error::network("finished")))
            })
            .unwrap();
        running.recv_timeout(Duration::from_secs(2)).unwrap();
        worker = Worker::new(config(), writes.clone());
        let waiting = writes;
        let (quit, exited) = mpsc::channel();
        let waiter = std::thread::spawn(move || {
            waiting.wait(Duration::from_secs(2));
            quit.send(()).unwrap();
        });
        let early = exited.recv_timeout(Duration::from_millis(100));
        release.send(()).unwrap();
        waiter.join().unwrap();
        assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
        exited.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_released(&worker.writes);
    }

    #[test]
    fn panicking_jobs_answer_with_their_original_kind_and_sequence() {
        let note = Event {
            id: String::new(),
            pubkey: String::new(),
            created_at: 0,
            kind: 1,
            tags: vec![],
            content: String::new(),
            sig: String::new(),
        };
        for job in [
            write(),
            task(),
            Job::Prefetch { seq: 9, note },
            Job::Load {
                seq: 10,
                target: Target::Tab(Tab::Home),
                count: 20,
                until: None,
            },
        ] {
            let worker = Worker::new(config(), InFlight::default());
            worker.send_with(job, |_, _, _| panic!("boom")).unwrap();
            let answer = worker.rx.recv_timeout(Duration::from_secs(1)).unwrap();
            let error = match answer {
                Answer::Written(7, Err(e))
                | Answer::Task(8, Err(e))
                | Answer::Prefetched(9, Err(e))
                | Answer::Loaded(10, Err(e)) => e,
                _ => panic!("wrong answer to a panicking job"),
            };
            assert!(error.error.contains("internal error: boom"));
            assert_released(&worker.writes);
        }
    }

    #[test]
    fn panicking_writes_release_the_counter_even_without_a_receiver() {
        for job in [write(), task()] {
            let worker = Worker::new(config(), InFlight::default());
            let writes = worker.writes.clone();
            worker.send_with(job, |_, _, _| panic!("boom")).unwrap();
            drop(worker);
            assert_released(&writes);
        }
    }

    #[test]
    fn successful_and_failed_jobs_release_the_counter() {
        for disconnected in [false, true] {
            for success in [false, true] {
                for job in [write(), task()] {
                    let worker = Worker::new(config(), InFlight::default());
                    let writes = worker.writes.clone();
                    worker
                        .send_with(job, move |job, _, _| match job {
                            Job::Write { seq, .. } => Answer::Written(
                                seq,
                                if success {
                                    Ok(Outcome {
                                        value: 1,
                                        answered: 1,
                                        warnings: vec![],
                                    })
                                } else {
                                    Err(Error::network("rejected"))
                                },
                            ),
                            Job::Task { seq, .. } => Answer::Task(
                                seq,
                                if success {
                                    Ok(serde_json::Value::Null)
                                } else {
                                    Err(Error::network("rejected"))
                                },
                            ),
                            _ => unreachable!(),
                        })
                        .unwrap();
                    if disconnected {
                        drop(worker);
                    } else {
                        assert!(worker.rx.recv_timeout(Duration::from_secs(1)).is_ok());
                    }
                    assert_released(&writes);
                }
            }
        }
    }

    #[test]
    fn dropping_an_unstarted_job_releases_its_write() {
        let writes = InFlight::default();
        let write = WriteGuard::new(writes.clone());
        // A failed thread spawn drops the closure without running it.
        let pending = move || drop(write);
        drop(pending);
        assert_released(&writes);
    }

    #[test]
    fn unwinding_releases_the_write_guard() {
        let writes = InFlight::default();
        let failed = std::panic::catch_unwind(|| {
            let _write = WriteGuard::new(writes.clone());
            panic!("boom");
        });
        assert!(failed.is_err());
        assert_released(&writes);
    }
}
