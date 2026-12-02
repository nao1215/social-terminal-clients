//! Layout and bilingual UI text. Relay text is sanitized before drawing.
use super::{
    app::{App, Overlay, Tab},
    note,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};
use terminal_kit::{
    media::images::Images,
    text::{drawable, wrap},
    theme::THEMES,
};

pub(super) use super::keys::HELP;

pub(super) fn draw(frame: &mut Frame, app: &App, images: &mut Images) {
    let url = if app.inline_video()
        && app.overlay.is_none()
        && app.extra.dialog.is_none()
        && app.extra.browser.is_none()
    {
        app.selected()
            .filter(|n| !app.hidden(n))
            .and_then(note::video_url)
    } else {
        None
    };
    images.select_inline_video(url.as_deref());
    let hits =
        terminal_kit::mouse::HitMap::capture(frame.area(), || draw_screen(frame, app, images));
    *app.mouse_hits.borrow_mut() = hits;
    images.end_frame();
}

fn draw_screen(frame: &mut Frame, app: &App, images: &mut Images) {
    let area = frame.area();
    images.begin_frame(area.as_size(), app.theme.dim());
    frame.render_widget(Block::new().style(app.theme.base()), area);
    if area.width < 24 || area.height < 8 {
        frame.render_widget(Paragraph::new(app.t("Terminal too small")), area);
        return;
    }
    let [tabs, rule, body, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let home = if app.searching() {
        format!(
            "{} › {}",
            app.t("1 Home"),
            app.tf("Search: {}", &[&drawable(&app.search.query)])
        )
    } else {
        app.t("1 Home").into()
    };
    let unread = app.lists[1]
        .notes
        .iter()
        .filter(|n| !app.extra.seen.contains(&n.id))
        .count();
    let notifications = if unread > 0 {
        format!("{} ({unread})", app.t("2 Notifications"))
    } else {
        app.t("2 Notifications").to_owned()
    };
    let labels = [
        (Tab::Home, home.as_str()),
        (Tab::Notifications, notifications.as_str()),
        (Tab::Profile, app.t("3 Profile")),
        (Tab::Chat, app.t("4 Chat")),
    ];
    let labels = labels
        .into_iter()
        .map(|(tab, label)| {
            let active = tab == app.tab;
            let label = if active && !app.threads.is_empty() {
                format!(" {label} › {} ", app.t("Thread"))
            } else if active && tab == Tab::Profile && app.extra.author.is_some() {
                format!(" {} › {} ", app.t("Home"), app.t("Profile"))
            } else {
                format!(" {label} ")
            };
            (label, active)
        })
        .collect();
    let metadata: serde_json::Value = app
        .extra
        .metadata
        .get(&app.public)
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let account = metadata["nip05"]
        .as_str()
        .or_else(|| metadata["name"].as_str())
        .map(|s| format!("@{s}"))
        // npub is how people know a key; the hex is what events carry.
        .unwrap_or_else(|| {
            crate::output::user(&app.public)
                .ok()
                .and_then(|u| u["username"].as_str().map(str::to_owned))
                .unwrap_or_else(|| app.public.clone())
        });
    let rest = terminal_kit::chrome::new_posts(
        frame,
        tabs,
        app.new_posts_count(),
        app.t("{} new"),
        &app.theme,
    );
    terminal_kit::chrome::header(frame, rest, "nstr", labels, &account, &app.theme);
    let list = app.list();
    let view = view_name(app);
    let body = main_frame(frame, rule, body, app);
    let mut hints = super::keys::hints(app);
    if !hints.iter().any(|(key, _)| *key == "?") {
        hints.push(("?", app.t("help")));
    }
    if app.overlay.is_none() && app.new_posts_count().0 > 0 {
        hints.insert(0, ("R", app.t("load new posts")));
    }
    let paused = app
        .new_posts_reason()
        .filter(|_| app.overlay.is_none())
        .map(|why| app.tf("new posts paused: {}", &[&why]));
    let right = format!(
        "{} {}/{}{}",
        app.t("relays"),
        app.answered,
        app.relays,
        if list.loading.is_some() {
            app.t(" · Loading…")
        } else {
            ""
        }
    );
    terminal_kit::chrome::status(
        frame,
        status,
        view,
        &hints,
        (!app.message.is_empty())
            .then(|| Span::styled(app.message.as_str(), app.theme.ok()))
            .or_else(|| paused.as_deref().map(|s| Span::styled(s, app.theme.dim()))),
        &right,
        &app.theme,
    );
    let overlay_area = Rect {
        height: area.height.saturating_sub(1),
        ..area
    };
    if app.overlay.is_some() || app.extra.dialog.is_some() || app.extra.browser.is_some() {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
    if let Some(browser) = &app.extra.browser {
        draw_lists(frame, body, app, images);
        browser.clone().draw(
            frame,
            overlay_area,
            images,
            &app.theme,
            if app.language == "ja" {
                super::keys::browser_ja
            } else {
                |s| s
            },
        );
    } else if let Some(dialog) = &app.extra.dialog {
        if matches!(
            dialog,
            super::extras::Dialog::Input {
                purpose: super::extras::Purpose::Search,
                ..
            }
        ) {
            draw_lists(frame, body, app, images);
        }
        draw_dialog(frame, body, app, dialog);
    } else if app.needs_login() && app.overlay.is_none() {
        frame.render_widget(
            Paragraph::new(app.login_hint()).wrap(ratatui::widgets::Wrap { trim: false }),
            body,
        );
    } else if app.tab == Tab::Chat && app.overlay.is_none() {
        let text = app
            .extra
            .messages
            .iter()
            .enumerate()
            .skip(app.extra.chat_selected)
            .map(|(i, row)| {
                let m = if row.get("lastMessage").is_some() {
                    &row["lastMessage"]
                } else {
                    row
                };
                format!(
                    "{} {} · {} · {}\n{}",
                    if i == app.extra.chat_selected {
                        "›"
                    } else {
                        " "
                    },
                    m["user"]["username"].as_str().unwrap_or(""),
                    m["createdAt"].as_str().unwrap_or(""),
                    row["unreadCount"].as_u64().unwrap_or(0),
                    m["text"].as_str().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        frame.render_widget(
            Paragraph::new(drawable(&text)).block(
                Block::bordered().title(app.t("Chat · m recipient · i message · ctrl+s send")),
            ),
            body,
        );
    } else if let Some(overlay) = &app.overlay {
        if matches!(overlay, Overlay::Compose { .. }) {
            draw_lists(frame, body, app, images);
        }
        let overlay_area = if matches!(overlay, Overlay::Compose { .. } | Overlay::Pictures { .. })
        {
            overlay_area
        } else {
            body
        };
        draw_overlay(frame, overlay_area, app, overlay, images);
    } else {
        draw_lists(frame, body, app, images);
    }
    terminal_kit::mouse::end_columns();
    if matches!(app.overlay, Some(Overlay::Compose { .. }))
        || app.extra.browser.is_some()
        || matches!(
            app.extra.dialog,
            Some(super::extras::Dialog::Input { .. } | super::extras::Dialog::Profile(_))
        )
    {
        terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    }
}

fn draw_lists(frame: &mut Frame, body: Rect, app: &App, images: &mut Images) {
    if app.tab == Tab::Home
        && app.threads.is_empty()
        && let Some(focus) = app.extra.column
    {
        let areas = terminal_kit::columns::visible(body, app.extra.columns.len(), focus, 40);
        let first = areas.first().map_or(0, |(i, _)| *i);
        let end = first + areas.len();
        for (i, area) in areas {
            images.set_inline_focus(i == focus);
            let list_area = terminal_kit::columns::heading(
                frame,
                area,
                i,
                first..end,
                app.extra.columns.len(),
                focus,
                &app.extra.columns[i],
                &app.theme,
            );
            draw_notes(frame, list_area, app, images, app.extra.column_lists.get(i));
        }
        images.set_inline_focus(true);
    } else {
        draw_notes(frame, body, app, images, None);
    }
}

fn draw_notes(
    frame: &mut Frame,
    mut area: Rect,
    app: &App,
    images: &mut Images,
    list: Option<&super::app::List>,
) {
    if app.tab == Tab::Profile && app.threads.is_empty() {
        let value: serde_json::Value = serde_json::from_str(&app.profile).unwrap_or_default();
        if images.shows() && area.height >= 10 {
            let height = (area.height / 4).clamp(3, 6);
            for (field, x, width) in [
                ("picture", area.x, 12.min(area.width)),
                (
                    "banner",
                    area.x + 12.min(area.width),
                    area.width.saturating_sub(12),
                ),
            ] {
                if width > 0
                    && let Some(url) = value[field]
                        .as_str()
                        .filter(|u| crate::api::media::valid_url(u))
                {
                    if field == "picture" {
                        if let Some(url) = note::avatar(&value) {
                            images.draw_https(frame, Rect::new(x, area.y, width, height), url);
                        }
                    } else {
                        images.draw(frame, Rect::new(x, area.y, width, height), url);
                    }
                }
            }
            area.y += height;
            area.height -= height;
        }
        let mut text = ["display_name", "name", "about"]
            .iter()
            .filter_map(|key| value[*key].as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if let Some((author, follow, mute)) = &app.extra.relationship
            && app.extra.author.as_ref() == Some(author)
        {
            text.push_str(&format!(
                "\n{}: {} · {}: {}",
                app.t("Following"),
                if *follow { app.t("yes") } else { app.t("no") },
                app.t("Muted"),
                if *mute { app.t("yes") } else { app.t("no") }
            ));
        }
        let lines = wrap(&text, usize::from(area.width));
        let height = (lines.len() as u16).min(area.height / 2);
        frame.render_widget(
            Paragraph::new(lines.join("\n")).style(app.theme.accent()),
            Rect { height, ..area },
        );
        area.y += height;
        area.height -= height;
    }
    let list = list.unwrap_or_else(|| app.list());
    if list.notes.is_empty() {
        frame.render_widget(
            Paragraph::new(if app.searching() && app.threads.is_empty() {
                app.tf("No results for \"{}\"", &[&drawable(&app.search.query)])
            } else {
                app.t("No notes. R refreshes.").into()
            }),
            area,
        );
    }
    let mut state = terminal_kit::post::ListState {
        selected: list.selected,
        offset: list.selected,
    };
    terminal_kit::post::draw_list(
        frame,
        area,
        list.notes.len(),
        &mut state,
        images,
        &app.theme,
        |_| 0,
        |i, width, cell| post_model(&list.notes[i], width, cell, app),
    );
}

fn post_model(
    note: &crate::api::event::Event,
    width: u16,
    cell: Option<(u16, u16)>,
    app: &App,
) -> terminal_kit::post::Post {
    let timestamp = i64::try_from(note.created_at)
        .ok()
        .and_then(|s| jiff::Timestamp::from_second(s).ok())
        .map(|t| terminal_kit::text::format_time(&t.to_string()))
        .unwrap_or_default();
    let metadata: serde_json::Value = app
        .extra
        .metadata
        .get(&note.pubkey)
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let author = metadata["display_name"]
        .as_str()
        .or_else(|| metadata["name"].as_str())
        .unwrap_or(&note.pubkey[..note.pubkey.len().min(12)]);
    let hidden = app.hidden(note);
    let embedded = crate::api::actions::reposted(note);
    let shown = embedded.as_ref().unwrap_or(note);
    let mut lines = Vec::new();
    if embedded.is_some() {
        lines.push(format!("⟳ {}", &shown.pubkey[..12]));
    }
    let mut emoji_urls = Vec::new();
    let content = if hidden {
        format!(
            "{}: {} · w {}",
            app.t("Content warning"),
            shown.tag_values("content-warning").next().unwrap_or(""),
            app.t("open")
        )
    } else if matches!(note.kind, 6 | 16) && embedded.is_none() {
        app.t("Repost (original unavailable)").into()
    } else if cell.is_some() {
        terminal_kit::emoji::with_emoji_cells(
            &shown.content,
            &mut |name| {
                shown
                    .tags
                    .iter()
                    .find(|t| {
                        t.first().is_some_and(|s| s == "emoji")
                            && t.get(1).is_some_and(|s| s == name)
                    })
                    .and_then(|t| t.get(2))
                    .filter(|u| crate::api::media::valid_url(u))
                    .cloned()
            },
            &mut emoji_urls,
        )
    } else {
        shown.content.clone()
    };
    lines.extend(wrap(&content, usize::from(width)));
    if !hidden && let Some(id) = shown.tag_values("q").next() {
        lines.push(format!(
            "↪ {} · V {}",
            &id[..id.len().min(12)],
            app.t("open quote")
        ));
        if let Some(quote) = app.extra.references.get(id) {
            let body = if app.hidden(quote) {
                app.t("Content warning · V to open quote")
            } else {
                &quote.content
            };
            lines.extend(
                wrap(body, usize::from(width.saturating_sub(2)))
                    .into_iter()
                    .take(4)
                    .map(|s| format!("│ {s}")),
            );
        }
    }
    let liked = app.marks.contains(&(note.id.clone(), 7));
    let reposted = app.marks.contains(&(note.id.clone(), 6));
    let urls = if hidden { vec![] } else { note::pictures(note) };
    if !urls.is_empty() && cell.is_none() {
        lines.push(format!("▣ {} {}", urls.len(), app.t("pictures")));
    }
    if !hidden && note::has_video(note) {
        lines.push(app.t("▶ video · space to play").into());
    }
    let files = if hidden {
        vec![]
    } else {
        note::post_files(note)
    };
    terminal_kit::post::Post {
        warning: shown.tag_values("content-warning").next().map(|reason| {
            terminal_kit::post::Warning {
                label: format!(
                    "{}: {} · w {}",
                    app.t("Content warning"),
                    reason,
                    app.t("open")
                ),
                revealed: !hidden,
                hidden: String::new(),
            }
        }),
        author: Some(terminal_kit::post::Author {
            name: author.to_owned(),
            handle: metadata["name"]
                .as_str()
                .map(|s| format!("@{s}"))
                .unwrap_or_default(),
            timestamp,
            badges: vec![],
        }),
        counts: vec![
            terminal_kit::post::Count {
                symbol: if liked { "♥ +" } else { "♡" }.into(),
                value: None,
                style: app.theme.dim(),
            },
            terminal_kit::post::Count {
                symbol: if reposted { "⟳ +" } else { "⟳" }.into(),
                value: None,
                style: app.theme.dim(),
            },
        ],
        body: lines.into_iter().map(Line::from).collect(),
        emoji: emoji_urls,
        avatar: note::avatar(&metadata).map(|url| terminal_kit::post::Avatar {
            url: url.into(),
            https_only: true,
        }),
        files,
        video: (!hidden).then(|| note::video_url(note)).flatten(),
        ..Default::default()
    }
}

fn draw_overlay(frame: &mut Frame, area: Rect, app: &App, overlay: &Overlay, images: &mut Images) {
    if let Overlay::Compose {
        text,
        target,
        sending,
    } = overlay
    {
        let regions = terminal_kit::composer::draw(
            frame,
            area,
            terminal_kit::composer::Composer {
                title: app.t(if target.is_some() {
                    "Reply"
                } else {
                    "New note"
                }),
                context: app
                    .extra
                    .cw
                    .as_ref()
                    .map(|cw| Line::raw(format!("CW: {cw}")))
                    .into_iter()
                    .collect(),
                warning: None,
                input: text,
                text_focus: sending.is_none(),
                warning_focus: false,
                attachment_rows: 0,
            },
            &app.theme,
        );
        frame.render_widget(
            Line::raw(format!(
                "{} · {} {} · tab alt",
                super::keys::hint(app),
                app.extra.attachments.len(),
                app.t("attachments")
            )),
            regions.footer,
        );
        return;
    }
    if let Overlay::Help(scroll) = overlay {
        let mut offset = scroll.get();
        terminal_kit::help::draw(
            frame,
            area,
            &mut offset,
            vec![(
                app.t("Help"),
                HELP.iter().map(|(k, v)| (*k, app.t(v))).collect(),
            )],
            &images.description(app.lang()),
            terminal_kit::help::Labels {
                lang: app.lang(),
                title: app.t("Help"),
                close: "esc/q/?",
                more: "j/pgdn",
            },
            &app.theme,
        );
        scroll.set(offset);
        return;
    }
    if let Overlay::Pictures { urls, selected } = overlay {
        let url = &urls[*selected];
        let video = super::keys::viewer_video(app, url);
        let [picture, caption] = terminal_kit::viewer::panel(
            frame,
            area,
            *selected,
            urls.len(),
            video || !images.shows(),
            app.t("Pictures"),
            &app.theme,
        );
        let state = if !images.shows() {
            Some(terminal_kit::media::player::State::Warning(
                app.t(
                    "this terminal cannot show pictures or video; d saves files, o opens the post",
                )
                .into(),
            ))
        } else if video {
            Some(images.draw_video(frame, picture, url, app.extra.replay))
        } else {
            images.draw(frame, picture, url);
            None
        };
        let files = app
            .selected()
            .map(crate::api::media::files)
            .unwrap_or_default();
        let alt = files
            .iter()
            .find(|f| f["url"] == *url)
            .and_then(|f| f["description"].as_str())
            .unwrap_or("");
        terminal_kit::viewer::caption(
            frame,
            caption,
            alt,
            state,
            &app.theme,
            if app.language == "ja" {
                super::keys::browser_ja
            } else {
                |s| s
            },
        );
        return;
    }
    let title = match overlay {
        Overlay::Help(_) => app.t("Help"),
        Overlay::Compose {
            target: Some(_), ..
        } => app.t("Reply"),
        Overlay::Compose { .. } => app.t("New note"),
        Overlay::Settings(_) => app.t("Settings"),
        Overlay::Themes { .. } => app.t("Themes"),
        Overlay::Languages(_) => app.t("Language"),
        Overlay::Pictures { .. } => app.t("Pictures"),
    };
    let block = Block::bordered()
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(app.theme.accent())
        .title(title)
        .style(app.theme.base());
    let inner = terminal_kit::view::draw_panel(frame, area, block, None);
    match overlay {
        Overlay::Compose { .. } => {}
        Overlay::Help(_) => {}
        Overlay::Settings(selected) => menu(
            frame,
            inner,
            app,
            &[
                app.t("Theme"),
                app.t("Language"),
                &format!(
                    "{}: {}{}",
                    app.t("Inline video"),
                    app.t(if app.inline_video() { "on" } else { "off" }),
                    if App::inline_fixed() {
                        " (NSTR_INLINE_VIDEO)"
                    } else {
                        ""
                    }
                ),
                &format!(
                    "{}: {}",
                    app.t("Check for new posts"),
                    app.t(if app.settings.check_new_posts != Some(false) {
                        "on"
                    } else {
                        "off"
                    })
                ),
                &format!(
                    "{}: {}",
                    app.t("Mouse"),
                    app.t(if app.mouse_enabled() { "on" } else { "off" })
                ),
            ],
            *selected,
        ),
        Overlay::Themes { selected, .. } => menu(
            frame,
            inner,
            app,
            &THEMES.iter().map(|t| t.name).collect::<Vec<_>>(),
            *selected,
        ),
        Overlay::Languages(selected) => menu(frame, inner, app, &["English", "日本語"], *selected),
        Overlay::Pictures { .. } => {}
    }
}

fn menu(frame: &mut Frame, area: Rect, app: &App, choices: &[&str], selected: usize) {
    let first = terminal_kit::view::first_visible(selected, area.height);
    terminal_kit::mouse::rows(area, first, choices.len(), selected);
    let lines = choices
        .iter()
        .enumerate()
        .skip(first)
        .map(|(i, text)| {
            Line::styled(
                format!("{} {text}", if i == selected { "›" } else { " " }),
                if i == selected {
                    app.theme.selected()
                } else {
                    app.theme.base()
                },
            )
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), area);
}

fn draw_dialog(frame: &mut Frame, area: Rect, app: &App, dialog: &super::extras::Dialog) {
    use super::{
        extras::{Dialog, Purpose},
        keys::ACTIONS,
    };
    if let Dialog::Input {
        purpose: Purpose::Search,
        text,
    } = dialog
    {
        terminal_kit::view::draw_search_box(
            frame,
            area,
            text,
            None,
            terminal_kit::i18n::Lang::from_code(app.language)
                .unwrap_or(terminal_kit::i18n::Lang::En),
            &app.theme,
        );
        return;
    }
    let (title, text) = match dialog {
        Dialog::Login(form) => {
            form.draw(frame, area, app.language, &app.theme);
            return;
        }
        Dialog::Profile(editor) => (
            app.t("Edit profile · tab field · ctrl+o picture · ctrl+s save"),
            format!(
                "{}\n{}",
                editor.summary(app.language == "ja"),
                app.extra
                    .profile_files
                    .iter()
                    .map(|(field, path)| format!(
                        "{field}: {}",
                        path.file_name()
                            .unwrap_or(path.as_os_str())
                            .to_string_lossy()
                    ))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        ),
        Dialog::Confirm { .. } => (
            app.t("Confirm · y yes / n no · esc cancel"),
            app.t("Publish this request? Relays decide what they honor.")
                .to_owned(),
        ),
        Dialog::Input { purpose, text } => {
            let title = match purpose {
                Purpose::Search => app.t("Search"),
                Purpose::ChatPeer => app.t("Recipient public key · enter"),
                Purpose::ChatMessage => {
                    app.t("Private message · ctrl+s")
                }
                Purpose::Reaction => app.t("Reaction · enter"),
                Purpose::Report => app.t("Report: reason comment · enter"),
                Purpose::Warning => app.t("Content warning · enter"),
                Purpose::Alt => app.t("Attachment alt text · tab next · shift+tab previous · ctrl+x remove · enter done"),
            };
            let body = if matches!(purpose, Purpose::Alt) {
                format!(
                    "{}/{} {}\n{}",
                    app.extra.attachment + 1,
                    app.extra.attachments.len(),
                    app.extra
                        .attachments
                        .get(app.extra.attachment)
                        .and_then(|(p, _)| p.file_name())
                        .unwrap_or_default()
                        .to_string_lossy(),
                    text.text()
                )
            } else {
                text.text()
            };
            (title, body)
        }
        Dialog::Actions(selected) => (
            app.t("Actions"),
            ACTIONS
                .iter()
                .enumerate()
                .map(|(i, (_, en))| {
                    format!("{} {}", if i == *selected { "›" } else { " " }, app.t(en))
                })
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        Dialog::Accounts { names, selected } => (
            app.t("Saved accounts · enter switch · a add · x remove"),
            names
                .iter()
                .enumerate()
                .map(|(i, n)| format!("{} {n}", if i == *selected { "›" } else { " " }))
                .collect::<Vec<_>>()
                .join("\n"),
        ),
    };
    terminal_kit::mouse::record(frame.area(), terminal_kit::mouse::Target::Block);
    let inner = Block::bordered().inner(area);
    match dialog {
        Dialog::Actions(selected) => terminal_kit::mouse::rows(inner, 0, ACTIONS.len(), *selected),
        Dialog::Accounts { names, selected } => {
            terminal_kit::mouse::rows(inner, 0, names.len(), *selected)
        }
        _ => {}
    }
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(drawable(&text)).block(
            Block::bordered()
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(app.theme.accent())
                .title(title),
        ),
        area,
    );
}

/// The view's name, on the frame's top edge or, unframed, the status bar.
fn view_name(app: &App) -> &str {
    if !app.threads.is_empty() {
        app.t("Thread")
    } else if app.searching() {
        app.t("Search")
    } else {
        match app.tab {
            Tab::Home => app.t("Home"),
            Tab::Notifications => app.t("Notifications"),
            Tab::Profile => app.t("Profile"),
            Tab::Chat => app.t("Chat"),
        }
    }
}

/// Frame the main view, named and announcing arrivals on its top edge.
fn main_frame(frame: &mut Frame, rule: Rect, body: Rect, app: &App) -> Rect {
    let (name, waiting, template) = (view_name(app), app.new_posts_count(), app.t("{} new"));
    terminal_kit::chrome::panel(frame, rule, body, name, waiting, template, &app.theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_client_post_alignment() {
        use terminal_kit::test_support::post as sample;
        let note = crate::api::event::Event {
            id: "ab".repeat(32),
            pubkey: "cd".repeat(32),
            created_at: 1795910400,
            kind: 1,
            tags: sample::PICTURES
                .iter()
                .map(|url| {
                    vec![
                        "imeta".into(),
                        format!("url {url}"),
                        "m image/png".into(),
                        "alt picture".into(),
                    ]
                })
                .collect(),
            content: sample::BODY.into(),
            sig: String::new(),
        };
        let mut app = App::new(
            note.pubkey.clone(),
            1,
            crate::tui::settings::Settings::default(),
            terminal_kit::theme::ColorDepth::TrueColor,
        );
        app.extra.metadata.insert(note.pubkey.clone(),serde_json::json!({"name":"alice","display_name":sample::NAME,"picture":sample::AVATAR}).to_string());
        sample::alignment(|width, cell| post_model(&note, width, cell, &app)).unwrap();
    }
    #[test]
    fn composer_send_and_cancel_remain_visible_with_a_long_relay_notice() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = App::new(
            "cd".repeat(32),
            1,
            crate::tui::settings::Settings::default(),
            terminal_kit::theme::ColorDepth::TrueColor,
        );
        // The hints are checked in English whatever the host's locale is.
        app.language = "en";
        app.message = "fixture relay warning; ".repeat(20);
        app.overlay = Some(Overlay::Compose {
            text: Default::default(),
            target: None,
            sending: None,
        });
        for width in [80, 120] {
            let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
            terminal
                .draw(|frame| draw(frame, &app, &mut Images::none()))
                .unwrap();
            let text = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(text.contains("ctrl+s send"));
            assert!(text.contains("esc cancel"));
        }
    }
}
