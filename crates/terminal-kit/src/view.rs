//! Stateless list geometry and terminal drawing shared by clients.
use crate::{
    input::TextInput,
    text::{cells, cluster_width, drawable, graphemes, wrap},
    theme::Theme,
};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};
use unicode_width::UnicodeWidthStr;

/// Keep the selected variable-height item visible and fill unused space at the end.
/// Callers pass a valid selection for nonempty lists. Empty lists return zero;
/// a zero viewport or an oversized item retains the selected start.
pub fn scroll_offset(
    selected: usize,
    offset: usize,
    len: usize,
    viewport: u16,
    mut height: impl FnMut(usize) -> u16,
) -> usize {
    if len == 0 {
        return 0;
    }
    let viewport = u32::from(viewport);
    let mut top = if selected <= offset {
        selected
    } else {
        let mut used = u32::from(height(selected));
        let mut top = selected;
        while top > offset {
            let h = u32::from(height(top - 1));
            if used + h > viewport {
                break;
            }
            used += h;
            top -= 1;
        }
        top
    };
    // When the list ends on screen with room to spare (the terminal grew, or
    // the selection is near the end), the room goes to the posts above
    // rather than staying empty. Only the rows that fit are measured.
    let mut used = 0;
    for i in top..len {
        used += u32::from(height(i));
        if used >= viewport {
            return top;
        }
    }
    while top > 0 {
        let h = u32::from(height(top - 1));
        if used + h > viewport {
            break;
        }
        used += h;
        top -= 1;
    }
    top
}

/// First fixed-height row that keeps the selection visible.
pub fn first_visible(selected: usize, rows: u16) -> usize {
    (selected + 1).saturating_sub(usize::from(rows.max(1)))
}

/// Draw the visual line containing the input cursor, optionally focusing it.
pub fn draw_single_input(frame: &mut Frame, area: Rect, input: &TextInput, focused: bool) {
    if area.is_empty() {
        return;
    }
    let width = usize::from(area.width.max(1));
    let layout = input.layout(width);
    // Show the visual line holding the cursor, so long input scrolls.
    let row = layout.cursor.0.min(layout.lines.len().saturating_sub(1));
    let line = layout.lines.get(row).cloned().unwrap_or_default();
    frame.render_widget(Paragraph::new(line), area);
    if focused {
        frame.set_cursor_position(Position::new(area.x + layout.cursor.1 as u16, area.y));
    }
}

/// Draw input lines, scrolling vertically to keep the cursor visible.
pub fn draw_multi_input(frame: &mut Frame, area: Rect, input: &TextInput, focused: bool) {
    if area.is_empty() {
        return;
    }
    let layout = input.layout(usize::from(area.width.max(1)));
    let h = usize::from(area.height.max(1));
    let first = layout.cursor.0.saturating_sub(h - 1);
    let shown: Vec<Line> = layout
        .lines
        .iter()
        .skip(first)
        .take(h)
        .map(|l| Line::from(l.clone()))
        .collect();
    frame.render_widget(Paragraph::new(shown), area);
    if focused {
        let y = area.y + (layout.cursor.0 - first) as u16;
        frame.set_cursor_position(Position::new(area.x + layout.cursor.1 as u16, y));
    }
}

/// Clamp a rectangle to its parent and center it within that parent.
pub fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

