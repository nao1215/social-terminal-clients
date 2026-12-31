//! Search results, profiles and the full-screen media viewer.
use super::{
    App, Constraint, Ctx, Frame, Images, Layout, Line, Media, Paragraph, Rect, Status, Theme, acct,
    content_rect, display_name, draw_marker, draw_needs_login, draw_statuses, emoji_text,
    empty_message, n, scroll_offset, t, tf, wrap, wrapped,
};

/// A single input line over the current list, near its top edge.
pub(super) fn search_box(frame: &mut Frame, area: Rect, app: &App, th: &Theme) {
    terminal_kit::view::draw_search_box(
        frame,
        area,
        &app.search.input,
        Some(app.search.accounts),
        crate::i18n::current(),
        th,
    );
}

pub(super) fn files(s: &Status) -> Vec<terminal_kit::post::File> {
    s.media_attachments
        .iter()
        .map(|m| terminal_kit::post::File {
            preview: match m.kind.as_str() {
                "image" => m
                    .preview_url
                    .as_deref()
                    .filter(|u| !u.is_empty())
                    .or(m.source()),
                "video" | "gifv" => m.preview_url.as_deref().filter(|u| !u.is_empty()),
                _ => None,
            }
            .map(str::to_owned),
            alt: m.description.clone().unwrap_or_default(),
            kind: m.kind.clone(),
            aspect: None,
        })
        .chain(
            s.card
                .as_ref()
                .and_then(|c| c.image.as_deref())
                .filter(|u| !u.is_empty())
                .map(|url| terminal_kit::post::File {
                    preview: Some(url.to_owned()),
                    kind: "card".into(),
                    ..Default::default()
                }),
        )
        .collect()
}

pub(super) fn draw_browse(
    frame: &mut Frame,
    area: Rect,
    app: &mut App,
    images: &mut Images,
    ctx: &Ctx,
) {
    if app.search_results() {
        let body = area;
        let empty = tf("No results for \"{}\"", &[&app.search.query]);
        if !app.search.result_accounts {
            draw_statuses(frame, body, &mut app.search.posts, &empty, ctx, images);
        } else {
            terminal_kit::mouse::record(body, terminal_kit::mouse::Target::List);
            let list = &mut app.search.users;
            if list.items.is_empty() {
                empty_message(
                    frame,
                    body,
                    list,
                    if list.waiting.is_some() {
                        n!("loading…")
                    } else {
                        &empty
                    },
                    &ctx.t,
                );
            } else {
                list.offset = scroll_offset(
                    list.selected,
                    list.offset,
                    list.items.len(),
                    body.height,
                    |_| 3,
                );
                for (i, a) in list
                    .items
                    .iter()
                    .enumerate()
                    .skip(list.offset)
                    .take(usize::from(body.height.div_ceil(3)))
                {
                    let row = Rect::new(
                        body.x,
                        body.y + (i - list.offset) as u16 * 3,
                        body.width,
                        3.min(body.bottom() - (body.y + (i - list.offset) as u16 * 3)),
                    );
                    terminal_kit::mouse::record(
                        row,
                        terminal_kit::mouse::Target::Item {
                            index: i,
                            selected: list.selected,
                        },
                    );
                    draw_marker(frame, row, 3, i == list.selected, &ctx.t);
                    let mut urls = Vec::new();
                    let text = format!(
                        "{} {}\n{}",
                        emoji_text(&display_name(a), &a.emojis, images.shows(), &mut urls),
                        acct(a),
                        emoji_text(
                            &crate::html::to_text(&a.note),
                            &a.emojis,
                            images.shows(),
                            &mut urls
                        )
                    );
                    frame.render_widget(
                        wrapped(&text, row.width.saturating_sub(3)),
                        content_rect(row, 0),
                    );
                    terminal_kit::emoji::draw_emoji_cells(
                        frame,
                        content_rect(row, 0),
                        &urls,
                        images,
                    );
                }
            }
        }
    } else {
        if app.profile.account.is_none() && app.session.is_none() {
            draw_needs_login(frame, area, app.host(), &ctx.t);
            return;
        }
        let mut urls = Vec::new();
        let mut header = match &app.profile.account {
            Some(a) => format!(
                "{} {}\n{}\n{}",
                emoji_text(&display_name(a), &a.emojis, images.shows(), &mut urls),
                acct(a),
                emoji_text(
                    &crate::html::to_text(&a.note),
                    &a.emojis,
                    images.shows(),
                    &mut urls
                ),
                tf(
                    "{} followers · {} following · {} posts",
                    &[
                        &a.followers_count.unwrap_or(0).to_string(),
                        &a.following_count.unwrap_or(0).to_string(),
                        &a.statuses_count.unwrap_or(0).to_string()
                    ]
                )
            ),
            None => t("loading…").into(),
        };
        if let Some(r) = app
            .profile
            .account
            .as_ref()
            .and_then(|a| app.relationships.get(&a.id))
        {
            header.push('\n');
            header.push_str(&App::relationship_label(r));
        }
        let lines = wrap(&header, usize::from(area.width.max(1)));
        let h = (lines.len() as u16 + 1).min(area.height / 2);
        let [head, body] =
            Layout::vertical([Constraint::Length(h), Constraint::Min(1)]).areas(area);
        frame.render_widget(
            Paragraph::new(lines.into_iter().map(Line::from).collect::<Vec<_>>()),
            head,
        );
        terminal_kit::emoji::draw_emoji_cells(frame, head, &urls, images);
        draw_statuses(
            frame,
            body,
            &mut app.profile.posts,
            n!("No posts yet. Press R to refresh."),
            ctx,
            images,
        );
    }
}

pub(super) fn draw_viewer(
    frame: &mut Frame,
    area: Rect,
    files: &[Media],
    index: usize,
    generation: u32,
    images: &mut Images,
    th: &Theme,
) {
    let Some(file) = files.get(index) else {
        return;
    };
    let [picture, caption] = terminal_kit::viewer::panel(
        frame,
        area,
        index,
        files.len(),
        file.kind != "image" || !images.shows() || file.source().is_none(),
        t("Pictures"),
        th,
    );
    let mut state = None;
    use terminal_kit::media::player::State;
    if !images.shows() {
        state = Some(State::Warning(
            t("this terminal cannot show pictures or video; d saves files, o opens the post")
                .into(),
        ));
    } else if let Some(url) = file.source() {
        if file.kind == "image" {
            images.stop_video();
            images.draw_first(
                frame,
                picture,
                &[url, file.preview_url.as_deref().unwrap_or("")],
            );
        } else {
            state = Some(images.draw_video(frame, picture, url, generation));
            if !images.video_shown()
                && let Some(url) = &file.preview_url
            {
                images.draw(frame, picture, url);
            }
        }
    } else {
        state = Some(State::Warning(t("the file has no address").into()));
    }
    terminal_kit::viewer::caption(
        frame,
        caption,
        file.description.as_deref().unwrap_or(""),
        state,
        th,
        t,
    );
}
