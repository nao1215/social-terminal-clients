//! Shared full-screen chrome. Geometry is expressed in terminal cells.
use crate::{
    text::{cells, truncate},
    theme::Theme,
    view::truncate_line,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

// Mix indexed colors in RGB too, then return to the terminal's color depth.
fn rgb(color: Color) -> Option<(u8, u8, u8)> {
    match color {
        Color::Rgb(r, g, b) => Some((r, g, b)),
        Color::Indexed(n @ 16..=231) => {
            let n = n - 16;
            let channel = |v| if v == 0 { 0 } else { 55 + v * 40 };
            Some((channel(n / 36), channel(n / 6 % 6), channel(n % 6)))
        }
        Color::Indexed(n @ 232..=255) => {
            Some((8 + (n - 232) * 10, 8 + (n - 232) * 10, 8 + (n - 232) * 10))
        }
        _ => None,
    }
}

/// A subtle accent wash, derived from the theme at its effective color depth.
/// Unknown terminal backgrounds and NO_COLOR keep the terminal's background.
pub fn surface(t: &Theme, percent: u16) -> Color {
    if t.mono {
        return Color::Reset;
    }
    blend(t, t.bg, t.accent, percent).unwrap_or(t.bg)
}

/// `percent` of the way from `from` to `to`, back at the theme's color depth.
/// None when either color is the terminal's own (unknown) color.
fn blend(t: &Theme, from: Color, to: Color, percent: u16) -> Option<Color> {
    let ((r, g, b), (tr, tg, tb)) = (rgb(from)?, rgb(to)?);
    let percent = percent.min(100);
    let mix =
        |a: u8, b: u8| ((u16::from(a) * (100 - percent) + u16::from(b) * percent) / 100) as u8;
    let color = Color::Rgb(mix(r, tr), mix(g, tg), mix(b, tb));
    Some(if matches!(t.bg, Color::Indexed(_)) {
        Theme { bg: color, ..*t }
            .for_depth(crate::theme::ColorDepth::Ansi256)
            .bg
    } else {
        color
    })
}

/// Smallest terminal, in cells, whose main view is framed. Narrower, the two
/// border columns cost a post's text a visible share of each line; shorter,
/// the two border rows leave too little room for one post and its pictures.
/// Below either bound the frame gives way to the plain rule under the header.
pub(crate) const PANEL_MIN: (u16, u16) = (50, 12);

/// Whether a terminal of `screen` cells frames its main view.
pub(crate) fn framed(screen: Rect) -> bool {
    screen.width >= PANEL_MIN.0 && screen.height >= PANEL_MIN.1
}

/// The frame's line: halfway from the background to the secondary text,
/// then a third of the way on to the accent, so it carries the theme's color
/// without competing with the posts. Monochrome dims it.
pub(crate) fn border(t: &Theme) -> Style {
    if t.mono {
        return Style::new().add_modifier(ratatui::style::Modifier::DIM);
    }
    let line = blend(t, t.bg, t.dim_color(), 50)
        .and_then(|line| blend(t, line, t.accent, 35))
        .unwrap_or(t.dim);
    Style::new().fg(line)
}

/// Frame the main view, titled with the view's name, and return the cells
/// inside the frame. `rule_row` is the row under the header and `body` the
/// rows down to the status bar; the frame's top edge takes the rule's place.
/// Posts that arrived and are not shown yet, `new_posts` as for
/// [`new_posts`], are announced in a pill at the right end of the top edge,
/// worded by `template`; clicking it loads them.
///
/// On a terminal narrower than 50 columns or shorter than 12 rows the rule is
/// drawn instead and `body` is returned unchanged, so a small screen keeps
/// all of its rows; [`new_posts`] and [`status`] then show the arrivals and
/// the view's name.
pub fn panel(
    frame: &mut Frame,
    rule_row: Rect,
    body: Rect,
    title: &str,
    new_posts: (usize, bool),
    template: &str,
    t: &Theme,
) -> Rect {
    if !framed(frame.area()) {
        rule(frame, rule_row, t);
        return body;
    }
    let area = rule_row.union(body);
    // The pill keeps a cell of line before the corner, and gives up the
    // edge to the title when the two cannot share it.
    let arrivals = arrivals(new_posts, template);
    let pill_w = cells(&arrivals);
    let pill_w = if pill_w + 14 <= usize::from(area.width) {
        pill_w
    } else {
        0
    };
    // The title starts a cell of line in, so "╭─ Search ─" never reads as a
    // box titled "Search" (the search box's own top edge). Two corners, that
    // cell, a cell of line after the title and its two spaces.
    let room = usize::from(area.width.saturating_sub(6)).saturating_sub(if pill_w > 0 {
        pill_w + 1
    } else {
        0
    });
    let title = truncate(&crate::text::drawable(title), room);
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border(t))
        .title(Line::from(vec![
            Span::styled("─", border(t)),
            Span::styled(format!(" {title} "), t.accent().bold()),
        ]));
    if pill_w > 0 {
        block = block.title(
            Line::from(vec![
                Span::styled(arrivals, pill(t)),
                Span::styled("─", border(t)),
            ])
            .right_aligned(),
        );
        crate::mouse::record(
            Rect::new(area.right() - 2 - pill_w as u16, area.y, pill_w as u16, 1),
            crate::mouse::Target::NewPosts,
        );
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

/// " 3 new " for three posts waiting, " 3+ new " when more may follow, and
/// nothing when none are.
fn arrivals(count: (usize, bool), template: &str) -> String {
    if count.0 == 0 {
        return String::new();
    }
    let number = format!("{}{}", count.0, if count.1 { "+" } else { "" });
    format!(" {} ", template.replace("{}", &number))
}

/// The selected post's background: a light wash of the accent, strong
/// enough to tell apart at the theme's color depth and weak enough that the
/// text and secondary text on it stay readable. None for monochrome and for
/// the terminal's own palette, whose background is not known.
pub(crate) fn selection(t: &Theme) -> Option<Color> {
    if t.mono {
        return None;
    }
    let (bg, fg, dim) = (rgb(t.bg)?, rgb(t.fg)?, rgb(t.dim_color())?);
    // About an eighth of the accent; a palette whose text barely clears its
    // background gets less, and a 256-color terminal may need more before
    // the wash leaves the background's palette entry.
    [13, 12, 11, 10, 9, 8, 14, 16, 18, 20, 22, 24, 26, 28, 30]
        .into_iter()
        .find_map(|percent| {
            let color = blend(t, t.bg, t.accent, percent)?;
            let tint = rgb(color)?;
            (tint != bg && readable_on(tint, bg, fg, dim)).then_some(color)
        })
}

/// Whether the text and secondary text keep their contrast on `tint`: 4.5:1
/// and 3.5:1, or nine and eight and a half tenths of what they have on the
/// background when a palette starts below that.
pub(crate) fn readable_on(
    tint: (u8, u8, u8),
    bg: (u8, u8, u8),
    fg: (u8, u8, u8),
    dim: (u8, u8, u8),
) -> bool {
    contrast(fg, tint) >= (contrast(fg, bg) * 0.9).min(4.5)
        && contrast(dim, tint) >= (contrast(dim, bg) * 0.85).min(3.5)
}

/// The display name, the handle and the time of a post's author row: three
/// steps down from the text color to the secondary color, so the eye finds
/// the name first. Without known colors the handle and time share the
/// secondary color; monochrome dims only the time.
pub(crate) fn author_styles(t: &Theme) -> (Style, Style, Style) {
    let name = Style::new().add_modifier(ratatui::style::Modifier::BOLD);
    if t.mono {
        return (name, Style::new(), t.dim());
    }
    let handle = blend(t, t.dim_color(), t.fg, 45).map_or(t.dim(), |c| Style::new().fg(c));
    (name.fg(t.fg), handle, t.dim())
}

fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// Some light themes have a yellow/orange accent. Their background makes
// poor lettering on that accent; adjust the theme's foreground for contrast.
fn pill_text(t: &Theme) -> Color {
    let (Some(bg), Some(accent), Some(fg)) = (rgb(t.bg), rgb(t.accent), rgb(t.fg)) else {
        return t.bg;
    };
    if contrast(bg, accent) >= 4.5 {
        return t.bg;
    }
    let mut text = if contrast(fg, accent) > contrast(bg, accent) {
        fg
    } else {
        bg
    };
    for _ in 0..16 {
        if contrast(text, accent) >= 4.5 {
            break;
        }
        let adjust = |v: u8| {
            if luminance(accent) > 0.179 {
                v / 2
            } else {
                v + (255 - v).div_ceil(2)
            }
        };
        text = (adjust(text.0), adjust(text.1), adjust(text.2));
    }
    let color = Color::Rgb(text.0, text.1, text.2);
    if matches!(t.bg, Color::Indexed(_)) {
        Theme { fg: color, ..*t }
            .for_depth(crate::theme::ColorDepth::Ansi256)
            .fg
    } else {
        color
    }
}

/// Filled accent segment. Reverse video is reserved for monochrome focus.
pub fn pill(t: &Theme) -> Style {
    if t.mono || t.bg == Color::Reset {
        t.selected()
    } else {
        Style::new().fg(pill_text(t)).bg(t.accent).bold()
    }
}

/// Announce arrivals at the right end of the header without changing list
/// geometry. Returns the rest of the row, so the header's account label is
/// drawn beside the pill instead of under it. A framed main view announces
/// them on its own top edge (see [`panel`]), so there this draws nothing.
pub fn new_posts(
    frame: &mut Frame,
    area: Rect,
    count: (usize, bool),
    template: &str,
    t: &Theme,
) -> Rect {
    if count.0 == 0 || area.is_empty() || framed(frame.area()) {
        return area;
    }
    let label = arrivals(count, template);
    let width = cells(&label).min(usize::from(area.width)) as u16;
    crate::mouse::record(
        Rect::new(area.right() - width, area.y, width, 1),
        crate::mouse::Target::NewPosts,
    );
    frame.render_widget(
        Paragraph::new(truncate(&label, usize::from(width))).style(pill(t)),
        Rect::new(area.right() - width, area.y, width, 1),
    );
    Rect {
        width: area.width.saturating_sub(width + 1),
        ..area
    }
}

/// Thin separator, clipped to the supplied row.
pub fn rule(frame: &mut Frame, area: Rect, t: &Theme) {
    if area.is_empty() {
        return;
    }
    frame.render_widget(
        Paragraph::new("─".repeat(usize::from(area.width))).style(t.dim()),
        Rect { height: 1, ..area },
    );
}

/// Build an active tab's breadcrumb. A pushed child extends its label;
/// a view opened from another tab supplies its parent and current title.
pub fn tab(
    label: String,
    active: bool,
    child: Option<&str>,
    route: Option<(&str, &str)>,
) -> (String, bool) {
    let label = match (active, child, route) {
        (true, Some(child), _) => format!("{} › {child} ", label.trim_end()),
        (true, None, Some((parent, current))) => format!(" {parent} › {current} "),
        _ => label,
    };
    (label, active)
}

/// Header with client badge, tab blocks and a right-aligned account.
/// Callers include any breadcrumb in the active tab label. The active tab
/// survives narrow terminals; account text is clipped at grapheme boundaries.
pub fn header(
    frame: &mut Frame,
    area: Rect,
    client: &str,
    tabs: Vec<(String, bool)>,
    account: &str,
    t: &Theme,
) {
    if area.is_empty() {
        return;
    }
    let badge = format!(" {client} ");
    let badge_w = cells(&badge).min(usize::from(area.width));
    let available = usize::from(area.width).saturating_sub(badge_w + 1);
    let total: usize = tabs.iter().map(|(label, _)| cells(label) + 1).sum();
    let account_room = if total + 8 <= available {
        available.saturating_sub(total + 1)
    } else {
        available / 3
    };
    let account_w = cells(account).min(account_room);
    let tab_w = available.saturating_sub(account_w + usize::from(account_w > 0));
    // The badge names the client in the accent on a deeper wash, so the
    // only filled pill on the row is the tab being shown.
    let mut spans = vec![Span::styled(badge, chip(t)), Span::raw(" ")];
    let compact = total > tab_w;
    let mut labels = Vec::new();
    let mut tab_x = badge_w + 1;
    for (index, (label, active)) in tabs.into_iter().enumerate() {
        if compact && !active {
            continue;
        }
        let width = cells(&label).min((badge_w + 1 + tab_w).saturating_sub(tab_x));
        crate::mouse::record(
            Rect::new(area.x.saturating_add(tab_x as u16), area.y, width as u16, 1),
            crate::mouse::Target::Tab(index),
        );
        tab_x += cells(&label) + 1;
        labels.push(Span::styled(label, if active { pill(t) } else { t.dim() }));
        labels.push(Span::raw(" "));
    }
    spans.extend(truncate_line(Line::from(labels), tab_w).spans);
    let used: usize = spans.iter().map(|s| cells(&s.content)).sum();
    if account_w > 0 {
        spans.push(Span::raw(
            " ".repeat(usize::from(area.width).saturating_sub(used + account_w)),
        ));
        spans.push(Span::styled(truncate(account, account_w), t.dim()));
    }
    frame.render_widget(
        Paragraph::new(truncate_line(Line::from(spans), usize::from(area.width)))
            .style(t.base().bg(surface(t, 6))),
        area,
    );
}

/// Paint the selection before text and graphics, and use the item's trailing
/// blank row for its separator. A clipped item gets no false bottom separator.
/// Image widgets drawn afterwards retain their cells, sizes and skip flags.
pub fn post(frame: &mut Frame, area: Rect, height: u16, selected: bool, t: &Theme) {
    if area.is_empty() {
        return;
    }
    let h = height.saturating_sub(1).min(area.height);
    if selected {
        let content = Rect { height: h, ..area };
        // The tint only sets the background: text and pictures drawn
        // afterwards keep their own symbols and colors on it.
        if let Some(tint) = selection(t) {
            frame.render_widget(Block::new().style(Style::new().bg(tint)), content);
        }
        frame.render_widget(
            Paragraph::new(vec![Line::raw("▌"); usize::from(h)]).style(t.accent()),
            Rect {
                width: 1,
                ..content
            },
        );
    }
    // Posts are parted in the frame's color, quieter than the header rule.
    if height <= area.height && height > 0 {
        frame.render_widget(
            Paragraph::new("─".repeat(usize::from(area.width))).style(border(t)),
            Rect::new(area.x, area.y + height - 1, area.width, 1),
        );
    }
}

/// View name and one-based selected position, with 0/0 for empty lists.
pub fn position(view: &str, selected: usize, len: usize) -> String {
    format!(
        "{view} {}/{}",
        if len == 0 {
            0
        } else {
            selected.min(len - 1) + 1
        },
        len
    )
}

/// Bottom bar: the view's name, colored key hints or transient message,
/// activity. A framed main view carries its name on the frame, so there the
/// bar starts with the hints.
/// Hints are in descending priority; whole hints are dropped from the end.
/// Help always survives when the row can fit it. Only messages are truncated.
pub fn status(
    frame: &mut Frame,
    area: Rect,
    view: &str,
    hints: &[(&str, &str)],
    message: Option<Span<'_>>,
    right: &str,
    t: &Theme,
) {
    if area.is_empty() {
        return;
    }
    let width = usize::from(area.width);
    // A missing activity segment occupies no cells. Help is reserved before
    // view/activity/message so even a narrow bar retains the way to find keys.
    let right = if right.trim().is_empty() {
        String::new()
    } else {
        format!(" {} ", right.trim())
    };
    let help = hints
        .iter()
        .find(|(key, _)| *key == "?")
        .copied()
        .unwrap_or(("?", "help"));
    let help_width = cells(help.0) + cells(help.1) + 1;
    let reserved = (help_width + 1).min(width);
    let rw = cells(&right)
        .min(width / 3)
        .min(width.saturating_sub(reserved));
    // A bar without a view name (the hints inside a popup) draws no pill,
    // and neither does one under a frame, whose top edge names the view.
    let mut left = Vec::new();
    if !view.trim().is_empty() && !framed(frame.area()) {
        left.push(Span::styled(format!(" {} ", view.trim()), pill(t)));
    }
    let lw = left
        .iter()
        .map(|s| cells(&s.content))
        .sum::<usize>()
        .min(width.saturating_sub(rw + reserved))
        .min(width / 3);
    let middle = width.saturating_sub(lw + rw);
    frame.render_widget(Block::new().style(t.base().bg(surface(t, 6))), area);
    frame.render_widget(
        Paragraph::new(truncate_line(Line::from(left), lw)),
        Rect {
            width: lw as u16,
            ..area
        },
    );
    let mut spans = vec![Span::raw(" ")];
    let mut available = middle.saturating_sub(1 + help_width);
    if let Some(message) = message {
        // Leave room for useful keys; transient messages yield to help too.
        let message_width = (cells(&message.content) + 2).min(available);
        if message_width > 2 {
            spans.push(Span::styled(
                status_message(&message.content, message_width - 2),
                message.style,
            ));
            spans.push(Span::raw("  "));
            available -= message_width;
        }
    }
    // Callers provide descending priority. Localized sentence hints are
    // split at their explicit separators, never within a key description.
    let ordered = hints
        .iter()
        .flat_map(|&(key, word)| {
            if key.is_empty() {
                word.split(" · ")
                    .map(|s| s.split_once(' ').unwrap_or((s, "")))
                    .collect::<Vec<_>>()
            } else {
                vec![(key, word)]
            }
        })
        .filter(|(key, _)| *key != "?");
    for (key, word) in ordered {
        let needed = cells(key) + cells(word) + 3;
        if needed > available {
            break;
        }
        spans.push(Span::styled(key.to_owned(), t.accent().bold()));
        spans.push(Span::styled(format!(" {word}  "), t.dim()));
        available -= needed;
    }
    if help_width < middle {
        spans.push(Span::styled(help.0, t.accent().bold()));
        spans.push(Span::styled(format!(" {}", help.1), t.dim()));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)),
        Rect::new(area.x + lw as u16, area.y, middle as u16, 1),
    );
    frame.render_widget(
        Paragraph::new(truncate(&right, rw)).style(t.base().bg(surface(t, 18))),
        Rect::new(area.right() - rw as u16, area.y, rw as u16, 1),
    );
}

