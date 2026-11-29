//! Client-neutral posts and the list renderer. API adapters supply styled text;
//! terminal-kit owns columns, scrolling, media placement and selection.
use crate::{media::images::Images, theme::Theme};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use std::collections::HashMap;

/// Avatar dimensions in terminal cells.
pub const AVATAR: (u16, u16) = (4, 2);
/// Replay identity reserved for inline video, separate from the viewer.
pub const INLINE_REPLAY: u32 = u32::MAX;

/// An avatar URL and its download policy.
#[derive(Clone, Debug)]
pub struct Avatar {
    /// Exact image address (adapters may choose a server's thumbnail).
    pub url: String,
    /// Require HTTPS and prohibit redirects, for metadata supplied by relays.
    pub https_only: bool,
}
impl From<String> for Avatar {
    fn from(url: String) -> Self {
        Self {
            url,
            https_only: false,
        }
    }
}

/// Media represented by a picture or a video preview.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Image or video thumbnail address; absent for files without a preview.
    pub preview: Option<String>,
    /// Accessible description supplied by the author.
    pub alt: String,
    /// Original media kind, such as image, video or audio.
    pub kind: String,
    /// Original pixel dimensions, if supplied by the server.
    pub aspect: Option<(u32, u32)>,
}

/// An author's presentation, independent of the service's account identifier.
#[derive(Clone, Debug, Default)]
pub struct Author {
    /// Display name, including custom emoji placeholder cells.
    pub name: String,
    /// Display handle, including its prefix when the service uses one.
    pub handle: String,
    /// Formatted timestamp in the user's locale/time zone.
    pub timestamp: String,
    /// Reply, following and visibility badges after the identity.
    pub badges: Vec<Span<'static>>,
}

/// A count available on this service (missing counts are omitted).
#[derive(Clone, Debug)]
pub struct Count {
    /// Service's symbol, for example a star, heart, repost or reply.
    pub symbol: String,
    /// Server's numeric value; None for a local-only mark.
    pub value: Option<u64>,
    /// Style for the viewer's active like/repost state.
    pub style: ratatui::style::Style,
}

/// A warning and the current reveal state. The adapter supplies translated text.
#[derive(Clone, Debug)]
pub struct Warning {
    /// Warning label and reason.
    pub label: String,
    /// Whether body and attachments may be displayed.
    pub revealed: bool,
    /// Instructions and optional character/file counts while hidden.
    pub hidden: String,
}

/// A post's client-neutral presentation. Lines retain spans for mentions,
/// links, hashtags, MFM, polls, cards and reaction labels. Adapters translate
/// vocabulary and redact closed warnings before supplying the body.
#[derive(Clone, Debug, Default)]
pub struct Post {
    /// Author identity; absent for notification summaries and unavailable posts.
    pub author: Option<Author>,
    /// Content warning state. Closed warnings redact body and files in the renderer.
    pub warning: Option<Warning>,
    /// Available numeric counts in display order.
    pub counts: Vec<Count>,
    /// Reaction labels, including custom emoji cells, after the counts.
    pub reactions: Vec<Span<'static>>,
    /// Reply/repost context above the author.
    pub context: Vec<Line<'static>>,
    /// Author name, handle, timestamp and client-specific badges.
    pub header: Line<'static>,
    /// Text, warning, quote, card and poll lines, in reading order.
    pub body: Vec<Line<'static>>,
    /// Author picture and its transport policy.
    pub avatar: Option<Avatar>,
    /// Files in attachment order. Closed warnings supply no files.
    pub files: Vec<File>,
    /// Counts the server supplies, with optional reaction spans.
    pub stats: Option<Line<'static>>,
    /// Custom emoji URLs in the order their placeholder cells appear.
    pub emoji: Vec<String>,
    /// Optional playlist played only while this row owns focus.
    pub video: Option<String>,
    /// Thread depth, in two-cell steps.
    pub depth: u16,
    /// Emphasize a thread's original focus without changing selection.
    pub focus: bool,
}

/// Text column after the selection gutter and optional avatar column.
pub fn content_rect(area: Rect, pictures: bool) -> Rect {
    let left = if pictures { 7 } else { 3 };
    Rect {
        x: area.x + left.min(area.width),
        width: area.width.saturating_sub(left),
        ..area
    }
}

