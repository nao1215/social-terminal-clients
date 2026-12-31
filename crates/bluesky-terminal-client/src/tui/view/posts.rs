//! A list of posts: the rows a post takes (header, text, pictures, quote, counts), and drawing them with the selection in sight.

pub(super) use terminal_kit::view::truncate_line;

use super::{
    Embed, Frame, Images, Line, List, MAX_INDENT, Media, Post, Profile, Rect, RefPost,
    ReplyContext, RowKind, Span, Style, Theme, ThreadRow, format_time, i18n, n, small_avatar,
    truncate,
};

use terminal_kit::post::{self as shared, File, Post as RenderPost};
#[cfg(test)]
pub(super) use terminal_kit::post::{image_box_width, image_rows};

pub(super) fn post_model(
    post: &Post,
    width: u16,
    cell: Option<(u16, u16)>,
    me: Option<&str>,
    t: &Theme,
) -> RenderPost {
    let width = usize::from(width.max(1));
    let record = post.record();
    let time = format_time(record.created_at.as_deref().unwrap_or(&post.indexed_at));
    let mut badges = Vec::new();
    match me {
        Some(me) if me != post.author.did => {
            badges.push(if post.author.following_uri().is_some() {
                Span::styled(format!(" {}", i18n::t("✓ following")), t.accent())
            } else {
                Span::styled(format!(" {}", i18n::t("not following")), t.dim())
            });
        }
        _ => {}
    }
    if post.content_warning().is_some() {
        badges.push(Span::styled(
            format!(" ⚠ {}", i18n::t("Content warning")),
            t.error(),
        ));
    }
    if record.reply.is_some() {
        badges.push(Span::styled(format!(" ↩ {}", i18n::t("reply")), t.dim()));
    }
    let mut body: Vec<Line<'static>> = crate::tui::text::wrap_cached(&record.text, width)
        .into_iter()
        .map(Line::from)
        .collect();
    let images = post
        .embed
        .as_ref()
        .map(|embed| {
            embed
                .images()
                .into_iter()
                .map(|i| File {
                    preview: Some(i.url.into()),
                    alt: i.alt.into(),
                    kind: i.kind.into(),
                    aspect: i.aspect,
                })
                .collect()
        })
        .unwrap_or_default();
    let mut video = None;
    if let Some(embed) = &post.embed
        && cell.is_none()
    {
        // The media line names a video with its description.
        if !matches!(embed, Embed::Video { .. }) {
            body.extend(embed_lines(embed, width, t));
        }
        body.extend(media_line(embed, width, t));
    } else if let Some(embed) = &post.embed
        && cell.is_some()
    {
        body.extend(embed_lines(embed, width, t));
        video = embed.media().into_iter().find_map(|m| match m {
            Media::Video { playlist, .. } => Some(playlist),
            Media::Image { .. } => None,
        });
    }
    let liked = post.like_uri().is_some();
    let heart = if liked { "♥" } else { "♡" };
    let heart_style = if liked { t.like() } else { t.dim() };
    let reposted = post.viewer.as_ref().is_some_and(|v| v.repost.is_some());
    let repost_style = if reposted { t.repost() } else { t.dim() };
    let context = post
        .context
        .as_deref()
        .map(|c| context_lines(c, width, t))
        .unwrap_or_default();
    RenderPost {
        author: Some(shared::Author {
            name: post.author.name().to_owned(),
            handle: format!("@{}", post.author.handle),
            timestamp: time,
            badges,
        }),
        counts: vec![
            shared::Count {
                symbol: heart.into(),
                value: Some(post.like_count),
                style: heart_style,
            },
            shared::Count {
                symbol: "⟳".into(),
                value: Some(post.repost_count),
                style: repost_style,
            },
            shared::Count {
                symbol: "↩".into(),
                value: Some(post.reply_count),
                style: t.dim(),
            },
        ],
        context,
        body,
        files: images,
        video,
        avatar: post
            .author
            .avatar
            .as_ref()
            .map(|u| small_avatar(u).into_owned().into()),
        ..RenderPost::default()
    }
}

/// The posts above a reply, each on one dim line: the root when the reply is
/// not directly under it, a gap when more of the thread sits in between, and
/// the parent.
pub(super) fn context_lines(c: &ReplyContext, width: usize, t: &Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if let Some(root) = &c.root {
        lines.push(ref_post_line(root, width, t));
        if c.gap {
            lines.push(Line::styled("┆ ⋮", t.dim()));
        }
    }
    lines.push(ref_post_line(&c.parent, width, t));
    lines
}

