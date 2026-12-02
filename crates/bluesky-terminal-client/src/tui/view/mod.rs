//! Drawing. Every function here reads the [`App`] and writes to a frame;
//! the only state it changes is each list's scroll offset.

use terminal_kit::view::draw_multi_input;
use terminal_kit::view::draw_single_input;
use terminal_kit::view::first_visible as first_shown;
use terminal_kit::view::scroll_offset;

use crate::tui::images::small_avatar;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect, Size};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

use crate::api::types::{Embed, Media, Post, Profile, RefPost, ReplyContext};
use crate::api::{MAX_POST_BYTES, MAX_POST_GRAPHEMES, grapheme_len, post_length_problem};
use crate::config::ColumnSource;
use crate::i18n::{self, n};
use crate::media;
use crate::tui::app::{
    App, Compose, EditProfile, List, LoginForm, Overlay, SearchMode, SettingEdit, SettingRow, Tab,
    ThreadView,
};
use crate::tui::columns::Rows;
use crate::tui::files::{Browser, EntryKind};
use crate::tui::images::Images;
use crate::tui::input::TextInput;
use crate::tui::keys;
use crate::tui::text::{drawable, format_time, truncate, wrap};
use crate::tui::theme::{THEMES, Theme};
use crate::tui::thread::{MAX_INDENT, RowKind, ThreadRow};
use crate::tui::worker::NotifItem;
use crate::video::format_seconds;

mod compose;
mod overlays;
mod posts;
#[cfg(test)]
mod state_fuzz;
mod tabs;
#[cfg(test)]
mod tests;

use compose::*;
use overlays::*;
use posts::*;
use tabs::*;

/// Width of the selection marker column.
const MARK_W: u16 = 2;
/// Rows for a post's embedded images when the AppView gives no aspect ratio.
#[cfg(test)]
const IMAGE_ROWS: u16 = 8;
/// Bounds on the rows a post's embedded images take.
#[cfg(test)]
const IMAGE_ROWS_MIN: u16 = 3;
#[cfg(test)]
const IMAGE_ROWS_MAX: u16 = 12;
/// Widest a single embedded image may be, in cells.
#[cfg(test)]
const IMAGE_MAX_W: u16 = 36;
/// Avatar size on the profile tab, in cells.
const BIG_AVATAR: (u16, u16) = (12, 6);

/// The key hints are one row: the keys that act on a post are behind `.`,
/// so the row stays short enough to read at a glance instead of becoming a
/// wall of text that hides the posts. A language whose words are longer
/// than English's may take a second row rather than lose a key such as
/// `esc` or `q` off its end.
/// Themes the picker shows at once; the rest scroll.
const THEME_ROWS: usize = 10;
/// Widest the error box gets, in cells.
const ERROR_W: u16 = 76;
/// Widest the actions list gets, in cells.
const ACTIONS_W: u16 = 44;
/// Widest the settings screen gets, in cells: room for a long path.
const SETTINGS_W: u16 = 72;
/// Widest the help box gets, in cells, and the column its keys take.
#[cfg(test)]
const HELP_W: u16 = 64;
#[cfg(test)]
const HELP_KEYS: usize = terminal_kit::view::HELP_KEYS;
/// Size of a picture's thumbnail in the composer, in cells.
const THUMB: (u16, u16) = (14, 5);
/// Smallest terminal the client draws in, in cells. The rows are the tab
/// bar, the key hints, the status line, and one whole post under them; the
/// columns are the selection marker, an avatar, and enough of a post to
/// read. Below either bound the screen would be shreds of all of them with
/// nothing to say why, so it says why instead.
const MIN_W: u16 = 24;
const MIN_H: u16 = 8;

/// Draw the whole UI.
pub(crate) fn draw(frame: &mut Frame, app: &mut App, images: &mut Images) {
    let url = if app.inline_video() && app.overlay.is_none() {
        app.selected_post().and_then(|p| {
            p.embed.as_ref().and_then(|e| {
                e.media().into_iter().find_map(|m| match m {
                    Media::Video { playlist, .. } => Some(playlist),
                    _ => None,
                })
            })
        })
    } else {
        None
    };
    images.select_inline_video(url.as_deref());
    let hits =
        terminal_kit::mouse::HitMap::capture(frame.area(), || draw_screen(frame, app, images));
    *app.mouse_hits.borrow_mut() = hits;
    images.end_frame();
}

