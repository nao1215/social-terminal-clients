//! What the full screen tells the user, and what it asks them.
//!
//! A notice is a line that goes by itself after 5 seconds, or 10 for an
//! error, which may explain a failure the user did not see happen. A
//! question, such as whether to delete a post, never goes by itself. No
//! time runs it out and no notice takes its place. It stays on the screen
//! until the next key answers it, `y` for yes and any other key for no, so
//! a `y` pressed later for something else cannot answer a question the
//! user no longer sees.

use std::time::{Duration, Instant};

/// How long a notice stays on the screen.
const NOTICE_FOR: Duration = Duration::from_secs(5);
/// How long an error stays on the screen.
const ERROR_FOR: Duration = Duration::from_secs(10);

/// Whether a notice shown at `at` has been up long enough at `now`.
pub fn expired(at: Instant, error: bool, now: Instant) -> bool {
    now.saturating_duration_since(at) >= if error { ERROR_FOR } else { NOTICE_FOR }
}

/// A question waiting for its answer. It holds what the question is about
/// and the words it asks with, which the screen shows until the next key.
#[derive(Debug, Clone)]
pub struct Question<T>(Option<(T, String)>);

impl<T> Default for Question<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Question<T> {
    /// Ask about `about` with `prompt`, in place of a question asked
    /// before.
    pub fn ask(&mut self, about: T, prompt: impl Into<String>) {
        self.0 = Some((about, prompt.into()));
    }

    /// What the question on the screen is about, if one is.
    pub fn asking(&self) -> Option<&T> {
        self.0.as_ref().map(|(about, _)| about)
    }

    /// The words of the question on the screen, if one is.
    pub fn prompt(&self) -> Option<&str> {
        self.0.as_ref().map(|(_, prompt)| prompt.as_str())
    }

    /// Answer the question with the key pressed, yes when the key is `y`.
    /// Either way it is gone.
    pub fn answer(&mut self, yes: bool) -> Answer<T> {
        match self.0.take() {
            None => Answer::None,
            Some((about, _)) if yes => Answer::Yes(about),
            Some((about, _)) => Answer::No(about),
        }
    }

    /// Drop the question without an answer, such as when the account it
    /// was asked for is no longer in use.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

/// How a key answered a [`Question`].
pub enum Answer<T> {
    /// No question was on the screen: the key does what it usually does.
    None,
    /// `y`: do what the question was about.
    Yes(T),
    /// Any other key: leave it be.
    No(T),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_goes_after_five_seconds_and_an_error_after_ten() {
        let at = Instant::now();
        let almost = NOTICE_FOR.saturating_sub(Duration::from_millis(1));
        assert!(!expired(at, false, at + almost));
        assert!(expired(at, false, at + NOTICE_FOR));
        assert!(!expired(at, true, at + NOTICE_FOR));
        assert!(expired(at, true, at + ERROR_FOR));
        // A clock read before the notice was shown does not expire it.
        assert!(!expired(at + NOTICE_FOR, false, at));
    }

    #[test]
    fn the_next_key_answers_the_question_and_it_is_gone() {
        let mut q = Question::default();
        assert!(matches!(q.answer(true), Answer::None));
        q.ask("post", "delete it?");
        assert_eq!(q.asking(), Some(&"post"));
        assert_eq!(q.prompt(), Some("delete it?"));
        assert!(matches!(q.answer(true), Answer::Yes("post")));
        assert_eq!((q.asking(), q.prompt()), (None, None));
        q.ask("post", "delete it?");
        assert!(matches!(q.answer(false), Answer::No("post")));
        assert!(matches!(q.answer(true), Answer::None));
    }

    #[test]
    fn a_new_question_takes_the_place_of_the_old_one() {
        let mut q = Question::default();
        q.ask(1, "one?");
        q.ask(2, "two?");
        assert_eq!(q.prompt(), Some("two?"));
        assert!(matches!(q.answer(true), Answer::Yes(2)));
        q.ask(3, "three?");
        q.forget();
        assert!(matches!(q.answer(true), Answer::None));
    }
}
