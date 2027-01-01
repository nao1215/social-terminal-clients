//! Drawing helpers for terminal clients built on ratatui and crossterm.
//!
//! Clients adapt service data into shared post and composer models. This
//! crate owns list geometry, media placement, selection, help and screen
//! chrome, alongside text editing, graphics, terminal setup and cleanup.
//!
//! - [`post`]: posts, notifications and threads with shared media columns.
//! - [`composer`]: draft frames, attachment editors and shortcut decoding.
//! - [`help`]: translated key tables and graphics capabilities.
//! - [`chrome`] and [`columns`]: headers, breadcrumbs, status and column frames.
//! - [`text`]: display width, wrapping and truncation by grapheme cluster.
//! - [`input`]: a text field whose cursor steps over whole graphemes.
//! - [`scale`]: fast scaling of a picture to the box it is drawn in.
//! - [`events`]: the terminal's input events.
//! - [`clipboard`]: the OSC 52 sequence that fills the terminal's clipboard.
//! - [`theme`]: color themes and the color depth of the terminal.
//! - [`terminal`]: whether the client runs in a terminal and which graphics
//!   protocol it speaks.
//! - [`screen`]: raw mode and the alternate screen, frames written whole,
//!   and the terminal put back.
//! - [`clock`]: timestamps as local time.
//! - [`inflight`]: the jobs on their way, waited for before quitting.
//! - [`notice`]: how long a notice stays up, and a question that waits for
//!   its answer.
//! - [`writes`]: the writes on their way, waited for and not sent twice.

// Every item another crate can reach says what it is for: the clients read
// it from rustdoc, and an undocumented addition is the first sign of API
// that nobody asked for. It is here rather than in Cargo.toml because a
// package that takes the workspace's lints cannot add its own there.
#![deny(missing_docs)]

pub mod chrome;
pub mod clipboard;
pub mod clock;
pub mod columns;
pub mod composer;
pub mod download;
pub mod dwell;
pub mod emoji;
pub mod events;
pub mod help;
pub mod hints;
pub mod inflight;
pub mod input;
pub mod notice;
pub mod paging;
pub mod post;
pub mod retry;
pub mod scale;
pub mod screen;
pub mod terminal;
pub mod text;
pub mod theme;
pub mod viewer;
pub mod writes;

pub mod media;

pub mod files;

pub mod locale;

pub mod confirm;

pub mod browser;

/// Command errors and exit statuses used by the clients.
pub mod error;

pub mod i18n;

#[cfg(feature = "test-support")]
pub mod test_support;

pub mod view;

pub mod output;
pub mod paths;

/// Private storage for multiple accounts on the same server.
pub mod accounts;

pub mod new_posts;

pub mod mouse;

#[cfg(feature = "cli")]
pub mod cli;