pub(super) fn ref_post_line(p: &RefPost, width: usize, t: &Theme) -> Line<'static> {
    let text = match p {
        RefPost::Post(post) => {
            let first = post.record().text.lines().next().unwrap_or("").to_string();
            format!("┆ {} @{}: {first}", post.author.name(), post.author.handle)
        }
        RefPost::NotFound { .. } => format!("┆ {}", i18n::t("(post not found)")),
        RefPost::Blocked { .. } => format!("┆ {}", i18n::t("(blocked post)")),
        RefPost::Other => format!("┆ {}", i18n::t("(post not shown)")),
    };
    Line::styled(truncate(&text, width), t.dim())
}

/// What a post carries, for a terminal that cannot show it: the number of
/// pictures and their descriptions, or the video's.
pub(super) fn media_line(embed: &Embed, width: usize, t: &Theme) -> Option<Line<'static>> {
    let media = embed.media();
    let alts = |alt: &str| {
        let alt = crate::tui::text::one_line(alt);
        (!alt.is_empty()).then_some(alt)
    };
    let text = match media.first()? {
        Media::Video { alt, .. } => match alts(alt) {
            Some(alt) => format!("▶ {}", i18n::tf("video: {}", &[&alt])),
            None => format!("▶ {}", i18n::t("video")),
        },
        Media::Image { .. } => {
            let described: Vec<String> = media
                .iter()
                .filter_map(|m| match m {
                    Media::Image { alt, .. } => alts(alt),
                    Media::Video { .. } => None,
                })
                .collect();
            let n = media.len();
            let what = if n == 1 {
                i18n::t("1 picture").to_string()
            } else {
                i18n::tf("{} pictures", &[&n.to_string()])
            };
            if described.is_empty() {
                format!("▣ {what}")
            } else {
                format!("▣ {what}: {}", described.join(" · "))
            }
        }
    };
    Some(Line::styled(truncate(&text, width), t.dim()))
}

pub(super) fn embed_lines(embed: &Embed, width: usize, t: &Theme) -> Vec<Line<'static>> {
    let dim = t.dim();
    match embed {
        Embed::External { external } => {
            let title = if external.title.is_empty() {
                &external.uri
            } else {
                &external.title
            };
            vec![
                Line::styled(truncate(&format!("🔗 {title}"), width), t.accent()),
                Line::styled(truncate(&external.uri, width), dim),
            ]
        }
        // A quote beside a picture is a recordWithMedia, and says whose
        // post it quotes just as a plain quote does.
        Embed::Record { .. } | Embed::RecordWithMedia { .. } => embed
            .quoted()
            .map(|r| quote_line(r, width, t))
            .into_iter()
            .collect(),
        Embed::Video { .. } => vec![Line::styled(format!("▶ {}", i18n::t("video")), dim)],
        Embed::Images { .. } | Embed::Other => Vec::new(),
    }
}

/// The one line a quote gets: who is quoted and the start of what they
/// wrote. A quote whose post cannot be shown says why, since a line that is
/// simply missing reads as a post that quotes nothing.
pub(super) fn quote_line(record: &serde_json::Value, width: usize, t: &Theme) -> Line<'static> {
    let kind = record
        .get("$type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let name = |p: &str| {
        record
            .pointer(p)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let text = match kind {
        "app.bsky.embed.record#viewNotFound" => {
            format!("❝ {}", i18n::t("quoted post not found"))
        }
        "app.bsky.embed.record#viewBlocked" => {
            format!(
                "❝ {}",
                i18n::t("quoted post from an account you cannot see")
            )
        }
        "app.bsky.embed.record#viewDetached" => {
            format!("❝ {}", i18n::t("quote removed by the post's author"))
        }
        "app.bsky.feed.defs#generatorView" => {
            format!("❝ {}", i18n::tf("feed: {}", &[&name("/displayName")]))
        }
        "app.bsky.graph.defs#listView" => {
            format!("❝ {}", i18n::tf("list: {}", &[&name("/name")]))
        }
        "app.bsky.graph.defs#starterPackViewBasic" => {
            format!(
                "❝ {}",
                i18n::tf("starter pack: {}", &[&name("/record/name")])
            )
        }
        _ => match record.pointer("/author/handle").and_then(|h| h.as_str()) {
            Some(handle) => {
                let said = name("/value/text");
                let first = said.lines().next().unwrap_or("");
                format!("❝ @{handle}: {first}")
            }
            None => format!("❝ {}", i18n::t("quoted post cannot be shown")),
        },
    };
    Line::styled(truncate(&text, width), t.dim())
}

