use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn press(app: &mut App, key: KeyCode) {
    app.handle_key(KeyEvent::from(key));
}

#[rstest::rstest]
#[case(
    crate::i18n::Lang::En,
    "Search",
    "Search: cats",
    "No results for \"cats\"",
    "/ search"
)]
#[case(
    crate::i18n::Lang::Ja,
    "検索",
    "検索: cats",
    "「cats」の検索結果はありません",
    "/ 検索"
)]
fn box_title_results_title_and_empty_message_are_translated(
    #[case] lang: crate::i18n::Lang,
    #[case] title: &str,
    #[case] results: &str,
    #[case] empty: &str,
    #[case] back: &str,
) {
    struct ResetLanguage;
    impl Drop for ResetLanguage {
        fn drop(&mut self) {
            crate::i18n::set(crate::i18n::Lang::En);
        }
    }
    let _reset = ResetLanguage;
    crate::i18n::set(lang);
    let (mut app, _) = App::new(Some(session()), "x");
    app.handle_event(Event::Timeline(Ok(posts(8).into())));
    app.timeline.selected = 6;
    render_text_only(&mut app, 100, 24);
    let before = format!("{:?}", app.timeline);
    press(&mut app, KeyCode::Char('/'));
    let screen = render_text_only(&mut app, 100, 24);
    assert!(screen.contains(&format!("╭ {title} ·")), "{screen}");
    assert_eq!(format!("{:?}", app.timeline), before);
    if lang == crate::i18n::Lang::En {
        assert!(
            screen.contains("Enter search  Ctrl+T posts/accounts  Esc cancel"),
            "{screen}"
        );
        assert_eq!(
            screen
                .matches("Enter search  Ctrl+T posts/accounts  Esc cancel")
                .count(),
            1,
            "{screen}"
        );
        assert!(
            screen
                .lines()
                .rev()
                .take(3)
                .any(|line| line.contains("Enter search  Ctrl+T posts/accounts  Esc cancel"))
        );
    }
    app.handle_paste("cats");
    press(&mut app, KeyCode::Enter);
    app.handle_event(Event::SearchPosts {
        query: "cats".into(),
        result: Ok(Vec::new().into()),
    });
    let screen = render_text_only(&mut app, 100, 24);
    assert!(
        screen
            .lines()
            .next()
            .unwrap()
            .contains(&format!("1 {} › {results}", i18n::t("Timeline"))),
        "{screen}"
    );
    assert!(screen.contains(empty), "{screen}");
    assert!(screen.contains(back), "{screen}");
    assert!(!screen.contains("post number"), "{screen}");
    press(&mut app, KeyCode::Esc);
    render_text_only(&mut app, 100, 24);
    assert_eq!(format!("{:?}", app.timeline), before);
}

#[test]
fn accounts_mode_is_in_the_box_title_and_cancel_preserves_post_results() {
    let (mut app, _) = App::new(Some(session()), "x");
    press(&mut app, KeyCode::Char('/'));
    app.handle_paste("cats");
    press(&mut app, KeyCode::Enter);
    app.handle_event(Event::SearchPosts {
        query: "cats".into(),
        result: Ok(posts(3).into()),
    });
    press(&mut app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL));
    let screen = render_text_only(&mut app, 100, 24);
    assert!(screen.contains("╭ Search · Accounts"), "{screen}");
    press(&mut app, KeyCode::Esc);
    let screen = render_text_only(&mut app, 100, 24);
    assert!(screen.contains("post number 0"), "{screen}");
    // The box is gone; the frame's title still names the results.
    assert!(!screen.contains("╭ Search ·"), "{screen}");
    assert!(screen.contains("╭─ Search 1/3 "), "{screen}");
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Enter);
    app.handle_event(Event::SearchActors {
        query: "cats".into(),
        result: Ok(Vec::new().into()),
    });
    let screen = render_text_only(&mut app, 100, 24);
    assert!(screen.contains("No results for \"cats\""), "{screen}");
    assert!(!screen.contains("post number"), "{screen}");
}

#[test]
fn search_failure_stays_in_status_without_covering_the_previous_list() {
    let (mut app, _) = App::new(Some(session()), "x");
    app.handle_event(Event::Timeline(Ok(posts(3).into())));
    press(&mut app, KeyCode::Char('/'));
    app.handle_paste("cats");
    press(&mut app, KeyCode::Enter);
    app.handle_event(Event::SearchPosts {
        query: "cats".into(),
        result: Err(crate::error::Error::api("search unavailable")),
    });
    let screen = render_text_only(&mut app, 100, 24);
    assert!(screen.contains("post number 0"), "{screen}");
    assert!(
        screen
            .lines()
            .last()
            .unwrap()
            .contains("search unavailable"),
        "{screen}"
    );
    assert!(!screen.contains("any key closes this"), "{screen}");
    assert!(!screen.contains("Search: cats"), "{screen}");
}

#[test]
fn search_results_use_their_supported_hints() {
    for lang in crate::i18n::ALL {
        crate::i18n::set(lang);
        for accounts in [false, true] {
            let (mut app, _) = App::new(Some(session()), "x");
            app.search.active = Some(if accounts {
                SearchMode::Accounts
            } else {
                SearchMode::Posts
            });
            let mut hints = terminal_kit::hints::search_results(accounts);
            hints.insert(hints.len() - 1, ("s", "Settings"));
            let expected: Vec<_> = hints
                .into_iter()
                .map(|(k, v)| (k, crate::i18n::t(v)))
                .collect();
            assert_eq!(crate::tui::keys::hints(&app), expected);
            let rendered = render_text_only(&mut app, 160, 24);
            for (key, word) in expected {
                assert!(
                    rendered.contains(format!("{key} {word}").trim()),
                    "{rendered}"
                );
            }
        }
    }
    crate::i18n::set(crate::i18n::Lang::En);
}
