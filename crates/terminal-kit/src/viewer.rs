//! Shared media viewer frame, caption placement and playback status.
use crate::{
    media::player::State,
    text::{drawable, truncate},
    theme::Theme,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Paragraph},
};

/// Draw the numbered viewer frame and reserve one caption row, or two for video.
/// The returned rectangles are the picture area and the caption area.
pub fn panel(
    frame: &mut Frame,
    area: Rect,
    index: usize,
    count: usize,
    video: bool,
    title: &str,
    theme: &Theme,
) -> [Rect; 2] {
    crate::mouse::record(area, crate::mouse::Target::Pictures);
    let inner = crate::view::draw_panel(
        frame,
        area,
        Block::bordered()
            .title(format!(" {title} {}/{} ", index + 1, count))
            .border_style(theme.accent())
            .style(theme.base()),
        None,
    );
    Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(if video { 2 } else { 1 }),
    ])
    .areas(inner)
}

/// Draw sanitized alt text and, for video, its playback state beneath it.
pub fn caption(
    frame: &mut Frame,
    area: Rect,
    alt: &str,
    state: Option<State>,
    theme: &Theme,
    translate: fn(&str) -> &str,
) {
    let (alt, style) = if alt.trim().is_empty() {
        (translate("(no alt text)"), theme.dim())
    } else {
        (alt, theme.base())
    };
    let line = |text: &str, style| {
        Line::styled(
            format!(
                " {}",
                truncate(
                    &drawable(text).replace(['\n', '\r'], " "),
                    usize::from(area.width.saturating_sub(2))
                )
            ),
            style,
        )
    };
    let mut lines = vec![line(alt, style)];
    if let Some(state) = state {
        let (text, style) = match &state {
            State::Loading => (translate("loading the video…"), theme.dim()),
            State::Playing => (translate("playing (no sound)"), theme.accent()),
            State::Ended => (translate("ended  r plays it again"), theme.dim()),
            State::Warning(why) => (translate(why), theme.error()),
        };
        lines.push(line(text, style));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

/// The largest box of cells a `w` x `h` picture fits in within `area`, at
/// its own shape, centered.
pub fn fit(area: Rect, (w, h): (u32, u32), (cw, ch): (u16, u16)) -> Rect {
    let (cw, ch) = (f64::from(cw.max(1)), f64::from(ch.max(1)));
    let (aw, ah) = (f64::from(area.width) * cw, f64::from(area.height) * ch);
    let scale = (aw / f64::from(w.max(1))).min(ah / f64::from(h.max(1)));
    // At least a cell when there is one, never more than the area.
    let width = ((f64::from(w) * scale / cw).floor() as u16).clamp(area.width.min(1), area.width);
    let height =
        ((f64::from(h) * scale / ch).floor() as u16).clamp(area.height.min(1), area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn title_and_bottom_captions_share_geometry_for_pictures_and_video() {
        for video in [false, true] {
            let mut term = Terminal::new(TestBackend::new(100, 20)).unwrap();
            term.draw(|f| {
                let theme = &crate::theme::THEMES[0];
                let [picture, bottom] = panel(f, f.area(), 1, 3, video, "Pictures", theme);
                assert_eq!(picture.bottom(), bottom.y);
                assert_eq!(bottom.bottom(), 19);
                caption(
                    f,
                    bottom,
                    "A cat\nby the window",
                    video.then_some(State::Playing),
                    theme,
                    |s| s,
                );
            })
            .unwrap();
            let rows: Vec<String> = term
                .backend()
                .buffer()
                .content
                .chunks(100)
                .map(|r| r.iter().map(|c| c.symbol()).collect())
                .collect();
            assert!(rows[0].starts_with("╭ Pictures 2/3 "));
            assert!(rows[if video { 17 } else { 18 }].contains("A cat by the window"));
            assert_eq!(rows[18].contains("playing (no sound)"), video);
            assert!(!rows[0].contains("playing"));
        }
    }
}
