//! Reading a search that pages by offset (Mastodon's v2/search, Misskey's
//! users/search): how far to skip next, and gathering pages up to a limit.

use std::collections::HashSet;

/// The offset to go on from after a page of `got` results asked for
/// `asked` from `offset`: none when the page came back short, which is how
/// these servers mark the last one.
#[must_use]
pub fn next_offset(offset: usize, asked: usize, got: usize) -> Option<usize> {
    (got > 0 && got >= asked).then_some(offset + got)
}

/// Up to `limit` results from pages that `fetch(n, offset)` reads, at most
/// `max_page` a time, from `start` on: each result once (by `id`), those
/// `keep` accepts. With the offset to go on from when `limit` came and the
/// last page was full. A short page, or one with nothing new, is the end.
///
/// # Errors
///
/// The first error `fetch` returns.
pub fn by_offset<T, E>(
    limit: usize,
    start: usize,
    max_page: usize,
    id: impl Fn(&T) -> &str,
    keep: impl Fn(&T) -> bool,
    mut fetch: impl FnMut(usize, usize) -> Result<Vec<T>, E>,
) -> Result<(Vec<T>, Option<usize>), E> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    let mut offset = start;
    while items.len() < limit {
        let want = (limit - items.len()).min(max_page);
        let mut page = fetch(want, offset)?;
        // More than asked for would move the offset past what is printed.
        page.truncate(want);
        let next = next_offset(offset, want, page.len());
        offset += page.len();
        let mut new = false;
        for item in page {
            if seen.insert(id(&item).to_string()) {
                new = true;
                if keep(&item) {
                    items.push(item);
                }
            }
        }
        if next.is_none() || !new {
            break;
        }
        if items.len() >= limit {
            return Ok((items, next));
        }
    }
    Ok((items, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::cell::RefCell;

    #[rstest]
    #[case::a_full_first_page_goes_on_after_it(0, 20, 20, Some(20))]
    #[case::a_full_later_page_counts_from_its_offset(40, 10, 10, Some(50))]
    #[case::a_short_page_is_the_last(20, 20, 7, None)]
    #[case::an_empty_page_is_the_last(60, 20, 0, None)]
    fn a_search_goes_on_only_after_a_full_page(
        #[case] offset: usize,
        #[case] asked: usize,
        #[case] got: usize,
        #[case] want: Option<usize>,
    ) {
        assert_eq!(next_offset(offset, asked, got), want);
    }

    fn ids(r: std::ops::Range<usize>) -> Vec<String> {
        r.map(|i| i.to_string()).collect()
    }

    fn read(
        limit: usize,
        start: usize,
        keep: impl Fn(&String) -> bool,
        fetch: impl FnMut(usize, usize) -> Vec<String>,
    ) -> (Vec<String>, Option<usize>) {
        let mut fetch = fetch;
        let got: Result<_, ()> = by_offset(limit, start, 100, String::as_str, keep, |n, o| {
            Ok(fetch(n, o))
        });
        got.unwrap()
    }

    // Each page starts where the last ended, at most max_page at a time,
    // and a full limit offers the offset to go on from.
    #[test]
    fn pages_go_on_by_offset_and_offer_the_next_one() {
        let asked = RefCell::new(Vec::new());
        let (got, next) = read(
            150,
            7,
            |_| true,
            |n, o| {
                asked.borrow_mut().push((n, o));
                ids(o..o + n)
            },
        );
        assert_eq!(*asked.borrow(), [(100, 7), (50, 107)]);
        assert_eq!(got.len(), 150);
        assert_eq!(got[0], "7");
        assert_eq!(next, Some(157));
    }

    #[test]
    fn a_short_page_is_the_last() {
        let (got, next) = read(5, 0, |_| true, |_, o| ids(o..o + 2));
        assert_eq!(got.len(), 2);
        assert_eq!(next, None);
    }

    #[test]
    fn a_page_longer_than_asked_does_not_skip_results() {
        let (got, next) = read(1, 2, |_| true, |_, o| ids(o..o + 5));
        assert_eq!(got, ["2"]);
        assert_eq!(next, Some(3));
    }

    #[test]
    fn a_filtered_search_reads_on_from_what_the_server_gave() {
        let asked = RefCell::new(Vec::new());
        let (got, next) = read(
            2,
            0,
            |s| s != "1",
            |n, o| {
                asked.borrow_mut().push((n, o));
                ids(o..o + n)
            },
        );
        assert_eq!(got, ["0", "2"]);
        assert_eq!(*asked.borrow(), [(2, 0), (1, 2)]);
        assert_eq!(next, Some(3));
    }

    #[test]
    fn a_page_of_seen_results_ends_the_search() {
        let calls = RefCell::new(0);
        let (got, next) = read(
            150,
            0,
            |_| true,
            |n, _| {
                *calls.borrow_mut() += 1;
                ids(0..n)
            },
        );
        assert_eq!(got.len(), 100);
        assert_eq!(next, None);
        assert_eq!(*calls.borrow(), 2);
    }

    #[test]
    fn an_error_is_returned_as_it_came() {
        let got: Result<(Vec<String>, _), &str> =
            by_offset(3, 0, 100, String::as_str, |_| true, |_, _| Err("down"));
        assert_eq!(got.unwrap_err(), "down");
    }
}
