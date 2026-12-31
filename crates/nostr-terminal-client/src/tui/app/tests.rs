use super::*;
use crate::tui::worker::Target;
use crate::{
    api::{event::Event, relay::Outcome},
    error::Error,
    tui::worker::Page,
};
use k256::schnorr::SigningKey;

fn fixture() -> (App, Event) {
    let note = Event::sign(
        &SigningKey::from_slice(&[1; 32]).unwrap(),
        100,
        1,
        vec![],
        "hello 猫".into(),
    )
    .unwrap();
    let mut app = App::new(
        note.pubkey.clone(),
        2,
        Settings::default(),
        ColorDepth::TrueColor,
    );
    app.language = "en";
    app.lists[0].notes.push(note.clone());
    app.lists[0].loaded = true;
    (app, note)
}
fn key(app: &mut App, code: KeyCode) -> Vec<Job> {
    app.key(KeyEvent::from(code))
}
fn ch(app: &mut App, c: char) -> Vec<Job> {
    key(app, KeyCode::Char(c))
}
fn send(app: &mut App) -> Vec<Job> {
    app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
}
fn written(seq: u64) -> Answer {
    Answer::Written(
        seq,
        Ok(Outcome {
            value: 1,
            answered: 1,
            warnings: vec![],
        }),
    )
}

#[test]
fn draft_enter_paste_cancel_and_empty_send_never_publish() {
    let (mut app, _) = fixture();
    assert!(ch(&mut app, 'n').is_empty());
    assert!(send(&mut app).is_empty());
    app.paste("draft q\n猫");
    assert!(key(&mut app, KeyCode::Enter).is_empty());
    assert!(ch(&mut app, 'l').is_empty());
    assert!(!app.quit);
    assert!(key(&mut app, KeyCode::Esc).is_empty());
    assert!(app.overlay.is_none());
    assert!(app.pending.is_empty());
}

#[test]
fn new_post_only_ctrl_s_submits_and_failed_send_preserves_editor() {
    let (mut app, _) = fixture();
    ch(&mut app, 'n');
    app.paste("hello\n世界");
    let jobs = send(&mut app);
    let Job::Write { seq, event } = &jobs[0] else {
        panic!()
    };
    assert_eq!(event.kind, 1);
    assert_eq!(event.content, "hello\n世界");
    assert!(event.tags.is_empty());
    assert!(send(&mut app).is_empty());
    app.answer(Answer::Written(
        *seq,
        Err(Error::network("no relay accepts")),
    ));
    assert!(
        matches!(&app.overlay, Some(Overlay::Compose { text, sending: None, .. }) if text.text() == "hello\n世界")
    );
    let jobs = send(&mut app);
    let Job::Write { seq, .. } = jobs[0] else {
        panic!()
    };
    app.answer(written(seq));
    assert!(app.overlay.is_none());
    assert_eq!(app.message, "Sent");
}

#[test]
fn reply_and_nested_reply_carry_nip10_root_reply_and_participants() {
    let (mut app, note) = fixture();
    ch(&mut app, 'r');
    app.paste("reply");
    let jobs = send(&mut app);
    let Job::Write { event, .. } = &jobs[0] else {
        panic!()
    };
    assert_eq!(
        event.tags,
        vec![vec!["e", &note.id, "", "root"], vec!["p", &note.pubkey]]
    );
    let parent = Event::sign(
        &SigningKey::from_slice(&[2; 32]).unwrap(),
        101,
        1,
        event.tags.clone(),
        "parent".into(),
    )
    .unwrap();
    let nested = note::draft(1, "nested".into(), Some(&parent));
    assert_eq!(nested.tags[0], vec!["e", &note.id, "", "root"]);
    assert_eq!(nested.tags[1], vec!["e", &parent.id, "", "reply"]);
    assert!(nested.tags.contains(&vec!["p".into(), note.pubkey]));
    assert!(nested.tags.contains(&vec!["p".into(), parent.pubkey]));
}

