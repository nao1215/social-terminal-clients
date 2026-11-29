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
            )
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
        )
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