/// Width of each image in a row of up to four pictures.
pub fn image_box_width(width: u16, count: u16) -> u16 {
    if count == 0 || width < count {
        return 0;
    }
    ((width - (count - 1)) / count).min(36)
}

/// Preserve image aspect ratio, reserving 3–12 rows (8 if unknown).
pub fn image_rows(aspect: Option<(u32, u32)>, width: u16, cell: (u16, u16)) -> u16 {
    let Some((w, h)) = aspect.filter(|(w, h)| *w > 0 && *h > 0) else {
        return 8;
    };
    let pixels = u64::from(width) * u64::from(cell.0.max(1)) * u64::from(h) / u64::from(w);
    pixels.div_ceil(u64::from(cell.1.max(1))).clamp(3, 12) as u16
}

impl Post {
    fn previews(&self) -> impl Iterator<Item = &File> {
        // A selected clip without a server thumbnail still needs one box.
        let fallback = self.video.is_some() && self.files.iter().all(|f| f.preview.is_none());
        self.files
            .iter()
            .filter(move |f| {
                (f.preview.is_some()
                    || (fallback && (f.kind.starts_with("video") || f.kind == "gifv")))
                    && self.warning.as_ref().is_none_or(|w| w.revealed)
            })
            .take(if fallback { 1 } else { 4 })
    }
    /// Form the author row, with a summary header for notifications/placeholders.
    pub(crate) fn header_line(&self, theme: &Theme) -> Line<'static> {
        let Some(a) = &self.author else {
            return self.header.clone();
        };
        let mut spans = vec![Span::styled(
            a.name.clone(),
            ratatui::style::Style::new().bold(),
        )];
        if !a.handle.is_empty() {
            spans.push(Span::styled(format!(" {}", a.handle), theme.dim()));
        }
        spans.push(Span::styled(format!(" · {}", a.timestamp), theme.dim()));
        spans.extend(a.badges.clone());
        Line::from(spans)
    }
    /// Counts and reactions, or a preformatted summary for a notification.
    pub(crate) fn stats_line(&self) -> Option<Line<'static>> {
        if self.counts.is_empty() {
            return self.stats.clone();
        }
        let mut spans = Vec::new();
        for c in &self.counts {
            if !spans.is_empty() {
                spans.push(Span::raw("   "));
            }
            let text = match c.value {
                Some(n) => format!("{} {n}", c.symbol),
                None => c.symbol.clone(),
            };
            spans.push(Span::styled(text, c.style));
        }
        spans.extend(self.reactions.clone());
        Some(Line::from(spans))
    }
    fn picture_rows(&self, width: u16, cell: Option<(u16, u16)>) -> u16 {
        let Some(cell) = cell else {
            return 0;
        };
        let each = image_box_width(width, self.previews().count() as u16);
        if each == 0 {
            return 0;
        }
        self.previews()
            .map(|f| image_rows(f.aspect, each, cell))
            .max()
            .unwrap_or(0)
    }
    fn hidden_body(&self, width: u16) -> Option<Vec<String>> {
        let warning = self.warning.as_ref().filter(|w| !w.revealed)?;
        let mut lines = crate::text::wrap(&warning.label, usize::from(width.max(1)));
        if !warning.hidden.is_empty() {
            lines.push(crate::text::truncate(&warning.hidden, usize::from(width)));
        }
        Some(lines)
    }
    fn body_rows(&self, width: u16) -> usize {
        self.hidden_body(width)
            .map_or(self.body.len(), |lines| lines.len())
    }
    /// Rows occupied by text, pictures, counts and the trailing separator.
    pub(crate) fn height(&self, width: u16, cell: Option<(u16, u16)>) -> u16 {
        let text = self
            .context
            .len()
            .saturating_add(1)
            .saturating_add(self.body_rows(width))
            .min(usize::from(u16::MAX - 20)) as u16;
        let content = text
            + self.picture_rows(width, cell)
            + u16::from(self.stats.is_some() || !self.counts.is_empty());
        // An author without a picture still gets the gutter, for the placeholder.
        let avatar = if cell.is_some() && (self.avatar.is_some() || self.author.is_some()) {
            self.context.len() as u16 + AVATAR.1
        } else {
            0
        };
        content.max(avatar).saturating_add(1)
    }
}

