//! How long a read the server turned away waits before it is tried again.

use std::time::Duration;

/// How many times a read the server turned away is tried again.
pub const MAX_RETRIES: u32 = 3;

/// The longest wait before trying again, whatever the server asks: a
/// command that hangs for an hour looks broken.
const MAX_WAIT: Duration = Duration::from_secs(60);

/// The wait before try `attempt` (from 0) is made again: what the server
/// asked for, but never less than 1, 2, 4 s and so on, and never more than
/// a minute. A server under load may answer `Retry-After: 0`; trying
/// again at once only spends the tries.
pub fn wait(attempt: u32, asked: Option<Duration>) -> Duration {
    let backoff = Duration::from_secs(1u64 << attempt.min(6));
    asked.unwrap_or_default().max(backoff).min(MAX_WAIT)
}

/// What a command says while it waits.
pub fn message(wait: Duration, host: &str) -> String {
    format!("{host} asks to wait; trying again in {} s", wait.as_secs())
}

/// Say on stderr why the command is quiet, then wait. stdout carries the
/// output, so it is not written there.
pub fn wait_and_say(wait: Duration, host: &str) {
    use std::io::Write;
    #[expect(
        clippy::let_underscore_must_use,
        reason = "a note on stderr while waiting; the wait and the call go on whether it showed or not"
    )]
    let _: std::io::Result<()> = writeln!(std::io::stderr(), "{}", message(wait, host));
    std::thread::sleep(wait);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rstest::rstest]
    #[case(0, None, 1)]
    #[case(1, None, 2)]
    #[case(2, None, 4)]
    #[case(0, Some(0), 1)]
    #[case(2, Some(0), 4)]
    #[case(0, Some(7), 7)]
    #[case(2, Some(3), 4)]
    #[case(0, Some(3600), 60)]
    #[case(40, None, 60)]
    fn the_wait_is_what_was_asked_within_the_backoff_and_a_minute(
        #[case] attempt: u32,
        #[case] asked: Option<u64>,
        #[case] secs: u64,
    ) {
        assert_eq!(
            wait(attempt, asked.map(Duration::from_secs)),
            Duration::from_secs(secs)
        );
    }

    #[test]
    fn the_message_names_the_host_and_the_seconds() {
        assert_eq!(
            message(Duration::from_secs(2), "misskey.io"),
            "misskey.io asks to wait; trying again in 2 s"
        );
    }
}