#[test]
fn reactions_are_optimistic_and_no_acceptance_rolls_back_even_after_switching_tabs() {
    for (c, kind) in [('l', 7), ('b', 6)] {
        let (mut app, note) = fixture();
        let jobs = ch(&mut app, c);
        let Job::Write { seq, event } = &jobs[0] else {
            panic!()
        };
        assert_eq!(event.kind, kind);
        if kind == 7 {
            assert_eq!(event.content, "+");
            assert_eq!(event.tags.last().unwrap(), &vec!["k", "1"]);
        } else {
            assert_eq!(serde_json::from_str::<Event>(&event.content).unwrap(), note);
        }
        assert_eq!(
            event.tags[0],
            if kind == 6 {
                vec!["e", &note.id, ""]
            } else {
                vec!["e", &note.id]
            }
        );
        assert_eq!(event.tags[1], vec!["p", &note.pubkey]);
        assert!(app.marks.contains(&(note.id.clone(), kind)));
        assert!(ch(&mut app, c).is_empty());
        ch(&mut app, '2');
        app.answer(Answer::Written(
            *seq,
            Ok(Outcome {
                value: 0,
                answered: 0,
                warnings: vec![],
            }),
        ));
        assert!(!app.marks.contains(&(note.id.clone(), kind)));
        ch(&mut app, '1');
        let retry = ch(&mut app, c);
        let Job::Write { seq, .. } = retry[0] else {
            panic!()
        };
        app.answer(written(seq));
        assert!(app.marks.contains(&(note.id, kind)));
    }
}

#[test]
fn independent_concurrent_reactions_do_not_rollback_each_other() {
    let (mut app, note) = fixture();
    let likes = ch(&mut app, 'l');
    let boosts = ch(&mut app, 'b');
    let Job::Write { seq: like, .. } = likes[0] else {
        panic!()
    };
    let Job::Write { seq: boost, .. } = boosts[0] else {
        panic!()
    };
    app.answer(written(boost));
    app.answer(Answer::Written(like, Err(Error::network("rejected"))));
    assert_eq!(app.marks, HashSet::from([(note.id, 6)]));
}

#[test]
fn tabs_thread_stack_paging_and_stale_answers() {
    let (mut app, note) = fixture();
    assert!(matches!(
        &ch(&mut app, '2')[0],
        Job::Load {
            target: Target::Tab(Tab::Notifications),
            count: 20,
            ..
        }
    ));
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.tab, Tab::Profile);
    key(&mut app, KeyCode::BackTab);
    assert_eq!(app.tab, Tab::Notifications);
    ch(&mut app, '1');
    app.lists[0].more = true;
    let jobs = ch(&mut app, 'G');
    let Job::Load { seq, count, .. } = jobs[0] else {
        panic!()
    };
    assert_eq!(count, 20);
    assert!(ch(&mut app, 'j').is_empty());
    app.answer(Answer::Loaded(
        seq,
        Ok(Outcome {
            answered: 1,
            warnings: vec!["NOTICE test".into()],
            value: Page {
                notes: vec![note.clone()],
                profile: None,
                more: false,
                append: false,
                until: Some(100),
                boundary: 1,
            },
        }),
    ));
    assert!(!app.lists[0].more);
    assert_eq!(app.answered, 1);
    assert_eq!(app.message, "NOTICE test");
    assert!(ch(&mut app, 'G').is_empty());
    let jobs = ch(&mut app, 'v');
    let Job::Load {
        seq,
        target: Target::Thread(ref selected),
        ..
    } = jobs[0]
    else {
        panic!()
    };
    assert_eq!(selected, &note);
    assert_eq!(app.threads.len(), 1);
    key(&mut app, KeyCode::Esc);
    app.answer(Answer::Loaded(seq, Err(Error::network("stale"))));
    assert_ne!(app.message, "stale");
    assert!(app.threads.is_empty());
}