/// A post's exact cells, also usable by layout contract tests without downloads.
#[derive(Debug, Clone)]
pub struct Placement {
    /// Avatar box, below reply/repost context.
    pub avatar: Rect,
    /// Text column, including context and counts.
    pub text: Rect,
    /// Thumbnail boxes, in attachment order.
    pub pictures: Vec<Rect>,
    /// Counts row, following pictures.
    pub counts: Rect,
    /// Selection bar, excluding the separator.
    pub selection: Rect,
}

/// Compute all post coordinates from the same geometry used to paint it.
pub fn placement(post: &Post, area: Rect, cell: Option<(u16, u16)>) -> Placement {
    let mut text = content_rect(area, cell.is_some());
    let indent = post
        .depth
        .saturating_mul(2)
        .min(text.width.saturating_sub(1));
    text.x += indent;
    text.width = text.width.saturating_sub(indent);
    let height = post.height(text.width, cell);
    let y = area
        .y
        .saturating_add((post.context.len() + 1 + post.body_rows(text.width)) as u16);
    let rows = post.picture_rows(text.width, cell);
    let count = post.previews().count() as u16;
    let each = image_box_width(text.width, count);
    let pictures = if rows > 0 {
        (0..count)
            .map(|i| Rect::new(text.x + i * (each + 1), y, each, rows))
            .collect()
    } else {
        vec![]
    };
    Placement {
        avatar: Rect::new(
            area.x.saturating_add(2 + indent),
            area.y.saturating_add(post.context.len() as u16),
            AVATAR.0,
            AVATAR.1,
        )
        .intersection(area),
        text,
        pictures,
        counts: Rect::new(
            text.x,
            y.saturating_add(rows),
            text.width,
            u16::from(post.stats.is_some() || !post.counts.is_empty()),
        )
        .intersection(area),
        selection: Rect::new(
            area.x,
            area.y,
            1.min(area.width),
            height.saturating_sub(1).min(area.height),
        ),
    }
}

/// Paint a post, sharing the same cells across kitty, sixel, iTerm2 and text mode.
pub(crate) fn draw(
    frame: &mut Frame,
    area: Rect,
    post: &Post,
    selected: bool,
    images: &mut Images,
    theme: &Theme,
) {
    let cell = images.shows().then(|| images.cell_size());
    let p = placement(post, area, cell);
    let height = post.height(p.text.width, cell);
    crate::chrome::post(frame, area, height, selected, theme);
    for level in 0..post.depth {
        let x = area.x.saturating_add(2 + level.saturating_mul(2));
        if x >= p.text.x {
            break;
        }
        frame.render_widget(
            Paragraph::new(vec![Line::raw("│"); usize::from(p.selection.height)])
                .style(theme.dim()),
            Rect::new(x, area.y, 1, p.selection.height).intersection(area),
        );
    }
    let whole = height <= area.height;
    // The avatar is drawn whenever its own cells are on screen, even when the
    // rest of the post is cut off at the edge of the list.
    let avatar_fits = p.avatar.width == AVATAR.0 && p.avatar.height == AVATAR.1;
    if avatar_fits && cell.is_some() {
        match (&post.avatar, &post.author) {
            (Some(avatar), _) if avatar.https_only => {
                images.draw_https(frame, p.avatar, &avatar.url);
            }
            (Some(avatar), _) => images.draw(frame, p.avatar, &avatar.url),
            (None, Some(author)) => draw_initial(frame, p.avatar, author, theme),
            (None, None) => {}
        }
    } else if cell.is_none()
        && let Some(author) = &post.author
    {
        let initial = Rect::new(
            p.text.x.saturating_sub(2).max(area.x.saturating_add(1)),
            p.avatar.y,
            2,
            1,
        )
        .intersection(area);
        if !initial.is_empty() {
            draw_initial(frame, initial, author, theme);
        }
    }
    let header = crate::view::truncate_line(post.header_line(theme), usize::from(p.text.width));
    let hidden = post.hidden_body(p.text.width).map(|lines| {
        lines
            .into_iter()
            .map(|s| Line::styled(s, theme.dim()))
            .collect::<Vec<_>>()
    });
    let body = hidden.as_ref().unwrap_or(&post.body);
    let lines = post.context.iter().chain([&header]).chain(body);
    for (y, line) in (p.text.y..p.text.bottom()).zip(lines) {
        let mut line = line.clone();
        if post.focus {
            line.style = line.style.bold();
        }
        frame
            .buffer_mut()
            .set_line(p.text.x, y, &line, p.text.width);
    }
    // A post cut off at the bottom of the list still shows its pictures,
    // fitted into the rows left on screen, rather than a blank where they go.
    // Fewer than two rows would be too small to recognize anything.
    let picture_rows = p.pictures.first().map_or(0, |first| {
        first.height.min(area.bottom().saturating_sub(first.y))
    });
    if let Some(first) = p.pictures.first()
        && (whole || picture_rows >= 2)
    {
        let urls: Vec<_> = post.previews().filter_map(|f| f.preview.clone()).collect();
        draw_media(
            frame,
            Rect {
                x: p.text.x,
                width: p.text.width,
                height: picture_rows,
                ..*first
            },
            &urls,
            if selected {
                post.video
                    .as_deref()
                    .filter(|url| images.inline_selected(url))
            } else {
                None
            },
            images,
        );
    }
    if let Some(stats) = post.stats_line() {
        frame.render_widget(
            crate::view::truncate_line(stats, usize::from(p.counts.width)),
            p.counts,
        );
    }
    crate::emoji::draw_emoji_cells(frame, p.text, &post.emoji, images);
}

