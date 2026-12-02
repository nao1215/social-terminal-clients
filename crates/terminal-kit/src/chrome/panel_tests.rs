//! The framed main view: where the frame starts, what it leaves inside, the
//! colors it derives from each theme, and pictures placed inside it.
use super::*;
use crate::{
    media::images::Images,
    post::{self, Author, File, Post},
    theme::{ColorDepth, THEMES},
};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Size};
use ratatui_image::picker::{Picker, ProtocolType};

/// Draw the rows the clients lay out (header, rule, body, status) and frame
/// the body; return the buffer and what `panel` left inside.
fn screen(width: u16, height: u16, title: &str) -> (Buffer, Rect) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut inner = Rect::default();
    terminal
        .draw(|f| {
            f.render_widget(Block::new().style(THEMES[0].base()), f.area());
            let rule_row = Rect::new(0, 1, width, 1);
            let body = Rect::new(0, 2, width, height.saturating_sub(3));
            inner = panel(f, rule_row, body, title, &THEMES[0]);
        })
        .unwrap();
    (terminal.backend().buffer().clone(), inner)
}

#[test]
fn the_frame_starts_at_50_columns_and_12_rows_and_gives_way_below() {
    assert_eq!(PANEL_MIN, (50, 12));
    for (width, height, framed) in [
        (49, 12, false),
        (50, 12, true),
        (50, 11, false),
        (49, 11, false),
        (51, 13, true),
        (24, 8, false),
        (200, 60, true),
    ] {
        let (buf, inner) = screen(width, height, "Timeline 1/11");
        let body = Rect::new(0, 2, width, height - 3);
        if framed {
            assert_eq!(
                inner,
                Rect::new(1, 2, width - 2, height - 4),
                "{width}x{height}"
            );
            assert_eq!(buf[(0, 1)].symbol(), "╭");
            assert_eq!(buf[(width - 1, 1)].symbol(), "╮");
            assert_eq!(buf[(0, height - 2)].symbol(), "╰");
            assert_eq!(buf[(width - 1, height - 2)].symbol(), "╯");
            for y in inner.y..inner.bottom() {
                assert_eq!(buf[(0, y)].symbol(), "│");
                assert_eq!(buf[(width - 1, y)].symbol(), "│");
            }
            let top: String = (0..width).map(|x| buf[(x, 1)].symbol()).collect();
            assert!(top.starts_with("╭─ Timeline 1/11 ─"), "{top}");
            assert_eq!(buf[(3, 1)].fg, THEMES[0].accent);
            assert_eq!(buf[(1, 1)].fg, buf[(0, 1)].fg);
            assert_ne!(buf[(0, 1)].fg, THEMES[0].accent);
        } else {
            // The plain layout: the rule under the header, all rows kept.
            assert_eq!(inner, body, "{width}x{height}");
            assert_eq!(buf[(0, 1)].symbol(), "─");
            assert_eq!(buf[(0, 2)].symbol(), " ");
        }
    }
}

#[test]
fn a_long_title_is_cut_at_a_grapheme_inside_the_corners() {
    let title = "検索: 猫 👨‍👩‍👧 🇯🇵 e\u{301} and a long query 12/345";
    for width in 50..90 {
        let (buf, _) = screen(width, 14, title);
        assert_eq!(buf[(width - 1, 1)].symbol(), "╮", "{width}");
        assert_eq!(buf[(width - 2, 1)].symbol(), "─", "{width}");
        let mut x = 0;
        while x < width {
            let w = cells(buf[(x, 1)].symbol()).max(1) as u16;
            assert!(x + w <= width, "{width}: {x} {w}");
            x += w;
        }
    }
    // Control characters a server sent cannot reach the terminal.
    let (buf, _) = screen(60, 14, "Thread\x1b[31m 1/2");
    assert!(buf.content.iter().all(|c| !c.symbol().contains('\x1b')));
}

