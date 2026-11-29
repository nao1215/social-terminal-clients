//! Column placement with the focused column kept on screen.
use ratatui::layout::{Constraint, Layout, Rect};

/// Visible column indices and rectangles, equally wide and containing `focus`.
/// `minimum` is the preferred minimum width; a narrow screen shows one column.
pub fn visible(area: Rect, count: usize, focus: usize, minimum: u16) -> Vec<(usize, Rect)> {
    if count == 0 {
        return Vec::new();
    }
    let fit = usize::from((area.width / minimum.max(1)).max(1)).min(count);
    let first = focus
        .min(count - 1)
        .saturating_sub(fit - 1)
        .min(count - fit);
    let areas = Layout::horizontal(vec![Constraint::Ratio(1, fit as u32); fit]).split(area);
    areas
        .iter()
        .enumerate()
        .map(|(slot, area)| (first + slot, *area))
        .collect()
}
/// Draw a column heading and return its list viewport, leaving a one-cell gutter.
/// `range` is the visible half-open index range; the outer headings show hidden counts.
#[expect(
    clippy::too_many_arguments,
    reason = "column identity and viewport range are distinct"
)]
pub fn heading(
    frame: &mut ratatui::Frame,
    area: Rect,
    index: usize,
    range: std::ops::Range<usize>,
    count: usize,
    focus: usize,
    title: &str,
    theme: &crate::theme::Theme,
) -> Rect {
    crate::mouse::column(area, index);
    use ratatui::widgets::Paragraph;
    let [head, mut body] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
    let before = if index == range.start && range.start > 0 {
        format!("‹{} ", range.start)
    } else {
        String::new()
    };
    let after = if index + 1 == range.end && range.end < count {
        format!(" {}›", count - range.end)
    } else {
        String::new()
    };
    let width =
        usize::from(head.width.saturating_sub(1)).saturating_sub(crate::text::cells(&after));
    let title = crate::text::truncate(&format!("{before}{title}"), width);
    frame.render_widget(
        Paragraph::new(format!(" {title}{after}")).style(if index == focus {
            theme.selected()
        } else {
            theme.dim()
        }),
        head,
    );
    body.width = body.width.saturating_sub(u16::from(index + 1 < range.end));
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_is_visible_at_every_width() {
        for width in 0..150 {
            for focus in 0..9 {
                let area = Rect::new(0, 0, width, 20);
                let shown = visible(area, 9, focus, 36);
                assert!(shown.iter().any(|(i, _)| *i == focus));
                assert_eq!(shown.iter().map(|(_, r)| r.width).sum::<u16>(), width);
                assert!(shown.iter().all(|(_, r)| r.right() <= area.right()));
            }
        }
        assert!(visible(Rect::default(), 0, 99, 0).is_empty());
    }
}
