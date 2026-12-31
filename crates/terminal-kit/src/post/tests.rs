use super::*;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn closed_warnings_cannot_expose_body_or_reserve_thumbnail_rows() {
    let post = Post {
        warning: Some(Warning {
            label: "CW: a long reason 日本語".into(),
            revealed: false,
            hidden: "w shows it".into(),
        }),
        body: vec![Line::raw("PRIVATE TEXT")],
        files: vec![File {
            preview: Some("https://127.0.0.1:9/private.png".into()),
            ..Default::default()
        }],
        ..Default::default()
    };
    for width in [12, 80, 120] {
        let area = Rect::new(0, 0, width, 30);
        assert!(placement(&post, area, Some((8, 16))).pictures.is_empty());
        let mut term = Terminal::new(TestBackend::new(width, 30)).unwrap();
        term.draw(|f| {
            draw(
                f,
                area,
                &post,
                true,
                &mut Images::none(),
                &crate::theme::THEMES[0],
            );
        })
        .unwrap();
        let rendered: String = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(!rendered.contains("PRIVATE"));
        assert!(rendered.contains("CW:"));
    }
}

#[test]
fn author_and_count_labels_are_sanitized_at_the_shared_boundary() {
    let post = Post {
        author: Some(Author {
            name: "Alice\x1b[31m".into(),
            handle: "@alice".into(),
            timestamp: "now".into(),
            badges: vec![],
        }),
        counts: vec![Count {
            symbol: "♡\x1b".into(),
            value: Some(3),
            style: Default::default(),
        }],
        ..Default::default()
    };
    let mut term = Terminal::new(TestBackend::new(80, 10)).unwrap();
    term.draw(|f| {
        draw(
            f,
            f.area(),
            &post,
            true,
            &mut Images::none(),
            &crate::theme::THEMES[0],
        );
    })
    .unwrap();
    assert!(
        term.backend()
            .buffer()
            .content
            .iter()
            .all(|c| !c.symbol().contains('\x1b'))
    );
}

#[expect(deprecated, reason = "fixed test geometry without terminal queries")]
fn graphics() -> Images {
    let mut picker = ratatui_image::picker::Picker::from_fontsize((8, 16).into());
    picker.set_protocol_type(ratatui_image::picker::ProtocolType::Halfblocks);
    Images::idle(picker)
}

