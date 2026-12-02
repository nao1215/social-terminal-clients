//! The common JSON contract and terminal-safe text rendering.

use crate::{
    api::{
        event::{Event, bytes},
        nip19::Identifier,
    },
    error::{Error, Result},
};
use serde_json::{Value, json};
use std::io::{self, Write};
use terminal_kit::{clock::local_time, text::drawable};

pub(crate) fn user(public: &str) -> Result<Value> {
    let key = bytes(public)?;
    Ok(
        json!({"id": public, "username": Identifier::Public(key).encode()?, "host": null, "name": null}),
    )
}

pub(crate) fn account(public: &str, metadata: Option<&Event>) -> Result<Value> {
    let mut value = user(public)?;
    let profile = metadata
        .and_then(|e| serde_json::from_str::<Value>(&e.content).ok())
        .unwrap_or(Value::Null);
    let text = |key: &str| profile.get(key).and_then(Value::as_str);
    value["name"] = json!(text("display_name").or_else(|| text("name")));
    value["url"] = Value::Null;
    value["description"] = json!(text("about"));
    for field in [
        "followersCount",
        "followingCount",
        "postsCount",
        "following",
    ] {
        value[field] = Value::Null;
    }
    value["npub"] = value["username"].clone();
    value["nprofile"] = json!(
        Identifier::Profile {
            public: bytes(public)?,
            relays: Vec::new()
        }
        .encode()?
    );
    value["picture"] = json!(text("picture"));
    value["nip05"] = json!(text("nip05"));
    Ok(value)
}

pub(crate) fn timestamp(event: &Event) -> Result<String> {
    let seconds = i64::try_from(event.created_at).map_err(Error::network)?;
    jiff::Timestamp::from_second(seconds)
        .map(|t| t.to_string())
        .map_err(Error::network)
}

pub(crate) fn post(event: &Event) -> Result<Value> {
    let id = bytes(&event.id)?;
    let note = Identifier::Note(id).encode()?;
    Ok(json!({
        "id": event.id, "url": null, "uri": format!("nostr:{note}"), "createdAt": timestamp(event)?,
        "user": user(&event.pubkey)?, "text": if matches!(event.kind,6|16) { "" } else { &event.content }, "cw": event.tags.iter().find(|t|t.first().is_some_and(|s|s=="content-warning")).map(|t|t.get(1).map_or("",String::as_str)),
        "likeCount": null, "repostCount": null, "repliesCount": null, "files": if matches!(event.kind,6|16) { vec![] } else { crate::api::media::files(event) },
        "links": if matches!(event.kind,6|16) { vec![] } else { crate::api::media::links(event) },
        "replyId": event.reply_id(), "quoteId": event.tag_values("q").next(), "repostOf": repost_of(event)?,
        "kind": event.kind, "tags": event.tags, "sig": event.sig, "note": note,
        "nevent": Identifier::Event { id, relays: Vec::new(), author: Some(bytes(&event.pubkey)?), kind: Some(u32::from(event.kind)) }.encode()?
    }))
}

pub(crate) fn publication(event: &Event, accepted: usize) -> Result<Value> {
    let note = Identifier::Note(bytes(&event.id)?).encode()?;
    Ok(
        json!({"action": "post", "target": null, "id": event.id, "url": null,
        "already": false, "uri": format!("nostr:{note}"), "acceptedRelays": accepted}),
    )
}

pub(crate) fn notification(event: &Event) -> Result<Value> {
    let action = matches!(event.kind, 6 | 7 | 16);
    let target = if event.kind == 3 {
        None
    } else if action {
        event.tag_values("e").last()
    } else {
        Some(event.id.as_str())
    };
    let post = if event.kind == 3 {
        Value::Null
    } else if action {
        repost_of(event)?
    } else {
        post(event)?
    };
    Ok(json!({"id": event.id, "createdAt": timestamp(event)?,
        "type": match event.kind { 3 => "follow", 7 => "like", 6 | 16 => "repost", _ if event.tag_values("q").next().is_some() => "quote", _ if event.reply_id().is_some() => "reply", _ => "mention" },
        "reaction": (event.kind == 7).then_some(&event.content), "user": user(&event.pubkey)?, "postId": target, "post": post }))
}

