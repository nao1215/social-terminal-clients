//! Scrollable help from the client's translated key/action tables.
use crate::{theme::Theme, view};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Paragraph},
};

/// Translated labels around a help table.
pub struct Labels<'a> {
    /// Client language for the shared mouse-selection guidance.
    pub lang: crate::i18n::Lang,
    /// Panel title.
    pub title: &'a str,
    /// How to close the panel.
    pub close: &'a str,
    /// How to scroll further.
    pub more: &'a str,
}

/// Draw sections and the active graphics protocol, clamping the scroll offset.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    scroll: &mut u16,
    sections: Vec<(&str, Vec<(&str, &str)>)>,
    graphics: &str,
    labels: Labels<'_>,
    theme: &Theme,
) {
    let width = 64.min(area.width);
    let mut lines = view::help_lines(sections, width.saturating_sub(2), theme);
    lines.insert(0, Line::raw(graphics.to_owned()));
    let mouse = crate::text::wrap(
        crate::i18n::SHARED.t(
            labels.lang,
            "Hold Shift to select text in most terminals while Mouse is on.",
        ),
        usize::from(width.saturating_sub(2)),
    );
    lines.splice(1..1, mouse.into_iter().map(Line::raw));
    let rect = view::centered_rect(area, width, (lines.len() as u16).saturating_add(3));
    let inner = view::draw_panel(
        frame,
        rect,
        Block::bordered()
            .title(format!(" {} ", labels.title))
            .style(theme.base())
            .border_style(theme.accent()),
        Some(area.x),
    );
    let [body, foot] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    let max = (lines.len() as u16).saturating_sub(body.height);
    *scroll = (*scroll).min(max);
    frame.render_widget(Paragraph::new(lines).scroll((*scroll, 0)), body);
    let more = if *scroll < max {
        format!("  {}", labels.more)
    } else {
        String::new()
    };
    frame.render_widget(
        Paragraph::new(format!(" {}{more}", labels.close)).style(theme.dim()),
        foot,
    );
}
