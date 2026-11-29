//! Search uses the shared relay capability checks, limits and pagination.
use super::{
    Client,
    event::Event,
    relay::{Filter, Outcome, Relays},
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
                    "unsupported: NIP-50 search requires searchRelays in config.json",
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
            // Status 5 means every relay refused the search itself, so the
            // reader needs a different relay rather than a retry.
            if text_search && e.status == 5 {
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
                "text search needs a relay that supports NIP-50; pass one with --relay URL, or search a #hashtag"
            } else {
                "text search needs a relay that supports NIP-50; set searchRelays in config.json or pass one with --relay URL"
            }
            .into(),
        );
        error
    }
}