/// Stand in for a missing avatar: the first letter of the name on a block, so
/// an author without a picture does not look like a picture that failed. The
/// color is picked from the theme by the handle, so it stays the same for a
/// person across screens; a monochrome theme uses reverse video.
fn draw_initial(frame: &mut Frame, area: Rect, author: &Author, theme: &Theme) {
    use unicode_segmentation::UnicodeSegmentation;
    let source = if author.name.trim().is_empty() {
        author.handle.trim_start_matches('@')
    } else {
        author.name.trim()
    };
    let source = crate::text::drawable(source);
    let source = source.trim();
    let initial = source
        .graphemes(true)
        .find(|g| g.chars().any(char::is_alphanumeric))
        .or_else(|| source.graphemes(true).find(|g| crate::text::cells(g) > 0))
        .unwrap_or("?")
        .to_uppercase();
    let style = if theme.mono {
        Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        let colors = [theme.accent, theme.ok, theme.like, theme.repost];
        let hash = author
            .handle
            .bytes()
            .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
        Style::new()
            .bg(colors[hash as usize % colors.len()])
            .fg(theme.bg)
            .add_modifier(Modifier::BOLD)
    };
    let buf = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(c) = buf.cell_mut((x, y)) {
                c.set_symbol(" ");
                c.set_style(style);
            }
        }
    }
    let width = unicode_width::UnicodeWidthStr::width(initial.as_str()) as u16;
    let x = area.x + area.width.saturating_sub(width) / 2;
    buf.set_stringn(x, area.y, &initial, usize::from(area.width), style);
}

/// Mutable list position, independent of any client's API collection.
#[derive(Debug, Default)]
pub struct ListState {
    /// Selected item index.
    pub selected: usize,
    /// First visible item index.
    pub offset: usize,
}