#[test]
fn theme_preview_cancel_settings_language_and_copy() {
    let (mut app, note) = fixture();
    let original = app.theme;
    ch(&mut app, 'T');
    ch(&mut app, 'j');
    assert_ne!(app.theme, original);
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.theme, original);
    assert!(!app.save);
    ch(&mut app, 'T');
    ch(&mut app, 'j');
    key(&mut app, KeyCode::Enter);
    assert!(app.save);
    assert_eq!(app.settings.theme.as_deref(), Some(theme::THEMES[4].name));
    ch(&mut app, 's');
    ch(&mut app, 'j');
    key(&mut app, KeyCode::Enter);
    ch(&mut app, 'j');
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.language, "ja");
    key(&mut app, KeyCode::Esc);
    ch(&mut app, 'c');
    let copy = app.copy.as_ref().unwrap();
    assert!(copy.starts_with("nostr:nevent1"));
    let Identifier::Event {
        id, author, kind, ..
    } = Identifier::decode(copy.strip_prefix("nostr:").unwrap()).unwrap()
    else {
        panic!()
    };
    assert_eq!(hex::encode(id), note.id);
    assert_eq!(hex::encode(author.unwrap()), note.pubkey);
    assert_eq!(kind, Some(1));
}

#[test]
fn image_urls_and_imeta_are_http_only_and_deduplicated() {
    let (_, mut note) = fixture();
    note.content = "https://example.invalid/a.JPG?q=1 https://example.invalid/a.JPG?q=1 file:///tmp/a.png https://example.invalid/page".into();
    note.tags = vec![
        vec![
            "imeta".into(),
            "url https://example.invalid/photo".into(),
            "m image/png".into(),
        ],
        vec!["imeta".into(), "url javascript:bad".into()],
    ];
    assert_eq!(
        note::pictures(&note),
        vec![
            "https://example.invalid/a.JPG?q=1",
            "https://example.invalid/photo"
        ]
    );
}

#[test]
fn inclusive_pages_keep_selection_deduplicate_and_request_the_whole_boundary() {
    let (mut app, note) = fixture();
    let job = app.load(true).pop().unwrap();
    let Job::Load { seq, until, .. } = job else {
        panic!()
    };
    assert_eq!(until, None);
    let events: Vec<_> = (0..20)
        .map(|i| {
            Event::sign(
                &SigningKey::from_slice(&[1; 32]).unwrap(),
                100,
                1,
                vec![],
                format!("boundary {i}"),
            )
            .unwrap()
        })
        .collect();
    app.answer(Answer::Loaded(
        seq,
        Ok(Outcome {
            answered: 2,
            warnings: vec![],
            value: Page {
                notes: events.clone(),
                profile: None,
                more: true,
                append: false,
                until: Some(100),
                boundary: 20,
            },
        }),
    ));
    let job = ch(&mut app, 'G').pop().unwrap();
    let Job::Load {
        seq, until, count, ..
    } = job
    else {
        panic!()
    };
    assert_eq!(until, Some(100));
    assert_eq!(count, 40);
    let selected = app.selected().unwrap().id.clone();
    let mut more = events;
    more.push(note.clone());
    app.answer(Answer::Loaded(
        seq,
        Ok(Outcome {
            answered: 2,
            warnings: vec![],
            value: Page {
                notes: more,
                profile: None,
                more: false,
                append: true,
                until: Some(100),
                boundary: 21,
            },
        }),
    ));
    assert_eq!(app.list().notes.len(), 21);
    assert_eq!(app.selected().unwrap().id, selected);
    assert!(ch(&mut app, 'G').is_empty());
    assert_eq!(app.selected(), Some(&note));
}

#[test]
fn a_failed_thread_fetch_keeps_the_known_note_and_authorization_is_a_message() {
    let (mut app, note) = fixture();
    let job = ch(&mut app, 'v').pop().unwrap();
    let Job::Load { seq, .. } = job else { panic!() };
    app.answer(Answer::Loaded(
        seq,
        Err(Error::network("relays unavailable")),
    ));
    assert_eq!(app.selected(), Some(&note));
    app.answer(Answer::Authorize(
        "https://signer.invalid/authorize?id=test".into(),
    ));
    assert_eq!(
        app.message,
        "Remote signer authorization: https://signer.invalid/authorize?id=test"
    );
}