/// The client's badge: the accent on a deeper wash of it, apart from the
/// pill of the tab shown.
fn chip(t: &Theme) -> Style {
    if t.mono {
        Style::new().bold()
    } else {
        t.accent().bold().bg(surface(t, 22))
    }
}

// Keep the action/reason at the start and the destination at the end. Dropping
// the entire beginning hid both "saved" on deep Windows paths and relay NOTICEs
// followed by a long connection error. Give prose two thirds of the space.
fn status_message(message: &str, width: usize) -> String {
    let message = crate::text::drawable(message);
    if cells(&message) <= width || width == 0 {
        return truncate(&message, width);
    }
    let tail = crate::text::truncate_start(&message, width / 3 + 1);
    let mut head = truncate(&message, width - cells(&tail) + 1);
    head.pop(); // The trailing ellipsis is supplied by tail instead.
    head + &tail
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ColorDepth, THEMES};
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn arrival_pill_is_localized_bounded_and_absent_at_zero() {
        for (count, template, expected) in [
            ((1, false), "{} new", "1 new"),
            ((200, true), "{} new", "200+ new"),
            ((12, false), "新着 {} 件", "新着 12 件"),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(40, 1)).unwrap();
            terminal
                .draw(|f| {
                    new_posts(f, f.area(), count, template, &THEMES[0]);
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            let mut text = String::new();
            let mut x = 0;
            while x < 40 {
                let symbol = buffer[(x, 0)].symbol();
                text.push_str(symbol);
                x += cells(symbol).max(1) as u16;
            }
            assert!(text.contains(expected), "{text}");
            assert_eq!(buffer[(39, 0)].bg, pill(&THEMES[0]).bg.unwrap());
        }
        // The rest of the row stops one cell before the pill, so a header
        // label drawn there is never covered by it.
        let mut terminal = Terminal::new(TestBackend::new(40, 1)).unwrap();
        terminal
            .draw(|f| {
                let rest = new_posts(f, f.area(), (1, false), "{} new", &THEMES[0]);
                assert_eq!(rest, Rect::new(0, 0, 40 - 7 - 1, 1));
                assert_eq!(
                    new_posts(f, f.area(), (0, false), "{} new", &THEMES[0]),
                    f.area()
                );
            })
            .unwrap();
        for width in 1..25 {
            let mut terminal = Terminal::new(TestBackend::new(width, 1)).unwrap();
            terminal
                .draw(|f| {
                    new_posts(f, f.area(), (200, true), "新着 {} 件", &THEMES[0]);
                })
                .unwrap();
        }
        let mut terminal = Terminal::new(TestBackend::new(40, 1)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(Paragraph::new("Header"), f.area());
                new_posts(f, f.area(), (0, false), "{} new", &THEMES[0]);
            })
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert_eq!(text.trim(), "Header");
    }

    #[test]
    fn long_status_keeps_the_action_warning_and_destination_visible() {
        let download = format!(
            "saved C:\\Users\\runneradmin\\AppData\\Local\\Temp\\{}\\downloads\\full2.png",
            "deep-directory\\".repeat(8)
        );
        let warning = "ws://127.0.0.1:54321/: fixture relay warning; ws://127.0.0.1:54322/: No connection could be made because the target machine actively refused it. (os error 10061)";
        for (width, view, message, right, expected) in [
            (
                100,
                "Timeline 1/2",
                download.as_str(),
                "",
                vec!["saved ", "downloads\\full2.png", "? help"],
            ),
            (
                120,
                "Home 1/4",
                warning,
                "relays 1/2",
                vec!["fixture relay warning", "relays 1/2", "? help"],
            ),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(width, 1)).unwrap();
            terminal
                .draw(|f| {
                    status(
                        f,
                        f.area(),
                        view,
                        &[("?", "help")],
                        Some(Span::raw(message)),
                        right,
                        &THEMES[0],
                    );
                })
                .unwrap();
            let row: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            for text in expected {
                assert!(row.contains(text), "{text:?} missing from {row:?}");
            }
        }
    }

    #[test]
    fn a_bar_without_a_view_name_starts_with_its_hints() {
        let t = crate::theme::EDITOR_THEMES[0];
        let mut terminal = Terminal::new(TestBackend::new(60, 1)).unwrap();
        terminal
            .draw(|f| status(f, f.area(), "", &[("enter", "choose")], None, "", &t))
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_ne!(buffer[(0, 0)].bg, pill(&t).bg.unwrap());
        assert_eq!(buffer[(1, 0)].symbol(), "e");
    }

    #[test]
    fn status_shortening_keeps_graphemes_and_fits_even_tiny_rows() {
        let message = "saved /写真/👨‍👩‍👧/e\u{301}/🇯🇵/👍🏽/full2.png";
        for width in 0..=cells(message) + 1 {
            let result = status_message(message, width);
            assert!(cells(&result) <= width, "{width}: {result:?}");
            if let Some((head, tail)) = result.split_once('…') {
                assert!(message.starts_with(head) && message.ends_with(tail));
                let boundaries: Vec<_> = crate::text::graphemes(message)
                    .map(|(i, _)| i)
                    .chain(std::iter::once(message.len()))
                    .collect();
                assert!(boundaries.contains(&head.len()));
                assert!(boundaries.contains(&(message.len() - tail.len())));
            } else {
                assert!(result.is_empty() || result == message);
            }
        }
    }

    #[test]
    fn all_themes_cover_chrome_at_every_depth_and_no_color_has_no_backgrounds() {
        assert_eq!(THEMES.len(), 42);
        for theme in THEMES {
            for depth in [ColorDepth::TrueColor, ColorDepth::Ansi256, ColorDepth::None] {
                let t = theme.for_depth(depth);
                if matches!(depth, ColorDepth::TrueColor)
                    && let (Some(fg), Some(accent)) = (rgb(pill_text(&t)), rgb(t.accent))
                {
                    assert!(contrast(fg, accent) >= 4.5, "{}", t.name);
                }
                let mut terminal = Terminal::new(TestBackend::new(100, 10)).unwrap();
                terminal
                    .draw(|f| {
                        f.render_widget(Block::new().style(t.base()), f.area());
                        header(
                            f,
                            Rect::new(0, 0, 100, 1),
                            "bsky",
                            vec![
                                (" 1 Home › Thread ".into(), true),
                                (" 2 Notifications (3) ".into(), false),
                            ],
                            "@猫.example",
                            &t,
                        );
                        rule(f, Rect::new(0, 1, 100, 1), &t);
                        post(f, Rect::new(0, 2, 100, 4), 4, true, &t);
                        status(
                            f,
                            Rect::new(0, 9, 100, 1),
                            "Thread",
                            &[("esc", "back"), ("?", "help")],
                            None,
                            "kitty",
                            &t,
                        );
                    })
                    .unwrap();
                let buffer = terminal.backend().buffer();
                assert_eq!(buffer[(0, 1)].symbol(), "─");
                assert_eq!(buffer[(0, 2)].symbol(), "▌");
                assert_eq!(buffer[(0, 5)].symbol(), "─");
                assert_eq!(
                    buffer[(40, 2)].bg,
                    selection(&t).unwrap_or(t.base().bg.unwrap_or(Color::Reset))
                );
                // Unframed (ten rows), the bar names the view in its pill.
                let row: String = (0..100).map(|x| buffer[(x, 9)].symbol()).collect();
                assert!(row.starts_with(" Thread "), "{row}");
                if !t.mono && t.bg != Color::Reset {
                    assert_eq!(buffer[(1, 9)].bg, pill(&t).bg.unwrap(), "{}", t.name);
                }
                if t.mono {
                    assert!(
                        buffer
                            .content
                            .iter()
                            .all(|cell| cell.bg == Color::Reset && cell.fg == Color::Reset)
                    );
                } else if matches!(depth, ColorDepth::Ansi256) {
                    assert!(
                        buffer
                            .content
                            .iter()
                            .all(|c| !matches!(c.bg, Color::Rgb(..)))
                    );
                }
            }
        }
    }

    #[test]
    fn narrow_headers_and_bars_keep_graphemes_in_bounds() {
        for width in 1..150 {
            let mut terminal = Terminal::new(TestBackend::new(width, 3)).unwrap();
            terminal
                .draw(|f| {
                    header(
                        f,
                        Rect::new(0, 0, width, 1),
                        "msky",
                        vec![
                            (" 1 Home ".into(), false),
                            (" 2 猫 👨‍👩‍👧 › 検索 ".into(), true),
                        ],
                        "@日本語🇯🇵.example",
                        &THEMES[0],
                    );
                    status(
                        f,
                        Rect::new(0, 2, width, 1),
                        "検索 3/20",
                        &[("esc", "戻る"), ("?", "ヘルプ")],
                        None,
                        "sixel",
                        &THEMES[0],
                    );
                })
                .unwrap();
            let buf = terminal.backend().buffer();
            for y in [0, 2] {
                let mut x = 0;
                while x < width {
                    let w = cells(buf[(x, y)].symbol()).max(1) as u16;
                    assert!(x + w <= width, "{width}: {x} {w}");
                    x += w;
                }
            }
        }
    }

    #[test]
    fn selection_does_not_change_encoded_image_geometry_or_protocol_cells() {
        use image::DynamicImage;
        use ratatui_image::{
            Image, Resize,
            picker::{Picker, ProtocolType},
        };
        for protocol in [
            ProtocolType::Kitty,
            ProtocolType::Sixel,
            ProtocolType::Iterm2,
        ] {
            let mut picker = Picker::halfblocks();
            picker.set_protocol_type(protocol);
            let picture = Rect::new(4, 3, 6, 3);
            let encoded = picker
                .new_protocol(
                    DynamicImage::new_rgb8(60, 60),
                    picture.as_size(),
                    Resize::Fit(None),
                )
                .unwrap();
            assert_eq!(encoded.size(), picture.as_size());
            let draw = |selected| {
                let mut terminal = Terminal::new(TestBackend::new(30, 10)).unwrap();
                terminal
                    .draw(|f| {
                        f.render_widget(Block::new().style(THEMES[0].base()), f.area());
                        post(f, Rect::new(0, 2, 30, 6), 6, selected, &THEMES[0]);
                        f.render_widget(Image::new(&encoded), picture);
                    })
                    .unwrap();
                terminal.backend().buffer().clone()
            };
            let _transmission = draw(false);
            let plain = draw(false);
            let selected = draw(true);
            for y in picture.y..picture.bottom() {
                for x in picture.x..picture.right() {
                    // Symbols carry graphics escapes / kitty placeholders; diff
                    // options preserve sixel/iTerm2's protected image cells.
                    assert_eq!(plain[(x, y)].symbol(), selected[(x, y)].symbol());
                    assert_eq!(plain[(x, y)].diff_option, selected[(x, y)].diff_option);
                }
            }
            assert_eq!(Some(selected[(20, 3)].bg), selection(&THEMES[0]));
            assert_eq!(plain[(20, 3)].bg, THEMES[0].bg);
            assert_eq!(selected[(0, 7)].symbol(), "─");
            assert_eq!(selected[(20, 8)].bg, THEMES[0].bg);
        }
    }
}