fn sample() -> Post {
    Post {
        author: Some(Author {
            name: "Alice".into(),
            handle: "@alice".into(),
            ..Default::default()
        }),
        avatar: Some(Avatar {
            url: "https://127.0.0.1:9/avatar.png".into(),
            https_only: true,
        }),
        body: vec![Line::raw("body")],
        files: vec![File {
            preview: Some("http://127.0.0.1:9/picture.png".into()),
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn clipped_posts_draw_fitting_avatars_and_only_pictures_with_two_rows() {
    let post = sample();
    for rows in 1u16..=10 {
        let mut images = graphics();
        images.seed_picture("https-only:https://127.0.0.1:9/avatar.png", (4, 2).into());
        let remaining = rows.saturating_sub(2u16).min(8);
        if remaining >= 2 {
            images.seed_picture("http://127.0.0.1:9/picture.png", (36, remaining).into());
        }
        let mut term = Terminal::new(TestBackend::new(80, 14)).unwrap();
        term.draw(|f| {
            draw(
                f,
                Rect::new(0, 1, 80, rows),
                &post,
                true,
                &mut images,
                &crate::theme::THEMES[0],
            );
        })
        .unwrap();
        let buf = term.backend().buffer();
        assert_eq!(
            buf[(2, 1)].bg,
            if rows >= 2 {
                ratatui::style::Color::Rgb(0, 0, 0)
            } else {
                // No avatar fits: the cell keeps the selected post's tint.
                crate::chrome::selection(&crate::theme::THEMES[0]).unwrap()
            },
            "avatar at {rows} rows"
        );
        assert_eq!(
            buf[(7, 3)].bg,
            if remaining >= 2 {
                ratatui::style::Color::Rgb(0, 0, 0)
            } else if rows >= 3 {
                // Inside the selected post, without a picture: its tint.
                crate::chrome::selection(&crate::theme::THEMES[0]).unwrap()
            } else {
                ratatui::style::Color::Reset
            },
            "picture at {rows} rows"
        );
        if remaining < 2 {
            assert_eq!(
                buf[(7, 3)].symbol(),
                " ",
                "no picture placeholder below the two-row limit"
            );
        }
        if remaining >= 2 {
            assert_eq!(
                buf[(42, 2 + remaining)].bg,
                ratatui::style::Color::Rgb(0, 0, 0),
                "fitted picture's last cell"
            );
        }
        assert_eq!(
            buf[(7, 1 + rows)].symbol(),
            " ",
            "nothing below the post area"
        );
    }
}

#[test]
fn missing_avatar_initial_uses_theme_colors_reverse_video_and_text_gutter() {
    use crate::theme::{ColorDepth, THEMES};
    let mut post = sample();
    post.avatar = None;
    for depth in [ColorDepth::TrueColor, ColorDepth::None] {
        let theme = THEMES[0].for_depth(depth);
        for pictures in [true, false] {
            let mut images = if pictures { graphics() } else { Images::none() };
            let mut term = Terminal::new(TestBackend::new(80, 12)).unwrap();
            term.draw(|f| draw(f, f.area(), &post, true, &mut images, &theme))
                .unwrap();
            let buf = term.backend().buffer();
            let initial = &buf[(if pictures { 3 } else { 1 }, 0)];
            assert_eq!(initial.symbol(), "A");
            assert!(initial.modifier.contains(Modifier::BOLD));
            if theme.mono {
                assert!(initial.modifier.contains(Modifier::REVERSED));
            } else {
                assert!([theme.accent, theme.ok, theme.like, theme.repost].contains(&initial.bg));
                assert_eq!(initial.fg, theme.bg);
            }
            assert_eq!(buf[(if pictures { 7 } else { 3 }, 0)].symbol(), "A");
            if pictures {
                assert_eq!(buf[(2, 1)].bg, initial.bg);
            }
        }
    }
    post.body.clear();
    post.files.clear();
    assert_eq!(
        post.height(73, Some((8, 16))),
        3,
        "empty authors reserve the full avatar gutter"
    );
}

#[test]
fn initials_fall_back_to_handle_and_stay_inside_their_cells() {
    for (name, handle, expected) in [
        ("", "@bob", "B"),
        ("\x1b", "@alice", "?"),
        ("  ", "", "?"),
        ("日本語", "@alice", "日"),
        ("👋 Alice", "@alice", "A"),
    ] {
        let author = Author {
            name: name.into(),
            handle: handle.into(),
            ..Default::default()
        };
        let mut term = Terminal::new(TestBackend::new(8, 3)).unwrap();
        term.draw(|f| draw_initial(f, Rect::new(2, 0, 4, 2), &author, &crate::theme::THEMES[0]))
            .unwrap();
        assert_eq!(term.backend().buffer()[(3, 0)].symbol(), expected);
        assert_eq!(term.backend().buffer()[(6, 0)].symbol(), " ");
    }
}

#[test]
fn initial_color_follows_handle_and_narrow_text_gutters_keep_selection() {
    let theme = &crate::theme::THEMES[0];
    let mut post = sample();
    post.avatar = None;
    let mut colors = Vec::new();
    for name in ["Alice", "Changed name"] {
        post.author.as_mut().unwrap().name = name.into();
        let mut term = Terminal::new(TestBackend::new(80, 12)).unwrap();
        term.draw(|f| draw(f, f.area(), &post, true, &mut graphics(), theme))
            .unwrap();
        colors.push(term.backend().buffer()[(3, 0)].bg);
    }
    assert_eq!(
        colors[0], colors[1],
        "renaming an author keeps the handle's color"
    );
    for width in 1..=3 {
        let mut term = Terminal::new(TestBackend::new(width, 3)).unwrap();
        term.draw(|f| draw(f, f.area(), &post, true, &mut Images::none(), theme))
            .unwrap();
        assert_eq!(term.backend().buffer()[(0, 0)].symbol(), "▌");
    }
}
