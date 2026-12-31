//! The composer, its attachments, the file browser, and the reaction
//! picker, drawn as bsky draws its composer and browser.

pub(super) use terminal_kit::view::draw_multi_input;
pub(super) use terminal_kit::view::draw_single_input;

use super::{
    Constraint, Frame, Images, Layout, Line, Paragraph, Rect, Span, Theme, first_shown, i18n, n,
    popup, truncate, truncate_line,
};
use crate::tui::app::Compose;

/// Size of a picture's thumbnail in the composer, in cells, as bsky's.
const THUMB: (u16, u16) = (14, 5);

pub(super) fn draw_compose(
    frame: &mut Frame,
    area: Rect,
    c: &Compose,
    images: &mut Images,
    t: &Theme,
) {
    let (title, target) = match (&c.reply, &c.quote) {
        (Some(r), _) => (i18n::tf("Reply to {}", &[&r.who]), Some(r)),
        (None, Some(q)) => (i18n::tf("Quote {}", &[&q.who]), Some(q)),
        (None, None) => (i18n::t("New note").to_string(), None),
    };
    let n = c.media.len() as u16;
    let recipients = u16::from(c.visibility == crate::cli::Visibility::Specified);
    let typing = !c.sending && c.browser.is_none();
    let regions = terminal_kit::composer::draw(
        frame,
        area,
        terminal_kit::composer::Composer {
            title: &title,
            context: target
                .map(|tg| {
                    Line::raw(format!(
                        "{} {}: {}",
                        if c.reply.is_some() { "↩" } else { "❝" },
                        tg.who,
                        tg.excerpt
                    ))
                })
                .into_iter()
                .collect(),
            warning: c.cw.as_ref(),
            input: &c.input,
            text_focus: typing && c.focus == 0,
            warning_focus: typing && c.cw_focused(),
            attachment_rows: (if n > 0 { THUMB.1 + n } else { 0 }) + recipients,
        },
        t,
    );
    let mut pics = regions.attachments;
    if recipients > 0 && pics.height > 0 {
        let row = Rect { height: 1, ..pics };
        frame.render_widget(Paragraph::new(" To: ").style(t.dim()), row);
        draw_single_input(
            frame,
            Rect {
                x: row.x + 5.min(row.width),
                width: row.width.saturating_sub(5),
                ..row
            },
            &c.recipients,
            typing && c.focus == 1 + usize::from(c.cw.is_some()),
        );
        pics.y += 1;
        pics.height -= 1;
    }
    let foot = regions.footer;
    if n > 0 {
        draw_attachments(frame, pics, c, images, typing, t);
    }
    let count = c.input.text().trim().chars().count();
    let action = if c.sending {
        i18n::t("posting…").to_string()
    } else {
        let who = match c.visibility {
            crate::cli::Visibility::Public => i18n::t("public"),
            crate::cli::Visibility::Home => i18n::t("home"),
            crate::cli::Visibility::Followers => i18n::t("followers"),
            crate::cli::Visibility::Specified => i18n::t("specified"),
        };
        format!(
            "{}  ·  {who}",
            i18n::tf("{} characters", &[&count.to_string()])
        )
    };
    frame.render_widget(
        truncate_line(
            Line::from(vec![Span::styled(format!(" {action}"), t.dim())]),
            usize::from(foot.width),
        ),
        foot,
    );
}

/// The composer's files: thumbnails in a row, then each one's number,
/// file name, and alt text.
fn draw_attachments(
    frame: &mut Frame,
    area: Rect,
    c: &Compose,
    images: &mut Images,
    typing: bool,
    t: &Theme,
) {
    use terminal_kit::composer::{Attachment, Preview};
    let items: Vec<_> = c
        .media
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let detail = String::new();
            let preview = if a.is_video() {
                Preview::Video(vec![Line::raw("▶ video")])
            } else {
                Preview::Image(&a.path)
            };
            Attachment {
                name: a
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                detail,
                alt: &a.alt,
                focused: typing && c.focused_media() == Some(i),
                preview,
            }
        })
        .collect();
    terminal_kit::composer::attachments(
        frame,
        area,
        &items,
        c.browser.is_none(),
        (i18n::t("alt:"), i18n::t("(none; tab to describe it)")),
        |n| i18n::tf("and {} more", &[&n.to_string()]),
        images,
        t,
    );
}

/// The reactions `e` offers: what is typed, then the choices, each with
/// its picture when it is a custom emoji the server has.
#[expect(
    clippy::too_many_arguments,
    reason = "the picker reads the choices, the typing and the server's emoji, and draws pictures"
)]
pub(super) fn draw_reactions(
    frame: &mut Frame,
    area: Rect,
    choices: &[String],
    selected: usize,
    query: &str,
    emojis: &std::collections::HashMap<String, String>,
    images: &mut Images,
    t: &Theme,
) {
    let rows = choices.len().clamp(1, 12) as u16;
    let inner = popup(frame, area, 50, rows + 4, n!("React"), t);
    let [search, list, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    let typed = if query.is_empty() {
        Line::styled(
            format!(" {}", i18n::t("type to search the server's emoji")),
            t.dim(),
        )
    } else {
        Line::from(vec![
            Span::styled(format!(" {} ", i18n::t("search:")), t.accent().bold()),
            Span::raw(format!("{query}▏")),
        ])
    };
    frame.render_widget(typed, search);
    if choices.is_empty() {
        frame.render_widget(
            Paragraph::new(format!(" {}", i18n::t("no emoji has that name"))).style(t.dim()),
            list,
        );
    }
    for (row, (i, c)) in choices
        .iter()
        .enumerate()
        .skip(first_shown(selected, list.height))
        .take(usize::from(list.height))
        .enumerate()
    {
        let y = list.y + row as u16;
        let marker = if i == selected { "▶ " } else { "  " };
        let style = if i == selected {
            t.base().bold()
        } else {
            t.base()
        };
        frame.render_widget(
            Line::from(vec![
                Span::styled(marker, t.accent().bold()),
                Span::raw("   "),
                Span::styled(
                    truncate(c, usize::from(list.width.saturating_sub(6))),
                    style,
                ),
            ]),
            Rect {
                y,
                height: 1,
                ..list
            },
        );
        let name = c.trim_matches(':');
        if let Some(url) = emojis.get(name) {
            images.draw(
                frame,
                Rect {
                    x: list.x + 2,
                    y,
                    width: 2,
                    height: 1,
                },
                url,
            );
        }
    }
    frame.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(
                format!(
                    " {}",
                    i18n::t("↑ ↓ choose  enter react  1-9 0 default ones  esc close")
                ),
                t.dim(),
            ),
        ]),
        foot,
    );
}