#[cfg(test)]
mod hint_tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn narrow_status_keeps_only_complete_priority_hints_and_help() {
        let hints = [
            ("ctrl+s", "send"),
            ("esc", "cancel"),
            ("ctrl+o", "attach"),
            ("ctrl+x", "remove attachment"),
            ("v", "thread"),
            ("?", "help"),
        ];
        for width in [24, 60, 80, 100] {
            for message in [
                None,
                Some(Span::raw("An unusually long transient status message")),
            ] {
                let mut terminal = Terminal::new(TestBackend::new(width, 1)).unwrap();
                terminal
                    .draw(|f| {
                        status(
                            f,
                            f.area(),
                            "Composer",
                            &hints,
                            message.clone(),
                            "relays 1/1",
                            &crate::theme::THEMES[0],
                        );
                    })
                    .unwrap();
                let row: String = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect();
                assert!(row.contains("? help"), "{width}: {row}");
                let mut missing = false;
                for (key, word) in &hints[..hints.len() - 1] {
                    let whole = format!("{key} {word}");
                    if row.contains(&whole) {
                        assert!(!missing, "lower priority hint retained: {row}");
                    } else {
                        missing = true;
                    }
                }
                // Remove legal segments; no partial key/word may remain.
                let mut rest = row.split("? help").next().unwrap().to_owned();
                for (key, word) in hints {
                    rest = rest.replace(&format!("{key} {word}"), "");
                }
                for fragment in ["ctrl", " att", " can", " thr", " rem", " sen"] {
                    assert!(!rest.contains(fragment), "partial hint: {row}");
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "chrome/panel_tests.rs"]
mod panel_tests;
