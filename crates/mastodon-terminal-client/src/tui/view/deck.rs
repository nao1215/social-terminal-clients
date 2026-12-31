//! Home columns and their source picker.
use super::{
    App, Ctx, Frame, Images, Paragraph, Rect, Theme, draw_choices, draw_notifications,
    draw_statuses, n, popup, t,
};
use crate::tui::columns::Source;
use terminal_kit::input::TextInput;
pub(super) fn draw(frame: &mut Frame, area: Rect, app: &mut App, images: &mut Images, ctx: &Ctx) {
    let visible = terminal_kit::columns::visible(area, app.deck.columns.len(), app.deck.focus, 36);
    let first = visible.first().map_or(0, |(i, _)| *i);
    let end = first + visible.len();
    let count = app.deck.columns.len();
    for (id, area) in visible {
        images.set_inline_focus(id == app.deck.focus);
        let c = &mut app.deck.columns[id];
        let body = terminal_kit::columns::heading(
            frame,
            area,
            id,
            first..end,
            count,
            app.deck.focus,
            &c.source.title(),
            &ctx.t,
        );
        if c.source == Source::Notifications {
            draw_notifications(frame, body, &mut c.notifications, ctx, images);
        } else {
            draw_statuses(
                frame,
                body,
                &mut c.posts,
                n!("No posts yet. Press R to refresh."),
                ctx,
                images,
            );
        }
    }
    images.set_inline_focus(true);
}
pub(super) fn picker(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    query: Option<&TextInput>,
    choices: &[Source],
    th: &Theme,
) {
    if let Some(input) = query {
        let inner = popup(frame, area, 70, 6, t("Hashtag or search query"), th);
        let layout = input.layout(usize::from(inner.width.max(1)));
        frame.render_widget(Paragraph::new(layout.lines.join("\n")), inner);
        frame.set_cursor_position((
            inner.x + layout.cursor.1 as u16,
            inner.y + layout.cursor.0 as u16,
        ));
    } else {
        let labels: Vec<_> = choices
            .iter()
            .map(|s| match s {
                Source::Tag(q) if q.is_empty() => t("Hashtag…").into(),
                Source::Search(q) if q.is_empty() => t("Search…").into(),
                _ => s.title(),
            })
            .collect();
        draw_choices(frame, area, t("Add column"), &labels, selected, th);
    }
}