/// Render only the visible posts and a small look-ahead window. The adapter
/// receives the available text width and graphics cell size. Its depth must
/// match `depth`, so measuring and drawing use identical wrapping widths.
#[expect(
    clippy::too_many_arguments,
    reason = "list geometry and adapters have independent lifetimes"
)]
pub fn draw_list(
    frame: &mut Frame,
    area: Rect,
    len: usize,
    state: &mut ListState,
    images: &mut Images,
    theme: &Theme,
    depth: impl Fn(usize) -> u16,
    mut convert: impl FnMut(usize, u16, Option<(u16, u16)>) -> Post,
) {
    crate::mouse::record(area, crate::mouse::Target::List);
    if len == 0 || area.is_empty() {
        return;
    }
    let cell = images.shows().then(|| images.cell_size());
    let content = content_rect(area, cell.is_some());
    let width = |i| {
        content.width.saturating_sub(
            depth(i)
                .saturating_mul(2)
                .min(content.width.saturating_sub(1)),
        )
    };
    let mut cache = HashMap::new();
    let selected = state.selected.min(len - 1);
    let inline = images.inline_url().map(str::to_string);
    let mut convert = |i, width, cell| {
        let mut post = convert(i, width, cell);
        if i != selected || post.video.as_deref() != inline.as_deref() {
            post.video = None;
        }
        post
    };
    state.offset = crate::view::scroll_offset(selected, state.offset, len, area.height, |i| {
        cache
            .entry(i)
            .or_insert_with(|| convert(i, width(i), cell))
            .height(width(i), cell)
    });
    let mut y = area.y;
    let mut below = state.offset;
    for i in state.offset..len {
        if y >= area.bottom() {
            break;
        }
        let post = cache.entry(i).or_insert_with(|| convert(i, width(i), cell));
        let h = post.height(width(i), cell);
        let visible = h.min(area.bottom() - y);
        below = if visible == h { i + 1 } else { i };
        crate::mouse::record(
            Rect {
                y,
                height: visible,
                ..area
            },
            crate::mouse::Target::Item { index: i, selected },
        );
        draw(
            frame,
            Rect {
                y,
                height: visible,
                ..area
            },
            post,
            i == selected,
            images,
            theme,
        );
        y = y.saturating_add(h);
    }
    if cell.is_none() {
        return;
    }
    for i in below..len.min(below.saturating_add(4)) {
        let post = cache.entry(i).or_insert_with(|| convert(i, width(i), cell));
        if let Some(a) = &post.avatar
            && !a.https_only
        {
            images.prefetch(&a.url, AVATAR.0, AVATAR.1);
        }
        let each = image_box_width(width(i), post.previews().count() as u16);
        let rows = post.picture_rows(width(i), cell);
        for f in post.previews() {
            if let Some(url) = &f.preview {
                images.prefetch(url, each, rows);
            }
        }
    }
}

/// Draw a row of thumbnails, with focused inline video replacing its preview.
/// Prefetch keeps kitty's initial thumbnail transmission out of the video cells.
pub(crate) fn draw_media(
    frame: &mut Frame,
    area: Rect,
    urls: &[String],
    playlist: Option<&str>,
    images: &mut Images,
) {
    if let Some(playlist) = playlist {
        let width = image_box_width(area.width, 1);
        for url in urls {
            images.prefetch(url, width, area.height);
        }
        images.draw_video(frame, Rect { width, ..area }, playlist, INLINE_REPLAY);
        if images.video_shown() {
            return;
        }
    }
    let each = image_box_width(area.width, urls.len() as u16);
    if each == 0 {
        return;
    }
    for (i, url) in urls.iter().enumerate() {
        images.draw(
            frame,
            Rect {
                x: area.x + i as u16 * (each + 1),
                width: each,
                ..area
            },
            url,
        );
    }
}

impl ListState {
    /// Preserve a client's selection and current scroll anchor.
    pub fn new(selected: usize, offset: usize) -> Self {
        Self { selected, offset }
    }
}

/// Draw a loading/empty/error message and return whether a list has rows to draw.
/// The caller translates the loading, empty and retry labels.
pub fn ready(
    frame: &mut Frame,
    area: Rect,
    loaded: bool,
    len: usize,
    error: Option<&str>,
    labels: (&str, &str, &str),
    theme: &Theme,
) -> bool {
    if loaded && len > 0 {
        return true;
    }
    let (text, style) = if !loaded {
        (format!(" {}", labels.0), theme.dim())
    } else if let Some(error) = error {
        (format!(" {error}  {}", labels.2), theme.error())
    } else {
        (format!(" {}", labels.1), theme.dim())
    };
    frame.render_widget(
        Paragraph::new(
            crate::text::wrap(&text, usize::from(area.width))
                .into_iter()
                .map(Line::from)
                .collect::<Vec<_>>(),
        )
        .style(style),
        area,
    );
    false
}

#[cfg(test)]
mod tests;