#[test]
fn esc_closes_the_settings_after_a_language_is_chosen() {
    let (mut app, _) = fixture();
    ch(&mut app, 's');
    ch(&mut app, 'j');
    key(&mut app, KeyCode::Enter);
    assert!(matches!(app.overlay, Some(Overlay::Languages(_))));
    ch(&mut app, 'j');
    key(&mut app, KeyCode::Enter);
    assert!(matches!(app.overlay, Some(Overlay::Settings(_))));
    assert_eq!(app.language, "ja");
    key(&mut app, KeyCode::Esc);
    assert!(app.overlay.is_none());
}

#[test]
fn warning_hides_text_and_viewer_until_explicitly_opened() {
    let (mut app, mut note) = fixture();
    note.content = "hidden secret https://example.invalid/private.png".into();
    note.tags = vec![vec!["content-warning".into(), "spoiler".into()]];
    app.lists[0].notes = vec![note.clone()];
    assert!(app.hidden(&note));
    assert!(ch(&mut app, ' ').is_empty());
    assert!(app.overlay.is_none());
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 25)).unwrap();
    terminal
        .draw(|f| crate::tui::view::draw(f, &app, &mut terminal_kit::media::images::Images::none()))
        .unwrap();
    let screen = format!("{:?}", terminal.backend().buffer());
    assert!(!screen.contains("hidden secret"));
    assert!(!screen.contains("private.png"));
    ch(&mut app, 'w');
    assert!(!app.hidden(&note));
    ch(&mut app, ' ');
    assert!(matches!(app.overlay, Some(Overlay::Pictures { .. })));
}

#[test]
fn declined_confirmations_emit_no_jobs_and_failed_profile_edits_keep_text() {
    let (mut app, _) = fixture();
    for code in ['D', 'f', 'M', 'B'] {
        assert!(ch(&mut app, code).is_empty());
        assert!(app.extra.dialog.is_some());
        assert!(ch(&mut app, 'n').is_empty());
        assert!(app.extra.dialog.is_none());
    }
    app.tab = Tab::Profile;
    app.profile = r#"{"name":"keep me"}"#.into();
    ch(&mut app, 'e');
    let jobs = app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    let Job::Task { seq, .. } = jobs[0] else {
        panic!()
    };
    app.answer(Answer::Task(seq, Err(Error::network("rejected"))));
    assert!(
        matches!(&app.extra.dialog,Some(crate::tui::extras::Dialog::Profile(editor)) if editor.fields[0].text().contains("keep me"))
    );
}

#[test]
fn quotes_use_q_tags_and_stale_extra_answers_are_discarded() {
    let (mut app, note) = fixture();
    ch(&mut app, 'Q');
    app.paste("quoted");
    let jobs = send(&mut app);
    let Job::Write { event, .. } = &jobs[0] else {
        panic!()
    };
    assert!(event.tags.iter().any(|t| t[0] == "q" && t[1] == note.id));
    assert!(!event.tags.iter().any(|t| t[0] == "e"));
    app.extra.task = Some(99);
    app.answer(Answer::Task(
        98,
        Ok(serde_json::json!({"messages":[{"text":"stale"}]})),
    ));
    assert!(app.extra.messages.is_empty());
    assert_eq!(app.extra.task, Some(99));
}

