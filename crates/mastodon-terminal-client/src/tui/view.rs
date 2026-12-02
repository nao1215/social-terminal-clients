//! Drawing the client, as bsky and msky draw theirs: the tab row, the list
//! or thread shown, the keys that work there, and the status row; the help,
//! the actions, the theme picker and the composer over them.
//!
//! Everything a server wrote reaches the screen through
//! [`terminal_kit::text::drawable`] (in [`wrap`], [`truncate`] and
//! [`truncate_line`]), so an escape sequence in a post is drawn as text.

use terminal_kit::view::scroll_offset;
use terminal_kit::view::truncate_line;

use ratatui::Frame;
use terminal_kit::media::images::Images;
mod accounts;
mod browse;
mod chat;
mod deck;
mod edit_profile;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use terminal_kit::text::{cells, drawable, format_time, graphemes, truncate, wrap};

use crate::api::types::{Account, Media, Notification, Status};
use crate::i18n::{n, t, tf};
use crate::tui::app::{App, Compose, Field, Overlay, Tab, visibility_label};
use crate::tui::keys;
use crate::tui::list::{Keyed, List, Row};
use crate::tui::theme::{self, THEMES, Theme};

/// The marker column left of a list's items.
const MARK_W: u16 = 2;
/// How far in a reply is drawn per level of its thread.
const INDENT: u16 = 2;
/// The most rows the hints take.
const ERROR_W: u16 = 76;
const LIST_W: u16 = 52;
/// The smallest terminal the client draws in.
pub(crate) const MIN_W: u16 = 24;
pub(crate) const MIN_H: u16 = 8;

#[cfg(test)]
pub(crate) fn draw(frame: &mut Frame, app: &mut App) {
    draw_with_images(frame, app, &mut Images::none());
}

