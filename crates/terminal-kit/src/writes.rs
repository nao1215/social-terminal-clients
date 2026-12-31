//! Writes on their way to the server, by the account that sent them.
//!
//! A write is waited for until its answer comes, whichever account is in
//! use by then, because it changes the server and quitting waits for it.
//! One that names a target, such as a like on a post, holds it for the
//! account that sent it, so a second press waits instead of sending the
//! same write twice. Another account may write to the same target
//! meanwhile.
//! `models/ledger.qnt` says the same and the clients replay it.

use std::collections::HashMap;

/// The writes on their way, by the number of the job that sends each.
#[derive(Debug, Clone, Default)]
pub struct Writes {
    sent: HashMap<u64, (String, Option<String>)>,
}

impl Writes {
    /// Whether `account` has a write to `target` on its way. `target`
    /// names the write and what it is on, such as `like:<post>`.
    #[must_use]
    pub fn holds(&self, account: &str, target: &str) -> bool {
        self.sent
            .values()
            .any(|(a, t)| a == account && t.as_deref() == Some(target))
    }

    /// Job `seq` writes as `account`, holding `target` if it names one.
    pub fn sent(&mut self, seq: u64, account: &str, target: Option<String>) {
        self.sent.insert(seq, (account.to_string(), target));
    }

    /// The account job `seq` writes as, while it is on its way.
    #[must_use]
    pub fn account(&self, seq: u64) -> Option<&str> {
        self.sent.get(&seq).map(|(a, _)| a.as_str())
    }

    /// Whether job `seq` writes to a target as `account`. Its answer then
    /// belongs on `account`'s screen whenever that account is shown, even
    /// after switching away and back, so the target shows as written and
    /// is not written twice.
    #[must_use]
    pub fn targets_as(&self, seq: u64, account: &str) -> bool {
        self.sent
            .get(&seq)
            .is_some_and(|(a, t)| a == account && t.is_some())
    }

    /// Job `seq` was answered, taken or not, so its target is free again.
    /// Returns the account it wrote as, or `None` when it was no write.
    pub fn answered(&mut self, seq: u64) -> Option<String> {
        self.sent.remove(&seq).map(|(a, _)| a)
    }

    /// The account `from` turned out to be `to`, as a login from a token
    /// learns its name after it starts. Its writes are `to`'s.
    pub fn renamed(&mut self, from: &str, to: &str) {
        for (account, _) in self.sent.values_mut() {
            if account == from {
                *account = to.to_string();
            }
        }
    }

    /// How many writes are on their way.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sent.len()
    }

    /// Whether no write is on its way.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sent.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Writes;

    #[test]
    fn a_write_holds_its_target_for_its_account_until_answered() {
        let mut writes = Writes::default();
        writes.sent(1, "me", Some("like:a".into()));
        writes.sent(2, "you", Some("like:a".into()));
        writes.sent(3, "me", None);
        assert!(writes.holds("me", "like:a"));
        assert!(!writes.holds("me", "like:b"));
        assert_eq!((writes.len(), writes.account(3)), (3, Some("me")));
        assert!(writes.targets_as(1, "me") && !writes.targets_as(1, "you"));
        assert!(!writes.targets_as(3, "me"));
        assert_eq!(writes.answered(1).as_deref(), Some("me"));
        assert!(!writes.holds("me", "like:a"));
        assert!(writes.holds("you", "like:a"));
        assert_eq!(writes.answered(4), None);
        writes.renamed("you", "them");
        assert!(writes.holds("them", "like:a"));
        writes.answered(2);
        writes.answered(3);
        assert!(writes.is_empty());
    }
}