/// Clear a panel, optionally clearing a wide character crossing its left edge.
/// `left_boundary` is the parent area's left edge; `None` preserves neighboring cells.
/// Titles, borders and colors come entirely from the supplied block.
pub fn draw_panel(
    frame: &mut Frame,
    area: Rect,
    block: Block<'_>,
    left_boundary: Option<u16>,
) -> Rect {
    frame.render_widget(Clear, area);
    if left_boundary.is_some_and(|x| area.x > x) {
        for y in area.y..area.bottom() {
            let cell = &mut frame.buffer_mut()[(area.x - 1, y)];
            if cell.symbol().width() > 1 {
                cell.set_symbol(" ");
            }
        }
    }
    let block = block.border_type(ratatui::widgets::BorderType::Rounded);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

/// The narrowest terminal a client draws in, in cells: the selection
/// marker, an avatar, and enough of a post to read. Below it the screen
/// would be shreds of all of them with nothing to say why, so
/// [`draw_too_small`] says why instead.
pub const MIN_W: u16 = 24;
/// The shortest terminal a client draws in, in rows: the tab bar, the key
/// hints, the status line, and one whole post under them.
pub const MIN_H: u16 = 8;

/// Whether a client draws its screen in `area`, rather than
/// [`draw_too_small`].
pub fn fits(area: Rect) -> bool {
    area.width >= MIN_W && area.height >= MIN_H
}

/// The screen for a terminal smaller than [`MIN_W`] x [`MIN_H`]: what is
/// wrong, and the size to reach. The numbers are there so the window can
/// be dragged until they meet, rather than guessed at. `t` translates into
/// the client's language.
pub fn draw_too_small(frame: &mut Frame, area: Rect, t: fn(&str) -> &str, theme: &Theme) {
    let w = usize::from(area.width).max(1);
    let mut lines: Vec<Line> = wrap(t("Terminal too small"), w)
        .into_iter()
        .map(|l| Line::styled(l, theme.accent().bold()).centered())
        .collect();
    let size = crate::i18n::fill(
        t("{} needed, now {}"),
        &[
            &format!("{MIN_W}x{MIN_H}"),
            &format!("{}x{}", area.width, area.height),
        ],
    );
    lines.extend(wrap(&size, w).into_iter().map(|l| Line::raw(l).centered()));
    let h = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    frame.render_widget(
        Paragraph::new(lines),
        Rect {
            y: area.y + area.height.saturating_sub(h) / 2,
            height: h.min(area.height),
            ..area
        },
    );
}

/// The widest a box over the screen for an error or a question gets.
const NOTICE_BOX_W: u16 = 76;

/// Draw the question waiting for its answer, if one is, in a box over
/// `area`, and note on the question that the screen can show it. `t`
/// translates the prompt into the client's language. Clicks on the screen
/// behind it are not taken while it is up.
pub fn draw_question<T>(
    frame: &mut Frame,
    area: Rect,
    question: &crate::notice::Question<T>,
    t: fn(&str) -> &str,
    theme: &Theme,
) {
    question.shown(true);
    let Some(prompt) = question.prompt() else {
        return;
    };
    draw_notice_box(frame, area, t(prompt), None, theme.accent(), theme);
    crate::mouse::record(frame.area(), crate::mouse::Target::Block);
}

/// Draw an error in a box over `area`, with a line under it saying that
/// any key closes it. `t` translates the title and that line into the
/// client's language; `text` comes translated.
pub fn draw_error(frame: &mut Frame, area: Rect, text: &str, t: fn(&str) -> &str, theme: &Theme) {
    let footer = (t("Error"), t("any key closes this"));
    draw_notice_box(frame, area, text, Some(footer), theme.error(), theme);
}

/// A box centered over `area` with `text` wrapped in `style`, and under it
/// a blank line and the footer's line when the footer, with the box's
/// title, is given.
fn draw_notice_box(
    frame: &mut Frame,
    area: Rect,
    text: &str,
    footer: Option<(&str, &str)>,
    style: Style,
    theme: &Theme,
) {
    crate::mouse::record(area, crate::mouse::Target::Block);
    let w = NOTICE_BOX_W.min(area.width.saturating_sub(4)).max(10);
    let inner_w = usize::from(w.saturating_sub(4)).max(1);
    let mut lines: Vec<Line> = wrap(text, inner_w)
        .into_iter()
        .map(|l| Line::styled(l, style))
        .collect();
    let mut block = Block::bordered().border_style(style).style(theme.base());
    if let Some((title, under)) = footer {
        lines.push(Line::default());
        lines.push(Line::styled(under.to_string(), theme.dim()));
        block = block.title(format!(" {title} "));
    }
    let h = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_add(2);
    let r = centered_rect(area, w, h);
    let inner = draw_panel(frame, r, block, None);
    frame.render_widget(
        Paragraph::new(lines),
        Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            ..inner
        },
    );
}