// A message typed while the Chat tab reads the conversation again keeps
// every key: only sending waits for that read to end.
#[test]
fn typing_a_message_while_the_chat_is_read_keeps_every_key() {
    let (mut app, _) = fixture();
    app.tab = Tab::Chat;
    app.extra.peer =
        Some("27f97c0733efea6a7afd71aafa9ca10982982274ced13edcdac65e5b632bb589".into());
    app.extra.task = Some(99);
    ch(&mut app, 'i');
    for c in "hi".chars() {
        ch(&mut app, c);
    }
    assert!(
        matches!(&app.extra.dialog, Some(crate::tui::extras::Dialog::Input { text, .. }) if text.text() == "hi"),
        "the keys typed during the read are kept"
    );
    assert!(send(&mut app).is_empty(), "sending waits for the read");
    assert!(app.extra.dialog.is_some());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(64))]
    #[test]
    fn random_key_sequences_keep_selection_and_render_bounds(keys in proptest::collection::vec(0u8..30,0..120),width in 1u16..140,height in 1u16..50) {
        let (mut app,_)=fixture();
        let codes=['j','k','g','G','1','2','3','4','5','n','r','Q','D','f','M','!','w','A','.','+','H','L','<','>','x','/','e','m','i','?'];
        for k in keys {
            let _jobs=ch(&mut app,codes[usize::from(k)]);
            key(&mut app,KeyCode::Esc);
            let list=app.list();proptest::prop_assert!(list.notes.is_empty()||list.selected<list.notes.len());
            let mut term=ratatui::Terminal::new(ratatui::backend::TestBackend::new(width,height)).unwrap();
            term.draw(|f|crate::tui::view::draw(f,&app,&mut terminal_kit::media::images::Images::none())).unwrap();
        }
    }
}

#[test]
fn attachment_alt_navigation_saves_each_edit_and_removes_only_selected_file() {
    let (mut app, _) = fixture();
    ch(&mut app, 'n');
    app.extra.attachments = vec![
        ("first.png".into(), String::new()),
        ("second.png".into(), String::new()),
    ];
    key(&mut app, KeyCode::Tab);
    app.paste("first alt");
    key(&mut app, KeyCode::Tab);
    app.paste("second alt");
    key(&mut app, KeyCode::BackTab);
    assert_eq!(app.extra.attachments[0].1, "first alt");
    assert_eq!(app.extra.attachments[1].1, "second alt");
    app.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL));
    key(&mut app, KeyCode::Enter);
    let jobs = send(&mut app);
    let Job::Task {
        operation: crate::tui::extras::Operation::Post(_, files),
        ..
    } = &jobs[0]
    else {
        panic!()
    };
    assert_eq!(files, &vec![("second.png".into(), "second alt".into())]);
}

#[test]
fn quote_previews_keep_warnings_folded_and_open_as_their_own_thread() {
    let (mut app, mut root) = fixture();
    let quoted = Event::sign(
        &SigningKey::from_slice(&[2; 32]).unwrap(),
        99,
        1,
        vec![vec!["content-warning".into(), "spoiler".into()]],
        "quote private text".into(),
    )
    .unwrap();
    root.tags = vec![vec!["q".into(), quoted.id.clone()]];
    app.lists[0].notes = vec![root];
    app.answer(Answer::Referenced(vec![quoted.clone()]));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 25)).unwrap();
    terminal
        .draw(|f| crate::tui::view::draw(f, &app, &mut terminal_kit::media::images::Images::none()))
        .unwrap();
    assert!(!format!("{:?}", terminal.backend().buffer()).contains("quote private text"));
    let jobs = ch(&mut app, 'V');
    assert!(matches!(&jobs[0], Job::Load { target: Target::Thread(e), .. } if e.id == quoted.id));
    assert!(app.hidden(app.selected().unwrap()));
    ch(&mut app, 'w');
    assert!(!app.hidden(app.selected().unwrap()));
}

#[test]
fn relationship_responses_cannot_replace_a_newer_action_or_another_profile() {
    let (mut app, note) = fixture();
    app.extra.author = Some(note.pubkey.clone());
    app.answer(Answer::Relationship(10, note.pubkey.clone(), true, false));
    app.answer(Answer::Relationship(9, note.pubkey.clone(), false, true));
    app.answer(Answer::Relationship(11, "another".into(), false, true));
    assert_eq!(app.extra.relationship, Some((note.pubkey, true, false)));
}

