//! One rendering contract run through every client's real API adapter.
use crate::{
    media::images::Images,
    post,
    theme::{ColorDepth, THEMES},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    layout::{Rect, Size},
    widgets::Block,
};
use ratatui_image::picker::{Picker, ProtocolType};

/// Common author display name used by the four API fixtures.
pub const NAME: &str = "Alice";
/// Common body, exercising wide emoji, CJK, wrapping and ASCII spaces.
pub const BODY: &str =
    "Wide 👩🏽‍💻 日本語の投稿 with two pictures and counts. 日本語と絵文字を含む共通の投稿です。";
/// Mock-only avatar address, never fetched by this contract.
pub const AVATAR: &str = "https://127.0.0.1:9/avatar.png";
/// Mock-only attachment addresses, never fetched by this contract.
pub const PICTURES: [&str; 2] = ["http://127.0.0.1:9/one.png", "http://127.0.0.1:9/two.png"];

/// Render a client's conversion at 80/120 columns, for every graphics mode and
/// NO_COLOR. Assert actual painted cells against one common contract. The image
/// engine has no workers, so even a malformed fixture cannot access a network.
/// Returns an error rather than panicking, so downstream tests can add context.
#[expect(
    deprecated,
    reason = "deterministic test cell size without querying a real terminal"
)]
pub fn alignment(
    mut convert: impl FnMut(u16, Option<(u16, u16)>) -> post::Post,
) -> Result<(), String> {
    for width in [80, 120] {
        for protocol in [
            None,
            Some(ProtocolType::Kitty),
            Some(ProtocolType::Sixel),
            Some(ProtocolType::Iterm2),
        ] {
            for depth in [ColorDepth::TrueColor, ColorDepth::None] {
                let theme = THEMES[0].for_depth(depth);
                let cell = protocol.map(|_| (8, 16));
                let model = convert(
                    post::content_rect(Rect::new(0, 0, width, 40), cell.is_some()).width,
                    cell,
                );
                let mut images = if let Some(protocol) = protocol {
                    let mut picker = Picker::from_fontsize((8, 16).into());
                    picker.set_protocol_type(protocol);
                    Images::idle(picker)
                } else {
                    Images::none()
                };
                let mut term = Terminal::new(TestBackend::new(width, 40))
                    .map_err(|never| -> String { match never {} })?;
                term.draw(|frame| {
                    images.begin_frame(Size::new(width, 40), theme.dim());
                    frame.render_widget(Block::new().style(theme.base()), frame.area());
                    post::draw(frame, frame.area(), &model, true, &mut images, &theme);
                })
                .map_err(|never| -> String { match never {} })?;
                let buf = term.backend().buffer();
                let text_x = if cell.is_some() { 7 } else { 3 };
                let check = |x, y, expected| -> Result<(), String> {
                    let got = buf[(x, y)].symbol();
                    if got == expected {
                        Ok(())
                    } else {
                        Err(format!(
                            "{width} {protocol:?} {depth:?} ({x},{y}): {got:?} != {expected:?}"
                        ))
                    }
                };
                check(0, 0, "▌")?;
                check(text_x, 0, "A")?;
                check(text_x, 1, "W")?;
                check(text_x + 5, 1, "👩🏽‍💻")?;
                check(text_x + 8, 1, "日")?;
                if cell.is_some() {
                    check(2, 0, "…")?;
                    let rows = crate::text::wrap(BODY, usize::from(width - text_x)).len() as u16;
                    let y = rows + 1;
                    check(text_x, y, "…")?;
                    let each = post::image_box_width(width - text_x, 2);
                    check(text_x + each + 1, y, "…")?;
                    let counts = model.stats_line().ok_or("missing counts")?.to_string();
                    let first = counts.chars().next().ok_or("empty counts")?.to_string();
                    check(text_x, y + 8, &first)?;
                    check(0, y + 9, "─")?;
                }
                for x in 1..width {
                    if buf[(x, 0)].bg != theme.base().bg.unwrap_or_default() {
                        return Err(format!("selection tinted cell {x}"));
                    }
                }
            }
        }
    }
    Ok(())
}