/// Search editing hints, shared by every client and translated from one catalog.
pub fn search_edit_hints(
    accounts: bool,
    lang: crate::i18n::Lang,
) -> Vec<(&'static str, &'static str)> {
    let text = if accounts {
        crate::n!("Enter search · Ctrl+T posts/accounts · Esc cancel")
    } else {
        crate::n!("Enter search · Esc cancel")
    };
    vec![("", SEARCH_CATALOG.t(lang, text))]
}

static SEARCH_CATALOG: crate::i18n::Catalog = crate::i18n::Catalog::new(&[]);

/// Draw the same search box in every client. Instructions belong in the bottom hints.
/// Clear the whole band under the box, including the selected row's side margins.
pub fn draw_search_box(
    frame: &mut Frame,
    area: Rect,
    input: &TextInput,
    accounts: Option<bool>,
    lang: crate::i18n::Lang,
    t: &Theme,
) {
    let width = area.width.saturating_sub(4).min(76);
    let height = 3.min(area.height);
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + u16::from(area.height > height),
        width,
        height,
    );
    let band = Rect {
        x: area.x,
        width: area.width,
        ..rect
    };
    frame.render_widget(Clear, band);
    frame.render_widget(Block::new().style(t.base()), band);
    let title = SEARCH_CATALOG.t(lang, "Search");
    let title = match accounts {
        Some(accounts) => format!(
            " {title} · {} ",
            SEARCH_CATALOG.t(lang, if accounts { "Accounts" } else { "Posts" })
        ),
        None => format!(" {title} "),
    };
    let block = Block::bordered()
        .border_type(ratatui::widgets::BorderType::Rounded)
        .title(title)
        .style(t.base())
        .border_style(t.accent());
    let inner = draw_panel(frame, rect, block, Some(area.x));
    draw_single_input(frame, inner, input, true);
}

/// Width of the key column in the two-column help layout.
pub const HELP_KEYS: usize = 18;

/// Lay out translated help sections, putting descriptions below keys on narrow screens.
pub(crate) fn help_lines(
    sections: Vec<(&str, Vec<(&str, &str)>)>,
    width: u16,
    t: &Theme,
) -> Vec<Line<'static>> {
    let inner_w = usize::from(width);
    let beside = inner_w >= HELP_KEYS + 20;
    let mut lines: Vec<Line> = Vec::new();
    for (i, (title, keys)) in sections.into_iter().enumerate() {
        if i > 0 {
            lines.push(Line::raw(""));
        }
        lines.push(Line::styled(format!(" {title}"), Style::new().bold()));
        for (k, d) in keys {
            if beside {
                let mut parts = wrap(d, inner_w - HELP_KEYS).into_iter();
                let first = parts.next().unwrap_or_default();
                lines.push(Line::from(vec![
                    Span::styled(format!("   {k:<15}"), t.accent().bold()),
                    Span::raw(first),
                ]));
                lines.extend(parts.map(|l| Line::raw(format!("{:HELP_KEYS$}{l}", ""))));
                continue;
            }
            lines.push(Line::from(vec![Span::styled(
                format!("   {k}"),
                t.accent().bold(),
            )]));
            lines.extend(
                wrap(d, inner_w.saturating_sub(5).max(1))
                    .into_iter()
                    .map(|l| Line::raw(format!("     {l}"))),
            );
        }
    }
    lines
}