#[test]
fn accepted_reply_invalidates_read_ahead_and_late_prefetch_cannot_restore_it() {
    let (mut app, note) = fixture();
    app.extra.cache.insert(note.id.clone(), vec![note.clone()]);
    app.extra.prefetch.insert(900, note.id.clone());
    ch(&mut app, 'r');
    app.paste("new reply");
    let jobs = send(&mut app);
    let Job::Write { seq, .. } = jobs[0] else {
        panic!()
    };
    app.answer(written(seq));
    app.answer(Answer::Prefetched(
        900,
        Ok(Outcome {
            value: vec![note.clone()],
            answered: 1,
            warnings: vec![],
        }),
    ));
    let jobs = app.open_thread(note);
    assert!(matches!(
        &jobs[..],
        [Job::Load {
            target: Target::Thread(_),
            ..
        }]
    ));
    assert!(app.extra.cache.is_empty());
}

mod search;

#[test]
fn composer_status_keeps_complete_hints_at_narrow_widths() {
    let (mut app, _) = fixture();
    ch(&mut app, 'n');
    for width in [60, 80, 100] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, 24)).unwrap();
        terminal
            .draw(|f| {
                crate::tui::view::draw(f, &app, &mut terminal_kit::media::images::Images::none());
            })
            .unwrap();
        let row: String = (0..width)
            .map(|x| terminal.backend().buffer()[(x, 23)].symbol())
            .collect();
        assert!(
            row.contains("ctrl+s send") && row.contains("esc cancel") && row.contains("? help"),
            "{row}"
        );
        if width >= 80 {
            assert!(row.contains("ctrl+o attach"), "{row}");
        }
        let rest = row.replace("ctrl+s send", "").replace("ctrl+o attach", "");
        assert!(!rest.contains("ctrl"), "{row}");
    }
}

#[test]
fn avatars_keep_text_geometry_and_selection_in_every_note_list() {
    use ratatui::{Terminal, backend::TestBackend};
    use ratatui_image::picker::Picker;
    use terminal_kit::media::images::Images;
    for tab in [Tab::Home, Tab::Notifications, Tab::Profile] {
        for thread in [false, true] {
            let (mut app, event) = fixture();
            app.tab = tab;
            for list in &mut app.lists {
                list.notes = vec![event.clone()];
            }
            if thread {
                app.threads.push((event.clone(), app.lists[0].clone()));
            }
            let mut images = Images::new(Picker::halfblocks(), None).unwrap();
            let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
            terminal
                .draw(|f| crate::tui::view::draw(f, &app, &mut images))
                .unwrap();
            let absent = terminal.backend().buffer().clone();
            app.extra.metadata.insert(
                event.pubkey,
                serde_json::json!({
                    "picture": "https://127.0.0.1:9/avatar.png"
                })
                .to_string(),
            );
            terminal
                .draw(|f| crate::tui::view::draw(f, &app, &mut images))
                .unwrap();
            let loading = terminal.backend().buffer();
            // The frame takes column 0: the avatar is drawn at 3..7.
            for y in 0..30 {
                for x in [0, 1, 2].into_iter().chain(7..80) {
                    assert_eq!(
                        absent[(x, y)],
                        loading[(x, y)],
                        "avatar shifted text/selection at {x},{y}"
                    );
                }
            }
            let text_y = (0..30)
                .find(|&y| loading[(8, y)].symbol() == "h" && loading[(9, y)].symbol() == "e")
                .unwrap();
            assert_eq!(loading[(0, text_y)].symbol(), "│");
            assert_eq!(loading[(1, text_y)].symbol(), "▌");
            assert_eq!(
                loading[(8, text_y)].bg,
                terminal_kit::chrome::surface(&app.theme, 10)
            );
        }
    }
}

#[test]
fn inline_playback_setting_survives_serialization_and_reset() {
    let (mut app, _) = fixture();
    app.kitty_graphics = true;
    app.overlay = Some(Overlay::Settings(2));
    assert!(app.inline_video());
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.settings.inline_video, Some(false));
    assert!(app.save);
    let file = serde_json::to_string(&app.settings).unwrap();
    let saved: Settings = serde_json::from_str(&file).unwrap();
    assert_eq!(saved.inline_video, Some(false));
    ch(&mut app, 'x');
    assert_eq!(app.settings.inline_video, None);
}