fn draw_screen(frame: &mut Frame, app: &mut App, images: &mut Images) {
    let area = frame.area();
    let t = app.theme;
    images.begin_frame(Size::new(area.width, area.height), t.dim());
    // Every cell starts in the theme's colors, so a theme with its own
    // background covers the whole terminal, not only the cells with text.
    frame.render_widget(Block::new().style(t.base()), area);
    if area.width < MIN_W || area.height < MIN_H {
        // Nothing of the client is drawn, so a video would decode pictures
        // that never reach the screen.
        images.stop_video();
        draw_too_small(frame, area, &t);
        return;
    }
    if let Some(form) = &app.login {
        draw_login(frame, area, form, &t);
        return;
    }
    // The key hints wrap onto more rows on a narrow screen rather than
    // being cut off.
    // Read before the overlay is borrowed below: the list comes from the
    // whole app.
    let actions = keys::actions(app);
    let column_titles: Vec<String> = if matches!(app.overlay, Some(Overlay::AddColumn { .. })) {
        app.column_choices()
            .iter()
            .map(|s| match s {
                ColumnSource::Search { .. } => i18n::t("Search…").to_string(),
                ColumnSource::Author { handle, .. } => i18n::tf("Your posts (@{})", &[handle]),
                ColumnSource::Feed { name, .. } => i18n::tf("Feed: {}", &[name]),
                other => other.title(),
            })
            .collect()
    } else {
        Vec::new()
    };
    let settings = if matches!(app.overlay, Some(Overlay::Settings { .. })) {
        app.settings_rows()
    } else {
        Vec::new()
    };
    let [top, rule, body, status_row] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    draw_tabs(frame, top, app);
    let body = terminal_kit::chrome::panel(frame, rule, body, &view_position(app), &t);
    let inline = app.inline_video() && app.overlay.is_none();
    if let Some(th) = app.threads.last_mut() {
        let me = app.session.as_ref().map(|s| s.did.as_str());
        draw_thread(frame, body, th, images, PostContext { me, inline }, &t);
    } else if matches!(app.overlay, Some(Overlay::Search)) {
        // The box's hints can change the height available to the list. Do
        // not let drawing underneath it move the saved scroll position.
        draw_tab(frame, body, &mut app.clone(), images, &t);
    } else {
        draw_tab(frame, body, app, images, &t);
    }
    draw_status(frame, status_row, app, images);
    // Tall overlays must not hide part of a complete key hint in the footer.
    let area = Rect {
        height: area.height.saturating_sub(1),
        ..area
    };
    terminal_kit::mouse::end_columns();
    if app.overlay.is_some() {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
    match &mut app.overlay {
        Some(Overlay::Search) => draw_search_box(frame, body, &app.search, &t),
        Some(Overlay::Compose(c)) => {
            draw_compose(frame, area, c, images, &t);
            if let Some(b) = &mut c.browser {
                draw_browser(frame, area, b, images, &t);
            }
        }
        Some(Overlay::EditProfile(e)) => {
            draw_edit_profile(frame, area, e, &t);
            if let Some(b) = &mut e.browser {
                draw_browser(frame, area, b, images, &t);
            }
        }
        Some(Overlay::Help { scroll }) => draw_help(frame, area, scroll, images, &t),
        Some(Overlay::Actions { selected, .. }) => {
            draw_actions(frame, area, &actions, *selected, &t)
        }
        Some(Overlay::AddColumn { selected, query }) => {
            draw_add_column(frame, area, &column_titles, *selected, query.as_ref(), &t);
        }
        Some(Overlay::Accounts { selected }) => {
            let me = app.session.as_ref().map(|s| s.did.clone());
            draw_account_list(frame, area, &app.accounts, *selected, me.as_deref(), &t)
        }
        Some(Overlay::Languages { selected }) => {
            draw_languages(frame, area, *selected, i18n::current(), &t);
        }
        Some(Overlay::Settings { selected, edit }) => {
            let typing = match edit {
                Some(SettingEdit::Text(input)) => Some(&*input),
                _ => None,
            };
            draw_settings(frame, area, &settings, *selected, typing, &t);
            if let Some(SettingEdit::Folder(b)) = edit {
                draw_browser(frame, area, b.as_mut(), images, &t);
            }
        }
        Some(Overlay::Themes { selected, .. }) => draw_themes(frame, area, *selected, &t),
        Some(Overlay::Viewer {
            media,
            index,
            replay,
        }) => draw_viewer(frame, area, media, *index, *replay, images, &t),
        None => {}
    }
    if let Some(s) = app.status.as_ref().filter(|s| s.error && s.popup) {
        draw_error(frame, area, &s.text, &t);
    }
    if matches!(
        app.overlay,
        Some(
            Overlay::Compose(_)
                | Overlay::EditProfile(_)
                | Overlay::Search
                | Overlay::Settings { edit: Some(_), .. }
                | Overlay::AddColumn { query: Some(_), .. }
        )
    ) {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
    if app.confirm.is_some() {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
}

use terminal_kit::viewer::fit;

/// The screen for a terminal too small for the client: what is wrong, and
/// the size to reach. The numbers are there so the window can be dragged
/// until they meet, rather than guessed at.
fn draw_too_small(frame: &mut Frame, area: Rect, t: &Theme) {
    let w = usize::from(area.width).max(1);
    let mut lines: Vec<Line> = wrap(i18n::t("Terminal too small"), w)
        .into_iter()
        .map(|l| Line::styled(l, t.accent().bold()).centered())
        .collect();
    let size = i18n::tf(
        "{} needed, now {}",
        &[
            &format!("{MIN_W}x{MIN_H}"),
            &format!("{}x{}", area.width, area.height),
        ],
    );
    lines.extend(wrap(&size, w).into_iter().map(|l| Line::raw(l).centered()));
    let h = lines.len() as u16;
    frame.render_widget(
        Paragraph::new(lines),
        Rect {
            y: area.y + area.height.saturating_sub(h) / 2,
            height: h.min(area.height),
            ..area
        },
    );
}

/// An error in a box in the middle of the screen, over everything, where it
/// is seen. It goes with the next key, or by itself after a while.
fn draw_error(frame: &mut Frame, area: Rect, text: &str, t: &Theme) {
    terminal_kit::mouse::record(area, terminal_kit::mouse::Target::Block);
    let w = ERROR_W.min(area.width.saturating_sub(4)).max(10);
    let inner_w = usize::from(w.saturating_sub(4)).max(1);
    let mut lines: Vec<Line> = wrap(i18n::t(text), inner_w)
        .into_iter()
        .map(|l| Line::styled(l, t.error()))
        .collect();
    lines.push(Line::default());
    lines.push(Line::styled(i18n::t("any key closes this"), t.dim()));
    let h = lines.len() as u16 + 2;
    let r = terminal_kit::view::centered_rect(area, w, h);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", i18n::t("Error")))
        .border_style(t.error())
        .style(t.base());
    let inner = terminal_kit::view::draw_panel(frame, r, block, None);
    frame.render_widget(
        Paragraph::new(lines),
        Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            ..inner
        },
    );
}

fn draw_tab(frame: &mut Frame, body: Rect, app: &mut App, images: &mut Images, t: &Theme) {
    if app.visitor_needs_login() {
        frame.render_widget(
            Paragraph::new(i18n::t(
                "log in with A then a; / search accounts to read public posts",
            ))
            .wrap(ratatui::widgets::Wrap { trim: false })
            .style(t.dim()),
            body,
        );
        return;
    }
    let t = *t;
    match app.tab {
        Tab::Timeline if app.search.active.is_some() => {
            draw_search_results(frame, body, app, images)
        }
        Tab::Timeline => draw_timeline(frame, body, app, images, &t),
        Tab::Profile => draw_profile(frame, body, app, images),
        Tab::Notifications => draw_notifications(frame, body, app, images),
        Tab::Columns => draw_columns(frame, body, app, images, &t),
        Tab::Chat => draw_chat(frame, body, app, images, &t),
    }
}

fn draw_tabs(frame: &mut Frame, area: Rect, app: &App) {
    let t = &app.theme.clone();
    let mut spans = Vec::new();
    let route = (app.tab == Tab::Profile)
        .then_some(app.profile.came_from)
        .flatten()
        .map(|from| (i18n::t(from.title()), i18n::t("Profile")));
    let child = (!app.threads.is_empty()).then(|| i18n::t("Thread"));
    for (i, tab) in Tab::ALL.iter().enumerate() {
        let title = if *tab == Tab::Timeline && app.search.active.is_some() {
            format!(
                "{} › {}",
                i18n::t(tab.title()),
                i18n::tf("Search: {}", &[&drawable(app.search_query())])
            )
        } else {
            i18n::t(tab.title()).to_string()
        };
        let label = match (tab, app.unread) {
            (Tab::Notifications, n) if n > 0 => format!(" {} {title} ({n}) ", i + 1),
            (Tab::Chat, _) if app.chat.unread() > 0 => {
                format!(" {} {title} ({}) ", i + 1, app.chat.unread())
            }
            _ => format!(" {} {title} ", i + 1),
        };
        let active = *tab == app.tab.shown_as();
        spans.push(terminal_kit::chrome::tab(label, active, child, route));
    }
    let account = app
        .session
        .as_ref()
        .map(|s| format!("@{}", s.handle))
        .unwrap_or_else(|| i18n::t("visitor").to_string());
    let rest =
        terminal_kit::chrome::new_posts(frame, area, app.new_posts_count(), i18n::t("{} new"), t);
    terminal_kit::chrome::header(frame, rest, "bsky", spans, &account, t);
}

/// Position, whole key hints, transient messages and live activity.
fn draw_status(frame: &mut Frame, area: Rect, app: &App, images: &Images) {
    let t = &app.theme.clone();
    let right = if app.pending > 0 || images.loading() {
        i18n::t("loading…").to_owned()
    } else {
        String::new()
    };
    let left = app
        .status
        .as_ref()
        .filter(|s| !s.error || !s.popup)
        .map(|s| Span::styled(i18n::t(&s.text), if s.error { t.error() } else { t.ok() }));
    let paused = app
        .new_posts_reason()
        .filter(|_| app.overlay.is_none())
        .map(|why| i18n::t("new posts paused: {}").replace("{}", &why));
    let left = left.or_else(|| paused.as_deref().map(|s| Span::styled(s, t.dim())));
    terminal_kit::chrome::status(
        frame,
        area,
        &view_position(app),
        &terminal_kit::hints::new_posts(
            keys::hints(app),
            app.overlay.is_none() && app.new_posts_count().0 > 0,
            i18n::t,
        ),
        left,
        &right,
        t,
    );
}

/// `text` wrapped to `width` cells by the client's own rule. Ratatui's
/// wrapping lets a wide character start in the last column, which draws it
/// half off the edge and loses the words after it on that line.
fn wrapped(text: &str, width: u16) -> Paragraph<'static> {
    Paragraph::new(
        wrap(text, usize::from(width))
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    )
}

/// What an empty list says: why it failed to load, or that it is empty.
fn empty_message<T>(frame: &mut Frame, area: Rect, list: &List<T>, empty: &str, t: &Theme) {
    let p = match &list.error {
        Some(e) => {
            wrapped(&format!(" {e}  {}", i18n::t("(R to retry)")), area.width).style(t.error())
        }
        None => Paragraph::new(format!(" {}", i18n::t(empty.trim_start()))).style(t.dim()),
    };
    frame.render_widget(p, area);
}

/// A box of `w` x `h` centered in `area`, cleared.
fn popup(frame: &mut Frame, area: Rect, w: u16, h: u16, title: &str, t: &Theme) -> Rect {
    let r = terminal_kit::view::centered_rect(area, w, h);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(t.base())
        .border_style(t.accent())
        .title(format!(" {} ", i18n::t(title)));
    terminal_kit::view::draw_panel(frame, r, block, Some(area.x))
}

/// A byte count the way a person reads it.
use terminal_kit::text::human_bytes;

use crate::tui::text::truncate_start;

fn view_position(app: &App) -> String {
    let pos = terminal_kit::chrome::position;
    if let Some(thread) = app.threads.last() {
        return pos(
            i18n::t("Thread"),
            thread.list.selected,
            thread.list.items.len(),
        );
    }
    if app.tab == Tab::Timeline
        && let Some(mode) = app.search.active
    {
        let (selected, len) = match mode {
            SearchMode::Posts => (app.search.posts.selected, app.search.posts.items.len()),
            SearchMode::Accounts => (app.search.actors.selected, app.search.actors.items.len()),
        };
        return pos(i18n::t("Search"), selected, len);
    }
    let (selected, len) = match app.tab {
        Tab::Timeline => (app.timeline.selected, app.timeline.items.len()),
        Tab::Notifications => (app.notifications.selected, app.notifications.items.len()),
        Tab::Profile => (app.profile.posts.selected, app.profile.posts.items.len()),
        Tab::Chat => (app.chat.convos.selected, app.chat.convos.items.len()),
        Tab::Columns => app
            .columns
            .focused()
            .map(|c| crate::tui::columns::each_list!(&c.rows, |l| (l.selected, l.items.len())))
            .unwrap_or_default(),
    };
    pos(i18n::t(app.tab.title()), selected, len)
}