#[test]
fn the_selected_post_tint_is_visible_and_readable_in_every_theme() {
    for theme in THEMES {
        for depth in [ColorDepth::TrueColor, ColorDepth::Ansi256, ColorDepth::None] {
            let t = theme.for_depth(depth);
            let Some(tint) = selection(&t) else {
                // Only themes whose background is unknown go without.
                assert!(t.mono || t.bg == Color::Reset, "{} {depth:?}", t.name);
                continue;
            };
            assert_ne!(tint, t.bg, "{} {depth:?}", t.name);
            let (tint, bg, fg, dim) = (
                rgb(tint).unwrap(),
                rgb(t.bg).unwrap(),
                rgb(t.fg).unwrap(),
                rgb(t.dim_color()).unwrap(),
            );
            assert!(readable_on(tint, bg, fg, dim), "{} {depth:?}", t.name);
            // Every 24-bit palette keeps its text at 4:1 or more on it.
            if matches!(depth, ColorDepth::TrueColor) {
                assert!(contrast(fg, tint) >= 4.0, "{} text", t.name);
                assert!(contrast(dim, tint) >= 3.5, "{} dim", t.name);
            }
            if matches!(depth, ColorDepth::Ansi256) {
                assert!(!matches!(selection(&t), Some(Color::Rgb(..))));
            }
        }
    }
    // The light themes get one too, darker than their background.
    for name in [
        "bluesky-light",
        "catppuccin-latte",
        "github-light",
        "ayu-light",
    ] {
        let t = THEMES.iter().find(|t| t.name == name).unwrap();
        let tint = rgb(selection(t).unwrap()).unwrap();
        assert!(luminance(tint) < luminance(rgb(t.bg).unwrap()), "{name}");
    }
}

#[test]
fn author_rows_step_down_from_name_to_handle_to_time() {
    for t in THEMES.iter().filter(|t| matches!(t.bg, Color::Rgb(..))) {
        let (name, handle, time) = author_styles(t);
        assert_eq!(name.fg, Some(t.fg));
        assert!(name.add_modifier.contains(ratatui::style::Modifier::BOLD));
        let bg = rgb(t.bg).unwrap();
        let level = |s: Style| contrast(rgb(s.fg.unwrap()).unwrap(), bg);
        // Readable, and each step no louder than the one before; strictly
        // quieter wherever the palette's secondary color differs from its text.
        assert!(level(time) >= 4.5, "{}", t.name);
        assert!(level(handle) >= level(time) && level(name) >= level(handle));
        if t.dim_color() != t.fg {
            assert!(level(handle) > level(time), "{}", t.name);
            assert!(level(name) > level(handle), "{}", t.name);
        }
    }
    let (_, handle, time) = author_styles(&crate::theme::TERMINAL);
    assert_eq!((handle, time), (TERMINAL_DIM, TERMINAL_DIM));
    let (name, handle, time) = author_styles(&crate::theme::MONOCHROME);
    assert!(name.add_modifier.contains(ratatui::style::Modifier::BOLD));
    assert_eq!(handle, Style::new());
    assert!(time.add_modifier.contains(ratatui::style::Modifier::DIM));
}

const TERMINAL_DIM: Style = Style::new().fg(Color::DarkGray);

#[test]
fn a_view_name_and_position_split_only_at_a_trailing_count() {
    for (view, expected) in [
        ("Thread 1/3", ("Thread", Some("1/3"))),
        ("Home 0/0", ("Home", Some("0/0"))),
        ("検索 3/20", ("検索", Some("3/20"))),
        (
            "Timeline › Search: a 1/2 3/4",
            ("Timeline › Search: a 1/2", Some("3/4")),
        ),
        ("Thread", ("Thread", None)),
        ("1/3", ("1/3", None)),
        ("Pictures 1/x", ("Pictures 1/x", None)),
        ("Pictures /3", ("Pictures /3", None)),
        ("  Chat 2/9  ", ("Chat", Some("2/9"))),
    ] {
        assert_eq!(split_position(view), expected, "{view:?}");
    }
}