/// Something drawn as one entry of a post list: a feed item, or a row of a
/// thread (indented, possibly a placeholder for a post that cannot be shown).
pub(super) trait PostRow {
    fn post(&self) -> Option<&Post>;
    /// Reply depth, drawn as indentation with guide lines.
    fn indent(&self) -> u16 {
        0
    }
    /// What to show instead of a post that is not there.
    fn placeholder(&self) -> &'static str {
        n!("(post not shown)")
    }
}

impl PostRow for Post {
    fn post(&self) -> Option<&Post> {
        Some(self)
    }
}

impl PostRow for ThreadRow {
    fn post(&self) -> Option<&Post> {
        ThreadRow::post(self)
    }
    fn indent(&self) -> u16 {
        self.depth.min(MAX_INDENT)
    }
    fn placeholder(&self) -> &'static str {
        match self.kind {
            RowKind::Blocked(_) => n!("(blocked post)"),
            _ => n!("(post not found)"),
        }
    }
}

/// Which account is viewing this list, and whether it owns keyboard focus.
pub(super) struct PostContext<'a> {
    pub(super) me: Option<&'a str>,
    pub(super) inline: bool,
}

pub(super) fn draw_posts<T: PostRow>(
    frame: &mut Frame,
    area: Rect,
    list: &mut List<T>,
    images: &mut Images,
    empty: &str,
    context: PostContext<'_>,
    t: &Theme,
) {
    if !shared::ready(
        frame,
        area,
        list.loaded,
        list.items.len(),
        list.error.as_deref(),
        (i18n::t("loading…"), i18n::t(empty), i18n::t("(R to retry)")),
        t,
    ) {
        return;
    }
    let mut state = shared::ListState::new(list.selected, list.offset);
    shared::draw_list(
        frame,
        area,
        list.items.len(),
        &mut state,
        images,
        t,
        |i| list.items[i].indent(),
        |i, width, cell| {
            let item = &list.items[i];
            let mut model = match item.post() {
                Some(post) => post_model(post, width, cell, context.me, t),
                None => RenderPost {
                    header: Line::styled(i18n::t(item.placeholder()), t.dim()),
                    ..RenderPost::default()
                },
            };
            model.depth = item.indent();
            if !context.inline {
                model.video = None;
            }
            model
        },
    );
    list.offset = state.offset;
}

pub(super) fn account_lines(p: &Profile, width: u16, t: &Theme) -> Vec<Line<'static>> {
    let width = usize::from(width.max(1));
    let mut head = vec![
        Span::styled(p.name().to_string(), Style::new().bold()),
        Span::styled(format!(" @{}", p.handle), t.dim()),
    ];
    if p.following_uri().is_some() {
        head.push(Span::styled(
            format!("  {}", i18n::t("✓ following")),
            t.accent(),
        ));
    }
    let desc = p
        .description
        .as_deref()
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .to_string();
    vec![
        truncate_line(Line::from(head), width),
        Line::styled(truncate(&desc, width), t.dim()),
    ]
}

pub(super) fn draw_accounts(
    frame: &mut Frame,
    area: Rect,
    list: &mut List<Profile>,
    images: &mut Images,
    t: &Theme,
) {
    let messages = (n!("searching…"), n!("No accounts found."));
    draw_two_line_rows(
        frame,
        area,
        list,
        images,
        messages,
        t,
        |p| p.avatar.as_deref(),
        |p, w| account_lines(p, w, t),
    );
}

/// A list whose entries are an avatar beside two lines of text.
#[expect(
    clippy::too_many_arguments,
    reason = "each list passes its own texts and how to read its entries; a struct for them would be built once per call"
)]
pub(super) fn draw_two_line_rows<T>(
    frame: &mut Frame,
    area: Rect,
    list: &mut List<T>,
    images: &mut Images,
    (loading, empty): (&str, &str),
    t: &Theme,
    avatar: impl Fn(&T) -> Option<&str>,
    lines: impl Fn(&T, u16) -> Vec<Line<'static>>,
) {
    if !shared::ready(
        frame,
        area,
        list.loaded,
        list.items.len(),
        list.error.as_deref(),
        (i18n::t(loading), i18n::t(empty), i18n::t("(R to retry)")),
        t,
    ) {
        return;
    }
    let mut state = shared::ListState::new(list.selected, list.offset);
    shared::draw_list(
        frame,
        area,
        list.items.len(),
        &mut state,
        images,
        t,
        |_| 0,
        |i, width, _| {
            let item = &list.items[i];
            let mut body = lines(item, width);
            RenderPost {
                header: body.remove(0),
                body,
                avatar: avatar(item).map(|u| small_avatar(u).into_owned().into()),
                ..Default::default()
            }
        },
    );
    list.offset = state.offset;
}