fn one_line(s: &str) -> String {
    drawable(s).replace('\n', " ")
}

/// Display names supplement the full public identifier, never replace it.
fn who(user: &Value) -> String {
    let username = one_line(user["username"].as_str().unwrap_or(""));
    match user["name"].as_str().map(one_line) {
        Some(name) if !name.trim().is_empty() && name != username => {
            format!("{name} {username}")
        }
        _ => username,
    }
}

fn body(value: &Value, out: &mut String) {
    if let Some(cw) = value["cw"].as_str() {
        out.push_str(&format!("CW: {}\n", one_line(cw)));
    }
    if let Some(content) = value["text"].as_str() {
        for line in drawable(content).lines() {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str(&terminal_kit::output::file_lines(
        value["files"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|file| file["type"].as_str().unwrap_or("file")),
    ));
}

fn shown(value: &Value) -> &Value {
    value
        .get("repostOf")
        .filter(|v| v.is_object())
        .unwrap_or(value)
}

fn post_text(value: &Value) -> String {
    let mut out = String::new();
    let shown = shown(value);
    if value["repostOf"].is_object() || matches!(value["kind"].as_u64(), Some(6 | 16)) {
        out.push_str(&format!(
            "⟳ reposted by {}\n",
            one_line(value["user"]["username"].as_str().unwrap_or(""))
        ));
        if !value["repostOf"].is_object() {
            out.push_str("[reposts a post]\n");
        }
    }
    out.push_str(&format!(
        "{} · {}\n",
        who(&shown["user"]),
        local_time(shown["createdAt"].as_str().unwrap_or(""))
    ));
    body(shown, &mut out);
    if let (Some(likes), Some(reposts), Some(replies)) = (
        shown["likeCount"].as_u64(),
        shown["repostCount"].as_u64(),
        shown["repliesCount"].as_u64(),
    ) {
        out.push_str(&format!("♡ {likes}  ⟳ {reposts}  ↩ {replies}\n"));
    }
    out.push_str(&format!(
        "{}\n",
        one_line(shown["uri"].as_str().unwrap_or(""))
    ));
    out
}

fn notification_text(value: &Value) -> String {
    let did = match value["type"].as_str().unwrap_or("mention") {
        "like" => "liked your post",
        "repost" => "reposted your post",
        "follow" => "followed you",
        "mention" => "mentioned you",
        "reply" => "replied to you",
        "quote" => "quoted your post",
        other => other,
    };
    let mut out = format!(
        "{} {} · {}\n",
        who(&value["user"]),
        one_line(did),
        local_time(value["createdAt"].as_str().unwrap_or(""))
    );
    let post = shown(&value["post"]);
    if post.is_object() {
        body(post, &mut out);
    }
    // Reactions need not embed their target. Use its event ID when present;
    // a follow notification instead ends with the actor's public address.
    let address = post["uri"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| {
            value["postId"].as_str().and_then(|id| {
                Identifier::Note(bytes(id).ok()?)
                    .encode()
                    .ok()
                    .map(|note| format!("nostr:{note}"))
            })
        })
        .unwrap_or_else(|| format!("nostr:{}", value["user"]["username"].as_str().unwrap_or("")));
    out.push_str(&format!("{}\n", one_line(&address)));
    out
}

fn dry_run_text(value: &Value) -> String {
    let hosts: Vec<String> = value["relays"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|relay| url::Url::parse(relay).ok())
        .map(|relay| relay[url::Position::BeforeHost..url::Position::AfterPort].to_string())
        .collect();
    let mut out = "dry run: nothing was sent".to_string();
    if !hosts.is_empty() {
        out.push_str(&format!(" to {}", hosts.join(", ")));
    }
    out.push('\n');
    if let Some(actor) = value["user"]["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| value["user"]["username"].as_str().filter(|s| !s.is_empty()))
    {
        out.push_str(&format!("as {}\n", one_line(actor)));
    }
    for (key, label) in [("cw", "cw"), ("replyId", "reply to"), ("quoteId", "quote")] {
        if let Some(text) = value[key].as_str() {
            out.push_str(&format!("{label}: {}\n", one_line(text)));
        }
    }
    for (index, file) in value["files"].as_array().into_iter().flatten().enumerate() {
        if let Some(path) = file.as_str() {
            out.push_str(&format!("file: {}", one_line(path)));
            if let Some(alt) = value["alt"]
                .get(index)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                out.push_str(&format!(", alt: {}", one_line(alt)));
            }
            out.push('\n');
        }
    }
    out.push_str("text:\n");
    out.push_str(&drawable(value["text"].as_str().unwrap_or("")));
    out.push('\n');
    out
}

pub(crate) fn text(value: &Value) -> String {
    if let Some(path) = value["path"].as_str() {
        return format!("{path}\n");
    }
    if value["action"] == "post" && value["dryRun"] == true {
        return dry_run_text(value);
    }
    if value.get("action").is_some() && value["action"] != "post" {
        return format!("{value}\n");
    }
    if value["action"] == "post" {
        return format!("{}\n", value["uri"].as_str().unwrap_or(""));
    }
    if value.get("post").is_some() {
        return notification_text(value);
    }
    if value["text"].is_string() {
        return post_text(value);
    }
    if let Some(current) = value["current"].as_bool() {
        return format!(
            "{} {}  {}\n",
            if current { "*" } else { " " },
            value["name"].as_str().unwrap_or(""),
            value["username"].as_str().unwrap_or("")
        );
    }
    let nip05 = value["nip05"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| format!("{}\n", one_line(s)))
        .unwrap_or_default();
    format!(
        "{}\n{}\n{nip05}{}\n",
        value["username"].as_str().unwrap_or(""),
        value["name"].as_str().unwrap_or(""),
        value["description"].as_str().unwrap_or("")
    )
}

/// Write one result: a JSON line, or its text. Texts after the first are
/// set apart by a blank line, as the other clients print them.
pub(crate) fn emit(out: &mut dyn Write, value: &Value, json: bool, first: bool) -> Result<bool> {
    let written = if json {
        terminal_kit::output::write_json_line(out, &value.to_string())
    } else if value.get("reason").is_some() && value.get("path").is_none() {
        // A link a download kept: the text output is one path per line.
        return Ok(true);
    } else {
        let raw = text(value);
        let drawn = terminal_kit::text::drawable(&raw);
        let text = if first || value["path"].is_string() {
            drawn.into_owned()
        } else {
            format!("\n{drawn}")
        };
        terminal_kit::output::write_text(out, &text)
    };
    match written {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(false),
        Err(e) => Err(Error::file(format!("cannot write output: {e}"))),
    }
}

fn repost_of(event: &Event) -> Result<Value> {
    crate::api::actions::reposted(event)
        .as_ref()
        .map(post)
        .transpose()
        .map(|v| v.unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NPUB: &str = "npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8";

    fn note() -> Value {
        json!({
            "user": {"username": NPUB, "name": "Alice 🐈‍⬛"},
            "createdAt": "yesterday", "text": "First line\n第二行\n",
            "cw": "spoilers", "files": [{"type": "image"}, {"type": "video"}],
            "likeCount": null, "repostCount": null, "repliesCount": null,
            "uri": "nostr:note1example", "repostOf": null
        })
    }

    #[test]
    fn post_shows_name_cw_media_and_address_without_inventing_counts() {
        assert_eq!(
            text(&note()),
            format!(
                "Alice 🐈‍⬛ {NPUB} · yesterday\nCW: spoilers\nFirst line\n第二行\n[1 picture]\n[1 video]\nnostr:note1example\n"
            )
        );
    }

    #[test]
    fn name_fallback_keeps_the_full_npub_and_known_counts_include_zero() {
        let mut value = note();
        value["likeCount"] = json!(28);
        value["repostCount"] = json!(4);
        value["repliesCount"] = json!(0);
        for name in [Value::Null, json!(""), json!("  "), json!(NPUB)] {
            value["user"]["name"] = name;
            let out = text(&value);
            assert!(out.starts_with(&format!("{NPUB} · yesterday\n")));
            assert!(out.ends_with("♡ 28  ⟳ 4  ↩ 0\nnostr:note1example\n"));
        }
        value["repliesCount"] = Value::Null;
        assert!(!text(&value).contains('♡'));
    }

    #[test]
    fn file_types_have_the_same_order_and_plural_labels_as_other_clients() {
        let mut value = note();
        value["files"] = json!([
            {"type":"file"}, {"type":"image"}, {"type":"audio"},
            {"type":"image"}, {"type":"video"}, {"type":"unknown"}, {}
        ]);
        assert!(text(&value).contains("[2 pictures]\n[1 video]\n[1 sound]\n[3 files]\n"));
    }

    #[test]
    fn repost_shows_the_original_under_the_reposter() {
        let value = json!({"kind":6, "text":"", "user":{"username":NPUB}, "repostOf":note()});
        assert_eq!(
            text(&value),
            format!("⟳ reposted by {NPUB}\n{}", text(&note()))
        );
        let missing = json!({"kind":6, "text":"", "user":{"username":NPUB}, "repostOf":null,
            "createdAt":"yesterday", "uri":"nostr:note1repost"});
        assert_eq!(
            text(&missing),
            format!(
                "⟳ reposted by {NPUB}\n[reposts a post]\n{NPUB} · yesterday\nnostr:note1repost\n"
            )
        );
    }

    #[test]
    fn notifications_say_who_did_what_and_show_body_without_post_header_or_counts() {
        for (kind, did) in [
            ("like", "liked your post"),
            ("reply", "replied to you"),
            ("mention", "mentioned you"),
            ("quote", "quoted your post"),
            ("repost", "reposted your post"),
        ] {
            let value = json!({"type":kind, "createdAt":"today", "user":{"username":NPUB,"name":"Bob"}, "post":note()});
            assert_eq!(
                text(&value),
                format!(
                    "Bob {NPUB} {did} · today\nCW: spoilers\nFirst line\n第二行\n[1 picture]\n[1 video]\nnostr:note1example\n"
                )
            );
        }
        let follow =
            json!({"type":"follow", "createdAt":"today", "user":{"username":NPUB}, "post":null});
        assert_eq!(
            text(&follow),
            format!("{NPUB} followed you · today\nnostr:{NPUB}\n")
        );
        let id = "11".repeat(32);
        let reaction = json!({"type":"like", "createdAt":"today", "user":{"username":NPUB}, "post":null, "postId":id});
        let note = Identifier::Note([0x11; 32]).encode().unwrap();
        assert_eq!(
            text(&reaction),
            format!("{NPUB} liked your post · today\nnostr:{note}\n")
        );
    }

    #[test]
    fn dry_run_prints_a_draft_with_or_without_local_account_context() {
        let mut value = json!({"action":"post", "dryRun":true, "text":"Hello from the terminal"});
        assert_eq!(
            text(&value),
            "dry run: nothing was sent\ntext:\nHello from the terminal\n"
        );
        value["relays"] = json!(["ws://127.0.0.1:1234/path", "ws://[::1]:5678/"]);
        value["user"] = json!({"username":NPUB});
        value["replyId"] = json!("note1reply");
        value["quoteId"] = json!("note1quote");
        value["cw"] = json!("spoilers");
        value["files"] = json!(["picture.png", "clip.mp4"]);
        value["alt"] = json!(["a cat"]);
        assert_eq!(
            text(&value),
            format!(
                "dry run: nothing was sent to 127.0.0.1:1234, [::1]:5678\nas {NPUB}\ncw: spoilers\nreply to: note1reply\nquote: note1quote\nfile: picture.png, alt: a cat\nfile: clip.mp4\ntext:\nHello from the terminal\n"
            )
        );
        value["user"]["name"] = json!("Alice");
        assert!(text(&value).contains("\nas Alice\n"));
        assert_eq!(
            text(&json!({"action":"post", "uri":"nostr:note1sent"})),
            "nostr:note1sent\n"
        );
    }

    #[test]
    fn text_is_terminal_safe_and_single_line_fields_cannot_inject_lines() {
        let evil = "Eve\u{1b}[2J\nnext";
        let mut value = note();
        value["user"]["name"] = json!(evil);
        value["cw"] = json!(evil);
        value["text"] = json!("hello\u{7}\nworld\u{1b}[2J");
        let out = text(&value);
        assert!(out.starts_with(&format!(
            "Eve[2J next {NPUB} · yesterday\nCW: Eve[2J next\n"
        )));
        assert!(out.contains("hello\nworld[2J\n"));
        assert!(!out.chars().any(|c| c.is_control() && c != '\n'));
    }
}