#[test]
fn composer_and_browser_keep_the_timeline_and_browser_owns_both_hint_rows() {
    use ratatui::{Terminal, backend::TestBackend};
    use terminal_kit::media::images::Images;
    let (mut app, _) = fixture();
    ch(&mut app, 'n');
    let folder = tempfile::tempdir().unwrap();
    for browser in [false, true] {
        if browser {
            app.extra.browser = Some(terminal_kit::files::Browser::open(folder.path(), 8, true));
        }
        let mut term = Terminal::new(TestBackend::new(140, 50)).unwrap();
        term.draw(|f| crate::tui::view::draw(f, &app, &mut Images::none()))
            .unwrap();
        let rows: Vec<String> = term
            .backend()
            .buffer()
            .content
            .chunks(140)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        let screen = rows.join("\n");
        assert!(
            screen.contains("hello 猫"),
            "timeline missing behind overlay: {screen}"
        );
        if browser {
            let hints = "enter open / choose  space mark  h up  . hidden  esc cancel  ? help";
            assert_eq!(screen.matches(hints).count(), 2, "{screen}");
            assert!(rows.last().unwrap().contains(hints));
            assert!(!rows.last().unwrap().contains("ctrl+s"));
        }
    }
}

#[test]
fn viewer_uses_metadata_captions_and_only_video_has_a_replay_hint() {
    use ratatui::{Terminal, backend::TestBackend};
    use terminal_kit::media::images::Images;
    let (mut app, _) = fixture();
    for mime in ["image/png", "video/mp4"] {
        let url = "http://127.0.0.1:9/media";
        app.lists[0].notes[0].tags = vec![vec![
            "imeta".into(),
            format!("url {url}"),
            format!("m {mime}"),
            "alt A mountain view".into(),
        ]];
        app.overlay = Some(Overlay::Pictures {
            urls: vec![url.into()],
            selected: 0,
        });
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        term.draw(|f| crate::tui::view::draw(f, &app, &mut Images::none()))
            .unwrap();
        let rows: Vec<String> = term
            .backend()
            .buffer()
            .content
            .chunks(120)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        assert!(rows[0].starts_with("╭ Pictures 1/1 "));
        let screen = rows.join("\n");
        assert!(screen.contains("A mountain view"));
        assert!(!screen.contains(url));
        let footer = rows.last().unwrap();
        assert_eq!(footer.contains("r replay"), mime.starts_with("video/"));
        assert!(footer.contains("d save  esc back  ? help"));
        assert!(!footer.contains("o open"));
    }
}

#[test]
fn mouse_matches_keys_on_drawn_frames() {
    let client = terminal_kit::test_support::mouse::Client {
        new: || {
            let (mut app, note) = fixture();
            for i in 1..3 {
                let mut next = note.clone();
                next.id = format!("{i:064x}");
                app.lists[0].notes.push(next);
            }
            app
        },
        draw: |app| {
            let mut term =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
            term.draw(|f| {
                crate::tui::view::draw(f, app, &mut terminal_kit::media::images::Images::none());
            })
            .unwrap();
            term.backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect()
        },
        hits: |app| app.mouse_hits.borrow().clone(),
        key: |app, code| mouse_jobs(app.key(crossterm::event::KeyEvent::from(code))),
        mouse: |app, event| mouse_jobs(app.handle_mouse(event)),
        settings: |app| app.overlay = Some(Overlay::Settings(0)),
        mouse_row: 4,
        enabled: App::mouse_enabled,
    };
    client.check();
    client.check_columns(|app| {
        app.extra.columns = vec!["Home".into(), "Home".into()];
        app.extra.column_lists = vec![app.lists[0].clone(), app.lists[0].clone()];
        app.extra.column = Some(0);
    });
}

fn mouse_jobs(jobs: Vec<Job>) -> String {
    jobs.into_iter()
        .map(|job| match job {
            Job::Load {
                target,
                count,
                until,
                ..
            } => format!("{target:?}:{count}:{until:?}"),
            other => format!("{:?}", std::mem::discriminant(&other)),
        })
        .collect()
}

mod common_keys_tests;
