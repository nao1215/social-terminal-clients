//! Search uses the shared relay capability checks, limits and pagination.
use super::{
    Client,
    event::Event,
    relay::{Filter, Outcome, Relays, SEARCH_HINT},
};
use crate::error::{Error, Result};
impl Client<'_> {
    pub(crate) fn search_page(
        &self,
        text: &str,
        count: usize,
        until: Option<u64>,
    ) -> Result<Outcome<Vec<Event>>> {
        let text = query(text)?;
        let filter = Filter {
            kinds: vec![1],
            until,
            ..Filter::default()
        };
        if let Some(tag) = text.strip_prefix('#') {
            let mut filter = filter;
            filter.hashtags.push(tag.into());
            return Relays {
                urls: &self.config.relays,
                timeout: self.config.timeout,
            }
            .query(filter, count);
        }
        self.nip50(filter, text, count)
    }

    /// Profiles (kind 0) whose metadata matches the text on the search relays.
    pub(crate) fn search_accounts(&self, text: &str, count: usize) -> Result<Outcome<Vec<Event>>> {
        let text = query(text)?;
        if text.starts_with('#') {
            return Err(Error::usage(crate::login::localized(terminal_kit::n!(
                "--accounts searches profile text, not #hashtags; drop the # or the --accounts"
            ))));
        }
        let filter = Filter {
            kinds: vec![0],
            ..Filter::default()
        };
        let mut out = self.nip50(filter, text, count)?;
        out.value = newest_per_author(out.value);
        Ok(out)
    }

    /// A NIP-50 query on the search relays, explaining a missing capability.
    fn nip50(&self, mut filter: Filter, text: &str, count: usize) -> Result<Outcome<Vec<Event>>> {
        if self.config.search_relays.is_empty() {
            return Err(self.with_search_hint(Error::unavailable(
                crate::login::localized(terminal_kit::n!("unsupported: NIP-50 search requires searchRelays in config.json; set searchRelays to NIP-50 relay URLs or run nstr search TEXT --relay URL")),
            )));
        }
        filter.search = Some(text.into());
        Relays {
            urls: &self.config.search_relays,
            timeout: self.config.timeout,
        }
        .query(filter, count)
        .map_err(|e| {
            // A transport failure on another relay does not make a missing
            // search capability actionable by retrying the same relays.
            if e.hint.as_deref() == Some(SEARCH_HINT) {
                self.with_search_hint(e)
            } else {
                e
            }
        })
    }

    /// Readers without an account have no config.json to edit.
    fn with_search_hint(&self, mut error: Error) -> Error {
        error.hint = Some(
            crate::login::localized(if self.config.public.is_empty() {
                terminal_kit::n!("text search needs a relay that supports NIP-50, such as wss://search.nos.today; pass one with --relay URL, or search a #hashtag")
            } else {
                terminal_kit::n!("text search needs a relay that supports NIP-50, such as wss://search.nos.today; set searchRelays in config.json or pass one with --relay URL")
            })
            .into(),
        );
        error
    }
}

fn query(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.is_empty() || text == "#" {
        return Err(Error::usage(crate::login::localized(terminal_kit::n!(
            "search query must not be empty"
        ))));
    }
    Ok(text)
}

/// Profiles are replaceable: only the newest event of each author counts.
/// The events arrive newest first, as `Relays::query` sorts them.
fn newest_per_author(events: Vec<Event>) -> Vec<Event> {
    let mut seen = std::collections::HashSet::new();
    events
        .into_iter()
        .filter(|e| seen.insert(e.pubkey.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
        time::Duration,
    };

    fn profile(key: u8, time: u64, name: &str) -> Event {
        let key = k256::schnorr::SigningKey::from_slice(&[key; 32]).unwrap();
        Event::sign(&key, time, 0, vec![], format!(r#"{{"name":"{name}"}}"#)).unwrap()
    }

    #[test]
    fn only_the_newest_profile_of_each_author_is_kept() {
        // Relays::query hands events over newest first.
        let events = vec![
            profile(1, 30, "new one"),
            profile(2, 20, "two"),
            profile(1, 10, "old one"),
        ];
        let kept = newest_per_author(events);
        let contents: Vec<_> = kept.iter().map(|e| e.content.as_str()).collect();
        assert_eq!(contents, [r#"{"name":"new one"}"#, r#"{"name":"two"}"#]);
    }

    #[test]
    fn account_search_refuses_hashtags_and_empty_text_before_any_relay() {
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        let mut config = crate::config::Config::test_key(&key, dir.path());
        config.search_relays = vec!["ws://127.0.0.1:1/".into()];
        for text in ["#rust", " #rust", "", "  "] {
            let error = Client::new(&config).search_accounts(text, 5).err().unwrap();
            assert_eq!(error.status, 1, "{text:?}: {}", error.error);
        }
    }

    #[test]
    fn account_search_without_search_relays_is_unsupported_with_a_hint() {
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        let config = crate::config::Config::test_key(&key, dir.path());
        let error = Client::new(&config)
            .search_accounts("alice", 5)
            .err()
            .unwrap();
        assert_eq!(error.status, 5);
        assert!(error.hint.as_deref().is_some_and(|h| h.contains("NIP-50")));
    }

    #[test]
    fn mixed_transport_and_nip50_failures_keep_network_status_and_hint() {
        let relay = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", relay.local_addr().unwrap());
        let broken = TcpListener::bind("127.0.0.1:0").unwrap();
        let broken_url = format!("ws://{}", broken.local_addr().unwrap());
        let serve = |listener: TcpListener, unavailable: bool| {
            thread::spawn(move || {
                for i in 0..2 {
                    let (mut stream, _) = listener.accept().unwrap();
                    stream
                        .set_read_timeout(Some(Duration::from_secs(3)))
                        .unwrap();
                    if i == 1 && !unavailable {
                        let mut ws = tungstenite::accept(stream).unwrap();
                        // A missing capability must be refused before sending REQ.
                        assert!(matches!(
                            ws.read(),
                            Err(_) | Ok(tungstenite::Message::Close(_))
                        ));
                    } else {
                        let mut request = Vec::new();
                        while !request.ends_with(b"\r\n\r\n") {
                            let mut byte = [0];
                            stream.read_exact(&mut byte).unwrap();
                            request.push(byte[0]);
                        }
                        let status = if unavailable {
                            "503 Service Unavailable"
                        } else {
                            "200 OK"
                        };
                        write!(stream, "HTTP/1.1 {status}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}").unwrap();
                    }
                }
            })
        };
        let a = serve(relay, false);
        let b = serve(broken, true);
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        let mut config = crate::config::Config::test_key(&key, dir.path());
        config.search_relays = vec![url, broken_url];
        let error = Client::new(&config)
            .search_page("rust", 1, None)
            .err()
            .unwrap();
        a.join().unwrap();
        b.join().unwrap();
        assert_eq!(error.status, 4);
        assert!(error.error.contains("503"));
        assert!(error.error.contains("NIP-50"));
        assert!(
            error
                .hint
                .as_deref()
                .is_some_and(|h| h.contains("searchRelays"))
        );
    }
}