fn picture_post() -> Post {
    Post {
        author: Some(Author {
            name: "Alice".into(),
            handle: "@alice".into(),
            timestamp: "now".into(),
            badges: vec![],
        }),
        body: vec![ratatui::text::Line::raw("two pictures")],
        files: ["http://127.0.0.1:9/one.png", "http://127.0.0.1:9/two.png"]
            .into_iter()
            .map(|url| File {
                preview: Some(url.into()),
                aspect: Some((4, 3)),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// The cells of a picture: kitty's placeholders, the cell sixel and iTerm2
/// write their image from, or half blocks colored from the picture.
fn picture_at(buf: &Buffer, x: u16, y: u16, protocol: ProtocolType) -> bool {
    let symbol = buf[(x, y)].symbol();
    match protocol {
        ProtocolType::Kitty => symbol.contains('\u{10EEEE}'),
        ProtocolType::Sixel | ProtocolType::Iterm2 => symbol.contains('\x1b'),
        // The fixture is black, drawn in the cells' colors.
        ProtocolType::Halfblocks => buf[(x, y)].bg == Color::Rgb(0, 0, 0),
    }
}

#[test]
#[expect(deprecated, reason = "fixed cell size without terminal queries")]
fn pictures_in_a_framed_list_land_inside_the_frame_for_every_protocol() {
    for protocol in [
        ProtocolType::Kitty,
        ProtocolType::Sixel,
        ProtocolType::Iterm2,
        ProtocolType::Halfblocks,
    ] {
        // 30 rows show the whole post; 14 cut its pictures at the bottom edge.
        for height in [30u16, 14] {
            let width = 80;
            let model = picture_post();
            let mut picker = Picker::from_fontsize((8, 16).into());
            picker.set_protocol_type(protocol);
            let mut images = Images::idle(picker);
            images.begin_frame(Size::new(width, height), THEMES[0].dim());
            let inner = Rect::new(1, 2, width - 2, height - 4);
            let placed = post::placement(&model, inner, Some((8, 16)));
            let first = placed.pictures[0];
            let rows = first.height.min(inner.bottom() - first.y);
            for (url, rect) in model.files.iter().zip(&placed.pictures) {
                images.seed_picture(url.preview.as_deref().unwrap(), Size::new(rect.width, rows));
            }
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|f| {
                    f.render_widget(Block::new().style(THEMES[0].base()), f.area());
                    let body = Rect::new(0, 2, width, height - 3);
                    let got = panel(
                        f,
                        Rect::new(0, 1, width, 1),
                        body,
                        "Timeline 1/1",
                        &THEMES[0],
                    );
                    assert_eq!(got, inner);
                    let mut state = post::ListState::new(0, 0);
                    post::draw_list(
                        f,
                        got,
                        1,
                        &mut state,
                        &mut images,
                        &THEMES[0],
                        |_| 0,
                        |_, _, _| model.clone(),
                    );
                })
                .unwrap();
            let buf = terminal.backend().buffer();
            let label = format!("{protocol:?} {height} rows");
            // Each picture starts one cell right of the frame plus the
            // post's own gutter and avatar column, under its text.
            assert_eq!(first.x, inner.x + 7, "{label}");
            assert_eq!(first.y, inner.y + 2, "{label}");
            for rect in &placed.pictures {
                assert!(
                    picture_at(buf, rect.x, rect.y, protocol),
                    "{label}: {rect:?}"
                );
                // The picture's last column is left of the border's.
                assert!(rect.right() - 1 < width - 1, "{label}");
            }
            // The frame is whole: no picture cell replaced a border cell.
            for y in 2..height - 2 {
                assert_eq!(buf[(0, y)].symbol(), "│", "{label} left {y}");
                assert_eq!(buf[(width - 1, y)].symbol(), "│", "{label} right {y}");
            }
            for x in 1..width - 1 {
                assert_eq!(buf[(x, height - 2)].symbol(), "─", "{label} bottom {x}");
            }
            if protocol == ProtocolType::Halfblocks {
                // Drawn cell by cell: the picture's last row is whole, and a
                // cut picture ends on the frame's last inner row.
                let last = first.y + rows - 1;
                assert_eq!(last == inner.bottom() - 1, height == 14, "{label}");
                for x in first.x..first.right() {
                    assert!(picture_at(buf, x, last, protocol), "{label}");
                }
            }
        }
    }
}
