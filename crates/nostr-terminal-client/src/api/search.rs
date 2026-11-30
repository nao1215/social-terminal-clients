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
        let text = text.trim();
        if text.is_empty() || text == "#" {
            return Err(Error::usage("search query must not be empty"));
        }
        let mut filter = Filter {
            kinds: vec![1],
            until,
            ..Filter::default()
        };
        let urls = if let Some(tag) = text.strip_prefix('#') {
            filter.hashtags.push(tag.into());
            &self.config.relays
        } else {
            if self.config.search_relays.is_empty() {
                return Err(self.with_search_hint(Error::unavailable(
                    crate::login::localized(terminal_kit::n!("unsupported: NIP-50 search requires searchRelays in config.json; set searchRelays to NIP-50 relay URLs or run nstr search TEXT --relay URL")),
                )));
            }
            filter.search = Some(text.into());
            &self.config.search_relays
        };
        let text_search = filter.search.is_some();
        Relays {
            urls,
            timeout: self.config.timeout,
        }
        .query(filter, count)
        .map_err(|e| {
            // A transport failure on another relay does not make a missing
            // search capability actionable by retrying the same relays.
            if text_search && e.hint.as_deref() == Some(SEARCH_HINT) {
                self.with_search_hint(e)
            } else {
                e
            }
        })
    }

    /// Readers without an account have no config.json to edit.
    fn with_search_hint(&self, mut error: Error) -> Error {
        error.hint = Some(
            if self.config.public.is_empty() {
                "text search needs a relay that supports NIP-50, such as wss://search.nos.today; pass one with --relay URL, or search a #hashtag"
            } else {
                "text search needs a relay that supports NIP-50, such as wss://search.nos.today; set searchRelays in config.json or pass one with --relay URL"
            }
            .into(),
        );
        error
    }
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