/// Truncate a styled line at a grapheme boundary, retaining the cut span's style.
pub fn truncate_line(line: Line<'static>, width: usize) -> Line<'static> {
    let spans: Vec<(String, Style)> = line
        .spans
        .into_iter()
        .map(|s| (drawable(&s.content).into_owned(), s.style))
        .collect();
    if spans.iter().map(|(t, _)| cells(t)).sum::<usize>() <= width {
        return Line::from(
            spans
                .into_iter()
                .map(|(t, s)| Span::styled(t, s))
                .collect::<Vec<_>>(),
        );
    }
    let mut left = width.saturating_sub(1);
    let mut out = Vec::new();
    for (text, style) in spans {
        let mut kept = String::new();
        for (_, g) in graphemes(&text) {
            let gw = cluster_width(g);
            if gw > left {
                if width > 0 {
                    kept.push('…');
                }
                out.push(Span::styled(kept, style));
                return Line::from(out);
            }
            kept.push_str(g);
            left -= gw;
        }
        out.push(Span::styled(kept, style));
    }
    Line::from(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn an_empty_list_never_measures_an_item() {
        assert_eq!(scroll_offset(0, 0, 0, 10, |_| unreachable!()), 0);
        assert_eq!(scroll_offset(1, 0, 3, 0, |_| 2), 1);
        assert_eq!(scroll_offset(1, 0, 3, 2, |_| 20), 1);
    }

    #[test]
    fn input_boxes_fit_small_terminals_and_keep_unicode_cursors_in_bounds() {
        let mut input = TextInput::default();
        input.insert_str("猫🐈‍⬛".repeat(30).as_str());
        for width in 1..90 {
            for height in 1..9 {
                let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
                term.draw(|frame| {
                    draw_search_box(
                        frame,
                        frame.area(),
                        &input,
                        Some(false),
                        crate::i18n::Lang::Ja,
                        &crate::theme::THEMES[0],
                    );
                })
                .unwrap();
                let cursor = term.get_cursor_position().unwrap();
                assert!(
                    cursor.x < width && cursor.y < height,
                    "{width}x{height}: {cursor:?}"
                );
            }
        }
    }

    #[test]
    fn clearing_a_panel_preserves_ordinary_neighbors_and_removes_crossing_wide_cells() {
        let mut term = Terminal::new(TestBackend::new(12, 4)).unwrap();
        term.draw(|frame| {
            frame.render_widget(Paragraph::new("猫\nx"), Rect::new(0, 0, 12, 4));
            draw_panel(frame, Rect::new(1, 0, 8, 4), Block::bordered(), Some(0));
        })
        .unwrap();
        let buffer = term.backend().buffer();
        assert_eq!(buffer[(0, 0)].symbol(), " ");
        assert_eq!(buffer[(0, 1)].symbol(), "x");
        assert_eq!(buffer[(1, 0)].symbol(), "╭");
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;
    use crate::i18n::Lang;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn box_has_only_input_and_clears_the_selected_band_including_both_margins() {
        let theme = crate::theme::THEMES[0];
        let mut term = Terminal::new(TestBackend::new(100, 12)).unwrap();
        term.draw(|f| {
            f.render_widget(
                Paragraph::new(
                    "selected row\nselected row\nselected row\nselected row\nselected row",
                )
                .style(theme.selected()),
                f.area(),
            );
            draw_search_box(
                f,
                f.area(),
                &TextInput::single("cats"),
                Some(false),
                Lang::En,
                &theme,
            );
        })
        .unwrap();
        let buf = term.backend().buffer();
        assert_eq!(buf[(12, 1)].symbol(), "╭");
        assert_eq!(buf[(12, 3)].symbol(), "╰");
        for y in 1..=3 {
            for x in [0, 11, 88, 99] {
                assert_eq!(buf[(x, y)].symbol(), " ");
                assert_eq!(buf[(x, y)].bg, theme.base().bg.unwrap());
                assert_eq!(buf[(x, y)].modifier, theme.base().add_modifier);
            }
        }
        assert!(!buf.content.iter().any(|c| c.symbol().contains("Enter")));
    }
}
