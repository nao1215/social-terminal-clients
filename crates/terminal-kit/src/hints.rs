//! Common status-bar hints. Clients translate descriptions using their catalog.

/// A key and its short description.
pub type Hint = (&'static str, &'static str);

/// Timeline, profile and notification lists.
pub fn list(note: bool) -> Vec<Hint> {
    vec![
        ("j k", crate::n!("move")),
        (".", crate::n!("actions")),
        ("space", crate::n!("view")),
        (
            "n",
            if note {
                crate::n!("note")
            } else {
                crate::n!("post")
            },
        ),
        ("/", crate::n!("search")),
        ("?", crate::n!("help")),
    ]
}

/// Search results keep the route back and the actions supported by their rows.
pub fn search_results(accounts: bool) -> Vec<Hint> {
    let mut hints = vec![("esc", crate::n!("back")), ("j k", crate::n!("move"))];
    if accounts {
        hints.push(("enter", crate::n!("open profile")));
    } else {
        hints.extend([(".", crate::n!("actions")), ("space", crate::n!("view"))]);
    }
    hints.extend([("/", crate::n!("search")), ("?", crate::n!("help"))]);
    hints
}

/// A thread keeps the route back ahead of its list actions.
pub fn thread() -> Vec<Hint> {
    vec![
        ("esc", crate::n!("back")),
        ("j k", crate::n!("move")),
        (".", crate::n!("actions")),
        ("space", crate::n!("view")),
        ("?", crate::n!("help")),
    ]
}

/// Media navigation, with only the actions supported by the current viewer.
pub fn viewer(video: bool, open: bool) -> Vec<Hint> {
    let mut hints = vec![("← →", crate::n!("previous / next"))];
    if video {
        hints.push(("r", crate::n!("replay")));
    }
    hints.push(("d", crate::n!("save")));
    if open {
        hints.push(("o", crate::n!("open")));
    }
    hints.extend([("esc", crate::n!("back")), ("?", crate::n!("help"))]);
    hints
}

/// Attachment picker keys, used both inside the popup and in the status bar.
pub fn attachments() -> Vec<Hint> {
    vec![
        ("enter", crate::n!("open / choose")),
        ("space", crate::n!("mark")),
        ("h", crate::n!("up")),
        (".", crate::n!("hidden")),
        ("esc", crate::n!("cancel")),
        ("?", crate::n!("help")),
    ]
}

/// Draw the attachment popup's hint row with the same clipping as the status bar.
pub fn draw_attachments(
    frame: &mut ratatui::Frame,
    area: ratatui::layout::Rect,
    theme: &crate::theme::Theme,
    translate: fn(&str) -> &str,
) {
    let hints: Vec<_> = attachments()
        .into_iter()
        .map(|(k, v)| (k, translate(v)))
        .collect();
    crate::chrome::status(frame, area, "", &hints, None, "", theme);
}

/// Translate common or client-specific hints through the client's catalog.
pub fn translated(hints: Vec<Hint>, translate: fn(&str) -> &str) -> Vec<Hint> {
    hints
        .into_iter()
        .map(|(key, word)| (key, translate(word)))
        .collect()
}

/// Chat hints for the clients with separate conversation and typing modes.
pub fn chat(open: bool, typing: bool) -> Vec<Hint> {
    if typing {
        vec![
            ("enter", crate::n!("send")),
            ("esc", crate::n!("stop writing")),
        ]
    } else if open {
        vec![
            ("i", crate::n!("write")),
            ("j k", crate::n!("scroll")),
            ("esc", crate::n!("back")),
        ]
    } else {
        vec![
            ("j k", crate::n!("move")),
            ("enter", crate::n!("open")),
            ("R", crate::n!("refresh")),
        ]
    }
}

/// Movement, selection and dismissal for a menu with client-specific labels.
pub fn menu(enter: &'static str, escape: &'static str) -> Vec<Hint> {
    vec![
        ("j k", crate::n!("move")),
        ("enter", enter),
        ("esc", escape),
    ]
}

/// Column picker or its query editor, using the client's translated action label.
pub fn add_column(editing: bool, add: &'static str) -> Vec<Hint> {
    if editing {
        vec![("enter", add), ("esc", crate::n!("back"))]
    } else {
        menu(add, crate::n!("close"))
    }
}

/// Settings menus that optionally reset the selected row.
pub fn settings(resettable: bool) -> Vec<Hint> {
    let mut hints = menu(crate::n!("change"), crate::n!("close"));
    if resettable {
        hints.insert(2, ("x", crate::n!("default")));
    }
    hints
}

/// Prioritize the explicit load action only while arrivals are held.
pub fn new_posts(mut hints: Vec<Hint>, pending: bool, translate: fn(&str) -> &str) -> Vec<Hint> {
    if pending {
        hints.insert(0, ("R", translate("load new posts")));
    }
    hints
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(hints: Vec<Hint>) -> String {
        hints
            .into_iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join("  ")
    }
    #[test]
    fn common_footer_contract() {
        assert_eq!(
            text(list(false)),
            "j k move  . actions  space view  n post  / search  ? help"
        );
        assert_eq!(
            text(list(true)),
            "j k move  . actions  space view  n note  / search  ? help"
        );
        assert_eq!(
            text(search_results(false)),
            "esc back  j k move  . actions  space view  / search  ? help"
        );
        assert_eq!(
            text(search_results(true)),
            "esc back  j k move  enter open profile  / search  ? help"
        );
        assert_eq!(
            text(thread()),
            "esc back  j k move  . actions  space view  ? help"
        );
        assert_eq!(
            text(viewer(false, false)),
            "← → previous / next  d save  esc back  ? help"
        );
        assert_eq!(
            text(viewer(true, true)),
            "← → previous / next  r replay  d save  o open  esc back  ? help"
        );
        assert_eq!(
            text(attachments()),
            "enter open / choose  space mark  h up  . hidden  esc cancel  ? help"
        );
    }
    #[test]
    fn popup_and_status_show_the_same_complete_browser_keys() {
        use ratatui::{Terminal, backend::TestBackend, layout::Rect};
        let mut term = Terminal::new(TestBackend::new(140, 2)).unwrap();
        term.draw(|f| {
            let theme = &crate::theme::THEMES[0];
            draw_attachments(f, Rect::new(0, 0, 140, 1), theme, |s| s);
            crate::chrome::status(
                f,
                Rect::new(0, 1, 140, 1),
                "Home 1/16",
                &attachments(),
                None,
                "",
                theme,
            );
        })
        .unwrap();
        let rows: Vec<String> = term
            .backend()
            .buffer()
            .content
            .chunks(140)
            .map(|r| r.iter().map(|c| c.symbol()).collect())
            .collect();
        let expected = text(attachments());
        assert_eq!(rows[0].trim(), expected);
        assert_eq!(rows[1].trim(), format!("Home 1/16  {expected}"));
    }
}
