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
                // The selected row is one wash of the theme's tint, behind
                // text and placeholders alike; NO_COLOR keeps no background.
                let tint =
                    crate::chrome::selection(&theme).unwrap_or(theme.base().bg.unwrap_or_default());
                for x in (if cell.is_some() { 1 } else { 3 })..width {
                    if buf[(x, 0)].bg != tint {
                        return Err(format!("selection tint missing at cell {x}"));
                    }
                }
            }
        }
    }
    edges(&mut convert)
}

/// Exercise clipped media and missing avatars after each client's conversion.
#[expect(deprecated, reason = "fixed test geometry without terminal queries")]
fn edges(convert: &mut impl FnMut(u16, Option<(u16, u16)>) -> post::Post) -> Result<(), String> {
    for width in [80, 120] {
        for depth in [ColorDepth::TrueColor, ColorDepth::None] {
            let theme = THEMES[0].for_depth(depth);
            let model = convert(width - 7, Some((8, 16)));
            let placed = post::placement(&model, Rect::new(0, 0, width, 40), Some((8, 16)));
            let first = *placed.pictures.first().ok_or("missing pictures")?;
            for remaining in 0..=3 {
                let rows = first.y + remaining;
                let mut picker = Picker::from_fontsize((8, 16).into());
                picker.set_protocol_type(ProtocolType::Halfblocks);
                let mut images = Images::idle(picker);
                let avatar = model.avatar.as_ref().ok_or("missing avatar")?;
                let key = if avatar.https_only {
                    format!("https-only:{}", avatar.url)
                } else {
                    avatar.url.clone()
                };
                images.seed_picture(&key, (4, 2).into());
                if remaining >= 2 {
                    for file in &model.files {
                        if let Some(url) = &file.preview {
                            images.seed_picture(url, (first.width, remaining).into());
                        }
                    }
                }
                let mut term = Terminal::new(TestBackend::new(width, 40))
                    .map_err(|never| -> String { match never {} })?;
                term.draw(|f| {
                    post::draw(
                        f,
                        Rect::new(0, 0, width, rows),
                        &model,
                        true,
                        &mut images,
                        &theme,
                    );
                })
                .map_err(|never| -> String { match never {} })?;
                let buf = term.backend().buffer();
                if buf[(2, 0)].bg != ratatui::style::Color::Rgb(0, 0, 0) {
                    return Err("clipped post lost its avatar".into());
                }
                for picture in &placed.pictures {
                    let expected = if remaining >= 2 {
                        ratatui::style::Color::Rgb(0, 0, 0)
                    } else if remaining == 1 {
                        // Inside the selected post, without its picture.
                        crate::chrome::selection(&theme).unwrap_or(ratatui::style::Color::Reset)
                    } else {
                        ratatui::style::Color::Reset
                    };
                    if buf[(picture.x, picture.y)].bg != expected {
                        return Err(format!("picture at {remaining} remaining rows"));
                    }
                    if remaining < 2 && buf[(picture.x, picture.y)].symbol() != " " {
                        return Err("picture placeholder below the two-row limit".into());
                    }
                    if remaining >= 2
                        && buf[(picture.right() - 1, rows - 1)].bg
                            != ratatui::style::Color::Rgb(0, 0, 0)
                    {
                        return Err("picture did not fit the remaining rows".into());
                    }
                    if buf[(picture.x, rows)].symbol() != " " {
                        return Err("picture escaped the viewport".into());
                    }
                }
            }
            for pictures in [false, true] {
                let cell = pictures.then_some((8, 16));
                let mut model = convert(width - if pictures { 7 } else { 3 }, cell);
                model.avatar = None;
                let mut images = if pictures {
                    Images::idle(Picker::halfblocks())
                } else {
                    Images::none()
                };
                let mut term = Terminal::new(TestBackend::new(width, 40))
                    .map_err(|never| -> String { match never {} })?;
                term.draw(|f| post::draw(f, f.area(), &model, true, &mut images, &theme))
                    .map_err(|never| -> String { match never {} })?;
                let buf = term.backend().buffer();
                let initial = &buf[(if pictures { 3 } else { 1 }, 0)];
                if initial.symbol() != "A" {
                    return Err("missing author's initial".into());
                }
                if theme.mono {
                    if !initial
                        .modifier
                        .contains(ratatui::style::Modifier::REVERSED)
                    {
                        return Err("monochrome initial needs reverse video".into());
                    }
                } else if ![theme.accent, theme.ok, theme.like, theme.repost].contains(&initial.bg)
                    || initial.fg != theme.bg
                {
                    return Err("initial must use the theme palette".into());
                }
                if buf[(if pictures { 7 } else { 3 }, 0)].symbol() != "A" {
                    return Err("initial overwrote author text".into());
                }
            }
        }
    }
    Ok(())
}
