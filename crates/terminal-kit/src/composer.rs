//! Shared composer frame, editable fields and keyboard vocabulary.
use crate::{input::TextInput, theme::Theme, view};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Paragraph},
};

/// A composer command. Clients implement its service-specific effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Close the draft.
    Cancel,
    /// Submit the draft.
    Send,
    /// Open attachment selection.
    Attach,
    /// Remove the focused attachment.
    Remove,
    /// Toggle a content warning.
    Warning,
    /// Cycle visibility.
    Visibility,
    /// Cycle quote approval.
    QuotePolicy,
    /// Move to the next editable field.
    Next,
    /// Move to the previous editable field.
    Previous,
    /// An ordinary text editing event.
    Edit,
}

/// Decode existing composer shortcuts without consuming unrecognized keys.
pub fn action(key: KeyEvent) -> Action {
    use Action::*;
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Esc => Cancel,
        KeyCode::Tab => Next,
        KeyCode::BackTab => Previous,
        KeyCode::Char('s') if ctrl => Send,
        KeyCode::Char('o') if ctrl => Attach,
        KeyCode::Char('x') if ctrl => Remove,
        KeyCode::Char('w') if ctrl => Warning,
        KeyCode::Char('p') if ctrl => Visibility,
        KeyCode::Char('q') if ctrl => QuotePolicy,
        _ => Edit,
    }
}

/// Cycle the focused field, including a warning and attachment alt fields.
pub fn next_field(index: usize, count: usize, backwards: bool) -> usize {
    let count = count.max(1);
    (index.min(count - 1) + if backwards { count - 1 } else { 1 }) % count
}

/// Frame content and focus supplied by a client's draft.
pub struct Composer<'a> {
    /// Translated title, including a reply/quote recipient when appropriate.
    pub title: &'a str,
    /// Reply, quote and policy context above the fields.
    pub context: Vec<Line<'static>>,
    /// Optional warning editor.
    pub warning: Option<&'a TextInput>,
    /// Main post text.
    pub input: &'a TextInput,
    /// Whether the text editor owns focus.
    pub text_focus: bool,
    /// Whether the warning editor owns focus.
    pub warning_focus: bool,
    /// Rows requested for attachment previews and alt text.
    pub attachment_rows: u16,
}

/// Regions returned for attachment-specific presentation and limit/status text.
pub struct Regions {
    /// Space below the editor for attachment previews and alt fields.
    pub attachments: Rect,
    /// Last inner row for counts, visibility and sending state.
    pub footer: Rect,
}

/// Draw the composer, keeping at least one editable row on small screens.
/// Clients supply counts using their service's own length and byte rules.
pub fn draw(frame: &mut Frame, area: Rect, c: Composer<'_>, theme: &Theme) -> Regions {
    let cw = u16::from(c.warning.is_some());
    let outer = view::centered_rect(
        area,
        72,
        14u16.saturating_add(c.attachment_rows).saturating_add(cw),
    );
    let inner = view::draw_panel(
        frame,
        outer,
        Block::bordered()
            .title(format!(" {} ", c.title))
            .style(theme.base())
            .border_style(theme.accent()),
        Some(area.x),
    );
    let context_rows = if c.context.is_empty() {
        0
    } else {
        (c.context.len() as u16).saturating_add(1)
    }
    .min(inner.height.saturating_sub(cw + 2));
    let attachments = c
        .attachment_rows
        .min(inner.height.saturating_sub(context_rows + cw + 2));
    let [context, warning, text, attachments, footer] = Layout::vertical([
        Constraint::Length(context_rows),
        Constraint::Length(cw),
        Constraint::Min(1),
        Constraint::Length(attachments),
        Constraint::Length(1),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(c.context).style(theme.dim()), context);
    if let Some(input) = c.warning {
        frame.render_widget(Paragraph::new(" CW: ").style(theme.dim()), warning);
        let field = Rect {
            x: warning.x + 5.min(warning.width),
            width: warning.width.saturating_sub(6),
            ..warning
        };
        view::draw_single_input(frame, field, input, c.warning_focus);
    }
    let text = Rect {
        x: text.x + 1.min(text.width),
        width: text.width.saturating_sub(2),
        ..text
    };
    view::draw_multi_input(frame, text, c.input, c.text_focus);
    Regions {
        attachments,
        footer,
    }
}

/// Draw attachment name and alt editors, for clients without thumbnail editing.
/// Each item receives a name row and an input row in the available space.
pub fn alt_fields<'a>(
    frame: &mut Frame,
    area: Rect,
    fields: impl IntoIterator<Item = (&'a str, &'a TextInput, bool)>,
    label: &str,
    theme: &Theme,
) {
    for (i, (name, input, focused)) in fields.into_iter().enumerate() {
        let y = area.y.saturating_add((i as u16).saturating_mul(2));
        if y >= area.bottom() {
            break;
        }
        frame.render_widget(
            Paragraph::new(name).style(theme.accent()),
            Rect::new(area.x, y, area.width, 1),
        );
        let row = Rect::new(area.x, y.saturating_add(1), area.width, 1).intersection(area);
        let label = format!("{label}: ");
        let inset = (crate::text::cells(&label) as u16).min(row.width);
        frame.render_widget(Paragraph::new(label).style(theme.dim()), row);
        view::draw_single_input(
            frame,
            Rect {
                x: row.x + inset,
                width: row.width.saturating_sub(inset),
                ..row
            },
            input,
            focused,
        );
    }
}