pub(crate) fn draw_with_images(frame: &mut Frame, app: &mut App, images: &mut Images) {
    app.kitty_graphics = images.supports_inline_video();
    let url = if app.inline_video() && app.overlay.is_none() {
        app.selected()
            .filter(|n| n.warning().is_none() || app.opened.contains(&n.id))
            .and_then(status_video)
            .map(str::to_string)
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
    let th = app.theme;
    images.begin_frame(area.as_size(), th.dim());
    frame.render_widget(Block::new().style(th.base()), area);
    if area.width < MIN_W || area.height < MIN_H {
        draw_too_small(frame, area, &th);
        return;
    }
    let [top, rule, body, status_row] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    draw_tabs(frame, top, app);
    let body = terminal_kit::chrome::panel(frame, rule, body, &view_position(app), &th);
    let opened = app.opened.clone();
    let ctx = Ctx {
        opened: &opened,
        t: th,
    };
    if let Some(thread) = app.threads.last_mut() {
        draw_thread(frame, body, &mut thread.rows, &ctx, images);
    } else if app.tab == Tab::Chat {
        chat::draw(frame, body, app, images, &ctx);
    } else if app.in_deck() {
        deck::draw(frame, body, app, images, &ctx);
    } else if app.search_results() || app.tab == Tab::Profile {
        browse::draw_browse(frame, body, app, images, &ctx);
    } else {
        match app.tab.kind() {
            Some(kind) => {
                let i = Tab::ALL.iter().position(|t| *t == app.tab).unwrap_or(0);
                let login = app.tab.needs_login() && app.session.is_none();
                let host = app.host().to_string();
                let list = &mut app.timelines[i];
                if login {
                    draw_needs_login(frame, body, &host, &th);
                } else {
                    let empty = match kind {
                        crate::cli::TimelineKind::Home => {
                            n!("No posts from the accounts you follow yet. Press R to refresh.")
                        }
                        _ => n!("No posts yet. Press R to refresh."),
                    };
                    draw_statuses(frame, body, list, empty, &ctx, images);
                }
            }
            None if app.session.is_none() => {
                let host = app.host().to_string();
                draw_needs_login(frame, body, &host, &th);
            }
            None => draw_notifications(frame, body, &mut app.notifications, &ctx, images),
        }
    }
    if app.tab == Tab::Chat && app.threads.is_empty() {
        terminal_kit::mouse::record(body, terminal_kit::mouse::Target::Block);
    }
    draw_status(frame, status_row, app, images);
    // Tall overlays must not hide part of a complete key hint in the footer.
    let area = Rect {
        height: area.height.saturating_sub(1),
        ..area
    };
    let counted = match &app.overlay {
        Some(Overlay::Compose(c)) => Some(app.counted(c)),
        _ => None,
    };
    let actions: Vec<String> = match &app.overlay {
        Some(Overlay::Actions { .. }) => keys::actions(app)
            .iter()
            .map(|(k, d)| format!("{k:<6} {d}"))
            .collect(),
        _ => Vec::new(),
    };
    let column_choices = app.column_choices();
    let settings_rows = app.settings_rows();
    terminal_kit::mouse::end_columns();
    if app.overlay.is_some() {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
    match &mut app.overlay {
        Some(Overlay::Login {
            input,
            url,
            waiting,
        }) => accounts::login(frame, body, input, url.as_deref(), *waiting, &th),
        Some(Overlay::Logout { host }) => {
            let host = app
                .accounts
                .iter()
                .find(|s| s.key() == *host)
                .map_or_else(|| host.clone(), |s| format!("@{}@{}", s.username, s.host()));
            let inner = popup(frame, body, 64, 6, t("Log out"), &th);
            frame.render_widget(
                wrapped(
                    &tf("Remove the saved login for {}? y confirms", &[&host]),
                    inner.width,
                ),
                inner,
            );
        }
        Some(Overlay::AddColumn { selected, query }) => {
            deck::picker(frame, area, *selected, query.as_ref(), &column_choices, &th)
        }
        Some(Overlay::CloseColumn(_)) => {
            let inner = popup(frame, area, 64, 5, t("Close column?"), &th);
            frame.render_widget(
                Paragraph::new(t("y confirms; any other key cancels")),
                inner,
            );
        }
        Some(Overlay::EditProfile(e)) => edit_profile::draw(frame, area, e, images, &th),
        Some(Overlay::Confirm(c)) => {
            let title = match c {
                crate::tui::app::Confirmation::Delete(_) => t("Delete this post?"),
                crate::tui::app::Confirmation::Relation {
                    action: crate::tui::worker::RelationAction::Mute,
                    ..
                } => t("Toggle mute for this account?"),
                _ => t("Toggle block for this account?"),
            };
            let inner = popup(frame, area, 64, 5, title, &th);
            frame.render_widget(
                wrapped(t("y confirms; any other key cancels"), inner.width),
                inner,
            );
        }
        Some(Overlay::Report(r)) => draw_report(frame, area, r, &th),
        Some(Overlay::Help { scroll }) => draw_help(frame, area, scroll, images, &th),
        Some(Overlay::Actions { selected }) => {
            draw_choices(frame, body, t("Actions"), &actions, *selected, &th);
        }
        Some(Overlay::Themes { selected, .. }) => {
            let rows: Vec<String> = THEMES.iter().map(|t| t.name.to_string()).collect();
            draw_choices(frame, body, t("Theme"), &rows, *selected, &th);
        }
        Some(Overlay::Compose(c)) => {
            draw_compose(frame, area, c, counted.unwrap_or((0, 0)), &th);
            if let Some(b) = &mut c.browser {
                b.draw(frame, area, images, &th, t);
            }
        }
        Some(Overlay::Viewer {
            files,
            index,
            generation,
        }) => browse::draw_viewer(frame, area, files, *index, *generation, images, &th),
        Some(Overlay::SettingText { row, input }) => {
            let inner = popup(
                frame,
                body,
                72,
                7,
                t(if *row == 2 {
                    n!("Download folder")
                } else {
                    n!("Browser")
                }),
                &th,
            );
            let layout = input.layout(usize::from(inner.width.max(1)));
            frame.render_widget(Paragraph::new(layout.lines.join("\n")), inner);
            frame.set_cursor_position((
                inner.x + (layout.cursor.1 as u16).min(inner.width.saturating_sub(1)),
                inner.y,
            ));
        }
        Some(Overlay::Settings { selected }) => {
            let rows = settings_rows;
            draw_choices(frame, body, t("Settings"), &rows, *selected, &th);
        }
        Some(Overlay::Languages { selected }) => draw_choices(
            frame,
            body,
            t("Language"),
            &["English".into(), "日本語".into()],
            *selected,
            &th,
        ),
        Some(Overlay::Accounts { selected }) => {
            let rows: Vec<_> = app
                .accounts
                .iter()
                .map(|a| {
                    format!(
                        "{} @{}@{}",
                        if app.session.as_ref().is_some_and(|s| s.key() == a.key()) {
                            "*"
                        } else {
                            " "
                        },
                        crate::text::one_line(&a.username),
                        a.host()
                    )
                })
                .collect();
            let rows = if rows.is_empty() {
                vec![t("No saved accounts. Press a to log in.").into()]
            } else {
                rows
            };
            draw_choices(frame, body, t("Accounts"), &rows, *selected, &th);
        }
        None => {}
    }
    if app.search.editing {
        browse::search_box(frame, body, app, &th);
    }
    if let Some(m) = app.message.as_ref().filter(|m| m.error) {
        draw_error(frame, area, &m.text, &th);
    }
    if app.search.editing
        || matches!(
            app.overlay,
            Some(
                Overlay::Compose(_)
                    | Overlay::EditProfile(_)
                    | Overlay::SettingText { .. }
                    | Overlay::Report(_)
            )
        )
    {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
}

/// What every status is drawn with.
struct Ctx<'a> {
    /// The statuses whose warning `w` opened.
    opened: &'a std::collections::HashSet<String>,
    t: Theme,
}

/// The screen for a terminal too small for the client, as bsky's says.
fn draw_too_small(frame: &mut Frame, area: Rect, th: &Theme) {
    let w = usize::from(area.width).max(1);
    let mut lines: Vec<Line> = wrap(t("Terminal too small"), w)
        .into_iter()
        .map(|l| Line::styled(l, th.accent().bold()).centered())
        .collect();
    let size = tf(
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

/// An error in a box in the middle of the screen, over everything. It goes
/// with the next key, or by itself after a while.
fn draw_error(frame: &mut Frame, area: Rect, text: &str, th: &Theme) {
    terminal_kit::mouse::record(area, terminal_kit::mouse::Target::Block);
    let w = ERROR_W.min(area.width.saturating_sub(4)).max(10);
    let inner_w = usize::from(w.saturating_sub(4)).max(1);
    let mut lines: Vec<Line> = wrap(text, inner_w)
        .into_iter()
        .map(|l| Line::styled(l, th.error()))
        .collect();
    lines.push(Line::default());
    lines.push(Line::styled(t("any key closes this"), th.dim()));
    let h = lines.len() as u16 + 2;
    let r = terminal_kit::view::centered_rect(area, w, h);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", t("Error")))
        .border_style(th.error())
        .style(th.base());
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

fn draw_tabs(frame: &mut Frame, area: Rect, app: &App) {
    let th = app.theme;
    let mut spans = Vec::new();
    let route = (app.tab == Tab::Profile)
        .then_some(app.profile.back)
        .flatten()
        .map(|from| (t(from.title()), t("Profile")));
    let child = (!app.threads.is_empty()).then(|| t("Thread"));
    for (i, &tab) in Tab::ALL.iter().enumerate() {
        let count = if tab == Tab::Notifications && app.unread > 0 {
            format!(" ({})", app.unread)
        } else {
            String::new()
        };
        let title = if app.search.back.is_some() && tab == app.search.tab {
            format!(
                "{} › {}",
                t(tab.title()),
                tf("Search: {}", &[&app.search.query])
            )
        } else {
            t(tab.title()).to_string()
        };
        let label = format!(" {} {}{} ", i + 1, drawable(&title), count);
        let active = tab == app.tab;
        spans.push(terminal_kit::chrome::tab(label, active, child, route));
    }
    let name = match app.session.as_ref().filter(|s| !s.username.is_empty()) {
        Some(s) => format!("@{}@{} ", s.username, app.host()),
        None if app.session.is_some() => format!("{} ", app.host()),
        None => format!("{} ({}) ", app.host(), t("visitor")),
    };
    let name = drawable(&name).into_owned();
    let rest =
        terminal_kit::chrome::new_posts(frame, area, app.new_posts_count(), t("{} new"), &th);
    terminal_kit::chrome::header(frame, rest, "mstdn", spans, &name, &th);
}

/// The last message on the left; activity on the right, as bsky's.
fn draw_status(frame: &mut Frame, area: Rect, app: &App, images: &Images) {
    let th = app.theme;
    let right = if app.pending() > 0 || images.loading() {
        t("loading…").to_owned()
    } else {
        String::new()
    };
    let relationship = app
        .account_target()
        .and_then(|a| app.relationships.get(&a.id))
        .map(App::relationship_label);
    let message = app
        .message
        .as_ref()
        .filter(|m| !m.error)
        .map(|m| m.text.as_str());
    let text = match (relationship, message) {
        (Some(r), Some(m)) => Some(format!("{r} · {m}")),
        (Some(r), None) => Some(r),
        (None, m) => m.map(str::to_owned),
    };
    let left = text.as_deref().map(|text| Span::styled(text, th.ok()));
    let paused = app
        .new_posts_reason()
        .filter(|_| app.overlay.is_none())
        .map(|why| t("new posts paused: {}").replace("{}", &why));
    let left = left.or_else(|| paused.as_deref().map(|s| Span::styled(s, th.dim())));
    terminal_kit::chrome::status(
        frame,
        area,
        &view_position(app),
        &terminal_kit::hints::new_posts(
            keys::hints(app),
            app.overlay.is_none() && app.new_posts_count().0 > 0,
            t,
        ),
        left,
        &right,
        &th,
    );
}

/// `text` wrapped to `width` cells by the client's own rule.
fn wrapped(text: &str, width: u16) -> Paragraph<'static> {
    Paragraph::new(
        wrap(text, usize::from(width))
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    )
}

/// What an empty list says: why it failed to load, or that it is empty.
fn empty_message<T>(frame: &mut Frame, area: Rect, list: &List<T>, empty: &str, th: &Theme) {
    let p = match &list.error {
        Some(e) => wrapped(&format!(" {e}  {}", t("(R to retry)")), area.width).style(th.error()),
        None => wrapped(&format!(" {}", t(empty)), area.width).style(th.dim()),
    };
    frame.render_widget(p, area);
}

/// A tab the server shows only to an account, opened as a visitor.
fn draw_needs_login(frame: &mut Frame, area: Rect, host: &str, th: &Theme) {
    let text = tf(
        "{} shows this only to accounts that are logged in; run `mstdn login --host {}`",
        &[host, host],
    );
    frame.render_widget(
        wrapped(&format!(" {text}"), area.width).style(th.dim()),
        area,
    );
}

/// `@name` for an account of the server read, `@name@host` for one of
/// another.
pub(crate) fn acct(a: &Account) -> String {
    format!("@{}", a.acct)
}

/// The name an account shows, else its user name.
pub(crate) fn display_name(a: &Account) -> String {
    let name = a.display_name.trim();
    if name.is_empty() {
        a.username.clone()
    } else {
        name.to_string()
    }
}

fn emoji_text(
    text: &str,
    emojis: &[crate::api::types::Emoji],
    pictures: bool,
    urls: &mut Vec<String>,
) -> String {
    let text = drawable(text);
    if !pictures {
        return text.into_owned();
    }
    terminal_kit::emoji::with_emoji_cells(
        &text,
        &mut |name| {
            emojis.iter().find(|e| e.shortcode == name).and_then(|e| {
                let url = if e.static_url.is_empty() {
                    &e.url
                } else {
                    &e.static_url
                };
                (!url.is_empty()).then(|| url.clone())
            })
        },
        urls,
    )
}

/// The text of a status, as it reads.
fn text_of(s: &Status) -> String {
    crate::html::to_text(&s.content)
}

/// The first line of what `s` says, for a line that sums it up: its warning
/// in place of a text it hides.
fn warning_label(s: &Status) -> String {
    if s.filter_warning().is_some() {
        crate::text::drawable(&s.warning().unwrap_or_default()).into_owned()
    } else {
        tf("⚠ CW: {}", &[&s.shown().spoiler_text])
    }
}

fn first_line(s: &Status, opened: bool) -> String {
    if s.warning().is_some() && !opened {
        return warning_label(s);
    }
    let text = text_of(s);
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    if line.is_empty() && !s.media_attachments.is_empty() {
        return files_summary(&s.media_attachments);
    }
    line.to_string()
}

/// How many pictures, videos and other files `files` are.
fn files_summary(files: &[Media]) -> String {
    let count = |k: &[&str]| {
        files
            .iter()
            .filter(|f| k.contains(&f.kind.as_str()))
            .count()
    };
    let (pics, videos, sounds) = (
        count(&["image"]),
        count(&["video", "gifv"]),
        count(&["audio"]),
    );
    let other = files.len() - pics - videos - sounds;
    let plural = |n: usize, one: &str, many: &str| {
        if n == 1 {
            t(one).to_string()
        } else {
            tf(many, &[&n.to_string()])
        }
    };
    let mut parts = Vec::new();
    if pics > 0 {
        parts.push(format!(
            "▣ {}",
            plural(pics, n!("1 picture"), n!("{} pictures"))
        ));
    }
    if videos > 0 {
        parts.push(format!(
            "▶ {}",
            plural(videos, n!("1 video"), n!("{} videos"))
        ));
    }
    if sounds > 0 {
        parts.push(format!(
            "♪ {}",
            plural(sounds, n!("1 sound"), n!("{} sounds"))
        ));
    }
    if other > 0 {
        parts.push(plural(other, n!("1 file"), n!("{} files")));
    }
    parts.join(" · ")
}

/// The lines a status is drawn in, at `width` cells: who boosted it, its
/// header, its warning or its text, its files and its counts.
fn status_lines_nested(
    item: &Status,
    width: u16,
    ctx: &Ctx,
    depth: usize,
    pictures: bool,
    urls: &mut Vec<String>,
) -> Vec<Line<'static>> {
    let th = &ctx.t;
    if item.hidden() {
        return vec![Line::styled(t("[hidden by a filter]"), th.dim())];
    }
    let width = usize::from(width.max(1));
    let s = item.shown();
    let mut lines = Vec::new();
    if item.reblog.is_some() {
        lines.push(Line::styled(
            truncate(
                &tf(
                    "⟳ boosted by {} {}",
                    &[
                        &emoji_text(
                            &display_name(&item.account),
                            &item.account.emojis,
                            pictures,
                            urls,
                        ),
                        &acct(&item.account),
                    ],
                ),
                width,
            ),
            th.repost(),
        ));
    }
    let mut header = vec![
        Span::styled(
            emoji_text(&display_name(&s.account), &s.account.emojis, pictures, urls),
            Style::new().bold(),
        ),
        Span::styled(format!(" {}", acct(&s.account)), th.dim()),
        Span::styled(format!(" · {}", format_time(&s.created_at)), th.dim()),
    ];
    if s.in_reply_to_id.is_some() {
        header.push(Span::styled(format!(" ↩ {}", t("reply")), th.dim()));
    }
    if let Some(v) = match s.visibility.as_str() {
        "unlisted" => Some(n!("quiet public")),
        "private" => Some(n!("followers only")),
        "direct" => Some(n!("mentioned only")),
        _ => None,
    } {
        header.push(Span::styled(format!(" · {}", t(v)), th.dim()));
    }
    lines.push(truncate_line(Line::from(header), width));
    let shown = s.warning().is_none() || ctx.opened.contains(&s.id);
    if s.warning().is_some() {
        lines.extend(
            wrap(&warning_label(s), width)
                .into_iter()
                .map(|l| Line::styled(l, theme::warn(th))),
        );
    }
    let text = text_of(s);
    if shown {
        let text = emoji_text(&text, &s.emojis, pictures, urls);
        lines.extend(wrap(&text, width).into_iter().map(Line::from));
    } else {
        let chars = graphemes(&text).count().to_string();
        let hidden = if s.media_attachments.is_empty() {
            tf("w shows it ({} characters)", &[&chars])
        } else {
            tf(
                "w shows it ({} characters, {} files)",
                &[&chars, &s.media_attachments.len().to_string()],
            )
        };
        lines.push(Line::styled(truncate(&hidden, width), th.dim()));
    }
    if shown && !s.media_attachments.is_empty() {
        let mut spans = Vec::new();
        if s.sensitive {
            spans.push(Span::styled(
                format!("⚠ {} ", t("sensitive")),
                theme::warn(th),
            ));
        }
        let described: Vec<_> = s
            .media_attachments
            .iter()
            .filter(|m| !pictures || m.kind != "image")
            .cloned()
            .collect();
        let summary = files_summary(&described);
        if !summary.is_empty() {
            spans.push(Span::styled(summary, th.dim()));
        }
        if !spans.is_empty() {
            lines.push(truncate_line(Line::from(spans), width));
        }
        for m in s.media_attachments.iter().filter(|_| !pictures) {
            if let Some(alt) = m.description.as_deref().filter(|d| !d.trim().is_empty()) {
                lines.push(Line::styled(
                    truncate(&format!("  ALT {alt}"), width),
                    th.dim(),
                ));
            }
        }
    }
    if shown && let Some(card) = &s.card {
        for line in [
            card.title.as_str(),
            card.description.as_str(),
            card.url.as_str(),
        ] {
            if !line.is_empty() {
                lines.extend(
                    wrap(&crate::text::drawable(line), width.saturating_sub(2).max(1))
                        .into_iter()
                        .take(3)
                        .map(|line| Line::styled(format!("│ {line}"), th.dim())),
                );
            }
        }
    }
    if shown && let Some(p) = &s.poll {
        for o in &p.options {
            let votes = o.votes_count.map(|v| format!(" ({v})")).unwrap_or_default();
            lines.push(Line::styled(
                truncate(&format!("  ○ {}{votes}", o.title), width),
                th.dim(),
            ));
        }
    }
    if shown && let Some((state, quoted)) = s.quote_view() {
        lines.push(Line::styled(truncate(t("Quoted post"), width), th.repost()));
        if state == "accepted"
            && depth < 2
            && width > 4
            && let Some(quoted) = quoted
        {
            for mut line in
                status_lines_nested(quoted, (width - 2) as u16, ctx, depth + 1, pictures, urls)
            {
                line.spans.insert(0, Span::styled("│ ", th.repost()));
                lines.push(line);
            }
        } else {
            lines.push(Line::styled(
                truncate(t("quote unavailable or awaiting approval"), width),
                th.dim(),
            ));
        }
    }
    let (star, star_style) = if s.favourited == Some(true) {
        ("★", th.like())
    } else {
        ("☆", th.dim())
    };
    let boost_style = if s.reblogged == Some(true) {
        th.repost()
    } else {
        th.dim()
    };
    let stats = vec![
        Span::styled(format!("{star} {}", s.favourites_count), star_style),
        Span::raw("   "),
        Span::styled(format!("⟳ {}", s.reblogs_count), boost_style),
        Span::styled(format!("   ↩ {}", s.replies_count), th.dim()),
    ];
    lines.push(truncate_line(Line::from(stats), width));
    lines
}

/// The content column of a list row, right of the marker, `indent` cells
/// further in.
fn content_rect(area: Rect, indent: u16) -> Rect {
    let left = (MARK_W + 1 + indent).min(area.width);
    Rect {
        x: area.x + left,
        width: area.width.saturating_sub(left),
        ..area
    }
}

fn draw_marker(frame: &mut Frame, area: Rect, height: u16, selected: bool, th: &Theme) {
    terminal_kit::chrome::post(frame, area, height, selected, th);
}

/// An item of a list of statuses: a timeline's status, or a thread's row,
/// drawn in by its depth.
trait StatusRow {
    fn status(&self) -> &Status;
    fn indent(&self) -> u16 {
        0
    }
    fn focus(&self) -> bool {
        false
    }
}

impl StatusRow for Status {
    fn status(&self) -> &Status {
        self
    }
}

impl StatusRow for Row {
    fn status(&self) -> &Status {
        &self.status
    }
    fn indent(&self) -> u16 {
        self.depth as u16 * INDENT
    }
    fn focus(&self) -> bool {
        self.focus
    }
}

fn post_model(
    item: &Status,
    width: u16,
    cell: Option<(u16, u16)>,
    ctx: &Ctx,
) -> terminal_kit::post::Post {
    let mut emoji = Vec::new();
    let mut lines = status_lines_nested(item, width, ctx, 0, cell.is_some(), &mut emoji);
    if item.hidden() {
        // Hidden statuses have only a placeholder, without a header or counts.
        return terminal_kit::post::Post {
            body: lines,
            ..Default::default()
        };
    }
    let stats = lines.pop();
    let context = if item.reblog.is_some() {
        vec![lines.remove(0)]
    } else {
        vec![]
    };
    let header = lines.remove(0);
    let shown = item.shown();
    let files = browse::files(shown);
    terminal_kit::post::Post {
        warning: shown
            .warning()
            .is_some()
            .then(|| terminal_kit::post::Warning {
                label: warning_label(shown),
                revealed: ctx.opened.contains(&shown.id),
                hidden: lines.last().map(ToString::to_string).unwrap_or_default(),
            }),
        author: Some(terminal_kit::post::Author {
            name: header
                .spans
                .first()
                .map(|s| s.content.to_string())
                .unwrap_or_default(),
            handle: acct(&shown.account),
            timestamp: format_time(&shown.created_at),
            badges: header.spans.iter().skip(3).cloned().collect(),
        }),
        counts: vec![
            terminal_kit::post::Count {
                symbol: if shown.favourited == Some(true) {
                    "★"
                } else {
                    "☆"
                }
                .into(),
                value: Some(shown.favourites_count),
                style: if shown.favourited == Some(true) {
                    ctx.t.like()
                } else {
                    ctx.t.dim()
                },
            },
            terminal_kit::post::Count {
                symbol: "⟳".into(),
                value: Some(shown.reblogs_count),
                style: if shown.reblogged == Some(true) {
                    ctx.t.repost()
                } else {
                    ctx.t.dim()
                },
            },
            terminal_kit::post::Count {
                symbol: "↩".into(),
                value: Some(shown.replies_count),
                style: ctx.t.dim(),
            },
        ],
        context,
        header,
        body: lines,
        stats,
        emoji,
        files,
        video: status_video(shown).map(str::to_string),
        avatar: (!shown.account.avatar.is_empty()).then(|| shown.account.avatar.clone().into()),
        ..Default::default()
    }
}

fn draw_statuses<T: StatusRow + Keyed>(
    frame: &mut Frame,
    area: Rect,
    list: &mut List<T>,
    empty: &str,
    ctx: &Ctx,
    images: &mut Images,
) {
    let th = &ctx.t;
    if !list.loaded && list.items.is_empty() {
        frame.render_widget(
            Paragraph::new(format!(" {}", t("loading…"))).style(th.dim()),
            area,
        );
        return;
    }
    if list.items.is_empty() {
        empty_message(frame, area, list, empty, th);
        return;
    }
    let mut state = terminal_kit::post::ListState::new(list.selected, list.offset);
    terminal_kit::post::draw_list(
        frame,
        area,
        list.items.len(),
        &mut state,
        images,
        th,
        |i| list.items[i].indent() / 2,
        |i, width, cell| {
            let item = &list.items[i];
            let mut model = post_model(item.status(), width, cell, ctx);
            model.depth = item.indent() / 2;
            model.focus = item.focus();
            model
        },
    );
    list.offset = state.offset;
    if let Some(e) = &list.error {
        let r = Rect {
            y: area.bottom().saturating_sub(1),
            height: 1,
            ..area
        };
        frame.render_widget(Clear, r);
        frame.render_widget(
            Line::styled(format!(" {e}  {}", t("(R to retry)")), th.error()),
            r,
        );
    }
}

fn draw_thread(
    frame: &mut Frame,
    area: Rect,
    rows: &mut List<Row>,
    ctx: &Ctx,
    images: &mut Images,
) {
    let body = area;
    draw_statuses(
        frame,
        body,
        rows,
        n!("No posts yet. Press R to refresh."),
        ctx,
        images,
    );
}

/// What a notification says happened.
fn happened(n: &Notification) -> String {
    let what = match n.kind.as_str() {
        "mention" => n!("mentioned you"),
        "status" => n!("posted"),
        "reblog" => n!("boosted your post"),
        "follow" => n!("followed you"),
        "follow_request" => n!("asked to follow you"),
        "favourite" => n!("favourited your post"),
        "poll" => n!("a poll has ended"),
        "update" => n!("edited a post"),
        "quote" => n!("quoted your post"),
        "admin.sign_up" => n!("signed up"),
        "admin.report" => n!("filed a report"),
        other => return format!("({other})"),
    };
    t(what).to_string()
}

/// A notification's two lines.
fn notification_lines(
    n: &Notification,
    width: u16,
    ctx: &Ctx,
    pictures: bool,
    urls: &mut Vec<String>,
) -> Vec<Line<'static>> {
    let th = &ctx.t;
    let width = usize::from(width.max(1));
    let mut head = Vec::new();
    if let Some(a) = &n.account {
        head.push(Span::styled(
            emoji_text(&display_name(a), &a.emojis, pictures, urls),
            Style::new().bold(),
        ));
        head.push(Span::styled(format!(" {}", acct(a)), th.dim()));
        head.push(Span::raw(" "));
    }
    head.push(Span::raw(happened(n)));
    head.push(Span::styled(
        format!(" · {}", format_time(&n.created_at)),
        th.dim(),
    ));
    let second = match &n.status {
        Some(s) => {
            let s = s.shown();
            let line = truncate(
                &emoji_text(
                    &first_line(s, ctx.opened.contains(&s.id)),
                    &s.emojis,
                    pictures,
                    urls,
                ),
                width,
            );
            // A mention is the post itself; a favourite or a boost is about
            // your own, drawn dim.
            if matches!(n.kind.as_str(), "mention" | "status" | "quote") {
                Line::from(line)
            } else {
                Line::styled(line, th.dim())
            }
        }
        None => Line::default(),
    };
    vec![truncate_line(Line::from(head), width), second]
}

fn draw_notifications(
    frame: &mut Frame,
    area: Rect,
    list: &mut List<Notification>,
    ctx: &Ctx,
    images: &mut Images,
) {
    let th = &ctx.t;
    if !list.loaded {
        frame.render_widget(
            Paragraph::new(format!(" {}", t("loading…"))).style(th.dim()),
            area,
        );
        return;
    }
    if list.items.is_empty() {
        empty_message(frame, area, list, n!("No notifications yet."), th);
        return;
    }
    let mut state = terminal_kit::post::ListState::new(list.selected, list.offset);
    terminal_kit::post::draw_list(
        frame,
        area,
        list.items.len(),
        &mut state,
        images,
        th,
        |_| 0,
        |i, width, cell| {
            let item = &list.items[i];
            let mut emoji = Vec::new();
            let mut lines = notification_lines(item, width, ctx, cell.is_some(), &mut emoji);
            terminal_kit::post::Post {
                header: lines.remove(0),
                body: lines,
                emoji,
                avatar: item
                    .account
                    .as_ref()
                    .filter(|a| !a.avatar.is_empty())
                    .map(|a| a.avatar.clone().into()),
                ..Default::default()
            }
        },
    );
    list.offset = state.offset;
}

/// A box of `w` x `h` centered in `area`, cleared, as bsky's.
fn popup(frame: &mut Frame, area: Rect, w: u16, h: u16, title: &str, th: &Theme) -> Rect {
    let r = terminal_kit::view::centered_rect(area, w, h);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {title} "))
        .border_style(th.accent())
        .style(th.base());
    terminal_kit::view::draw_panel(frame, r, block, None)
}

/// A list to choose from, in a box, the selection on screen.
fn draw_choices(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    rows: &[String],
    selected: usize,
    th: &Theme,
) {
    let h = (rows.len() as u16 + 2)
        .min(area.height.saturating_sub(2))
        .max(3);
    let inner = popup(frame, area, LIST_W, h, title, th);
    let shown = usize::from(inner.height.max(1));
    let first = terminal_kit::view::first_visible(selected, inner.height);
    terminal_kit::mouse::rows(inner, first, rows.len(), selected);
    let lines: Vec<Line> = rows
        .iter()
        .enumerate()
        .skip(first)
        .take(shown)
        .map(|(i, r)| {
            let text = truncate(&format!(" {r}"), usize::from(inner.width));
            if i == selected {
                Line::styled(text, th.selected())
            } else {
                Line::raw(text)
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_help(frame: &mut Frame, area: Rect, scroll: &mut u16, images: &Images, th: &Theme) {
    terminal_kit::help::draw(
        frame,
        area,
        scroll,
        keys::help(),
        &images.description(crate::i18n::current()),
        terminal_kit::help::Labels {
            lang: crate::i18n::current(),
            title: t("Keys"),
            close: t("esc/q/? close"),
            more: t("j/pgdn more"),
        },
        th,
    );
}

fn draw_compose(
    frame: &mut Frame,
    area: Rect,
    c: &Compose,
    (count, max): (usize, usize),
    th: &Theme,
) {
    let mut context = Vec::new();
    if let Some((_, to)) = &c.reply {
        context.push(Line::raw(tf("replying to {}", &[to])));
    }
    if c.quote.is_some() {
        context.push(Line::raw(t("Quote post")));
    }
    if let Some(policy) = &c.quote_policy {
        let label = match policy.as_str() {
            "public" => t("anyone"),
            "followers" => t("followers only"),
            _ => t("only me"),
        };
        context.push(Line::raw(tf("Quote approval: {}", &[label])));
    }
    let typing = c.sending.is_none() && c.browser.is_none();
    let regions = terminal_kit::composer::draw(
        frame,
        area,
        terminal_kit::composer::Composer {
            title: if c.reply.is_some() {
                t("Reply")
            } else {
                t("New post")
            },
            context,
            warning: c.warning.as_ref(),
            input: &c.text,
            text_focus: typing && c.focus == Field::Text,
            warning_focus: typing && c.focus == Field::Warning,
            attachment_rows: (c.media.len() as u16).saturating_mul(2),
        },
        th,
    );
    let names: Vec<_> = c
        .media
        .iter()
        .map(|m| m.path.display().to_string())
        .collect();
    terminal_kit::composer::alt_fields(
        frame,
        regions.attachments,
        c.media.iter().enumerate().map(|(i, m)| {
            (
                names[i].as_str(),
                &m.alt,
                typing && c.focus == Field::Alt(i),
            )
        }),
        t("Alt"),
        th,
    );
    let count_style = if count > max { th.error() } else { th.dim() };
    let mut foot = vec![
        Span::styled(format!("{count}/{max}"), count_style),
        Span::styled(
            format!(" · {}", t(visibility_label(c.visibility))),
            th.dim(),
        ),
    ];
    if c.sending.is_some() {
        foot.push(Span::styled(format!(" · {}", t("posting…")), th.ok()));
    }
    frame.render_widget(Line::from(foot), regions.footer);
}

fn draw_report(frame: &mut Frame, area: Rect, report: &crate::tui::app::Report, th: &Theme) {
    let inner = popup(
        frame,
        area,
        72,
        area.height.saturating_sub(4).min(14),
        t("Report"),
        th,
    );
    let target = match &report.status {
        Some(id) => format!("{} · {id}", report.shown),
        None => report.shown.clone(),
    };
    let [head, comment, foot] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    frame.render_widget(wrapped(&target, head.width), head);
    let layout = report.comment.layout(usize::from(comment.width.max(1)));
    let skip = (layout.cursor.0 + 1).saturating_sub(usize::from(comment.height));
    frame.render_widget(
        Paragraph::new(
            layout
                .lines
                .into_iter()
                .skip(skip)
                .map(Line::from)
                .collect::<Vec<_>>(),
        ),
        comment,
    );
    let hint = if report.sending.is_some() {
        t("sending report…")
    } else if report.confirming {
        t("y confirms; any other key cancels")
    } else {
        t("tab comment · enter confirm · esc close")
    };
    frame.render_widget(wrapped(hint, foot.width).style(th.accent()), foot);
    if report.writing && !report.confirming && report.sending.is_none() && comment.height > 0 {
        frame.set_cursor_position((
            comment.x + (layout.cursor.1 as u16).min(comment.width.saturating_sub(1)),
            comment.y + (layout.cursor.0 - skip) as u16,
        ));
    }
}

#[cfg(test)]
mod tests;

fn view_position(app: &App) -> String {
    let pos = terminal_kit::chrome::position;
    if let Some(thread) = app.threads.last() {
        return pos(t("Thread"), thread.rows.selected, thread.rows.items.len());
    }
    if app.search_results() {
        let (selected, len) = if app.search.result_accounts {
            (app.search.users.selected, app.search.users.items.len())
        } else {
            (app.search.posts.selected, app.search.posts.items.len())
        };
        return pos(t("Search"), selected, len);
    }
    let (selected, len) = if app.in_deck() {
        app.deck
            .columns
            .get(app.deck.focus)
            .map(|c| {
                if c.source == crate::tui::columns::Source::Notifications {
                    (c.notifications.selected, c.notifications.items.len())
                } else {
                    (c.posts.selected, c.posts.items.len())
                }
            })
            .unwrap_or_default()
    } else {
        match app.tab {
            Tab::Home | Tab::Local | Tab::Federated => {
                let l = app.timeline(match app.tab {
                    Tab::Home => crate::cli::TimelineKind::Home,
                    Tab::Local => crate::cli::TimelineKind::Local,
                    _ => crate::cli::TimelineKind::Public,
                });
                (l.selected, l.items.len())
            }
            Tab::Notifications => (app.notifications.selected, app.notifications.items.len()),
            Tab::Profile => (app.profile.posts.selected, app.profile.posts.items.len()),
            Tab::Chat => (
                app.chat.conversations.selected,
                app.chat.conversations.items.len(),
            ),
        }
    };
    pos(t(app.tab.title()), selected, len)
}

fn status_video(status: &Status) -> Option<&str> {
    status
        .media_attachments
        .iter()
        .find(|f| matches!(f.kind.as_str(), "video" | "gifv"))
        .and_then(|f| f.source())
}