/// A draft attachment's preview, without any service-specific upload state.
pub enum Preview<'a> {
    /// A local picture (including a GIF's first frame).
    Image(&'a std::path::Path),
    /// A video label and optional duration; playback belongs in the viewer.
    Video(Vec<Line<'static>>),
}

/// An attachment row and its editable accessible description.
pub struct Attachment<'a> {
    /// File name shown in the row.
    pub name: String,
    /// Optional media details after the name.
    pub detail: String,
    /// Alternative text editor.
    pub alt: &'a TextInput,
    /// Whether this alt editor owns focus.
    pub focused: bool,
    /// Picture or video representation above the row.
    pub preview: Preview<'a>,
}

/// Draw thumbnail and alt rows, retaining a summary when the terminal is short.
#[expect(
    clippy::too_many_arguments,
    reason = "translated labels and image state are supplied by the client"
)]
pub fn attachments(
    frame: &mut Frame,
    area: Rect,
    items: &[Attachment<'_>],
    previews: bool,
    labels: (&str, &str),
    more: impl Fn(usize) -> String,
    images: &mut crate::media::images::Images,
    theme: &Theme,
) {
    let n = items.len() as u16;
    let top = if area.height >= 5 + n { 5 } else { 0 };
    let rows = area.height.saturating_sub(top);
    let shown = if n > rows { rows.saturating_sub(1) } else { n };
    for (i, a) in items.iter().take(usize::from(shown)).enumerate() {
        let x = area.x + 1 + i as u16 * 15;
        if previews && top > 0 && x + 14 <= area.right() {
            let r = Rect::new(x, area.y, 14, 5);
            match &a.preview {
                Preview::Image(path) => images.draw_file(frame, r, path),
                Preview::Video(lines) => frame.render_widget(
                    Paragraph::new(lines.clone())
                        .alignment(ratatui::layout::Alignment::Center)
                        .block(Block::bordered().border_style(theme.dim())),
                    r,
                ),
            }
        }
        let row = Rect {
            y: area.y + top + i as u16,
            height: 1,
            ..area
        };
        let label = format!(
            " {} {}{}  {} ",
            i + 1,
            crate::text::truncate(&a.name, 20),
            a.detail,
            labels.0
        );
        let w = crate::text::cells(&label) as u16;
        frame.render_widget(
            Paragraph::new(label).style(if a.focused {
                theme.accent().bold()
            } else {
                theme.dim()
            }),
            row,
        );
        let field = Rect {
            x: row.x + w.min(row.width),
            width: row.width.saturating_sub(w + 1),
            ..row
        };
        if a.alt.is_empty() && !a.focused {
            frame.render_widget(Paragraph::new(labels.1).style(theme.dim()), field);
        } else {
            view::draw_single_input(frame, field, a.alt, a.focused);
        }
    }
    if n > shown {
        frame.render_widget(
            Paragraph::new(format!(" {}", more(usize::from(n - shown)))).style(theme.dim()),
            Rect {
                y: area.y + top + shown,
                height: 1,
                ..area
            },
        );
    }
}
