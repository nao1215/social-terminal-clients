//! CLI output primitives. Write errors, including BrokenPipe, remain errors.
use std::io::{self, Write};

/// Write text exactly as supplied, without adding a newline.
pub fn write_text(out: &mut dyn Write, text: &str) -> io::Result<()> {
    out.write_all(text.as_bytes())
}

/// Write an already serialized JSON value followed by one newline.
/// The caller supplies valid single-line JSON, including any required escaping.
pub fn write_json_line(out: &mut dyn Write, json: &str) -> io::Result<()> {
    writeln!(out, "{json}")
}

/// Write the continuation hint to the caller's diagnostic stream.
/// Empty tokens and whitespace/control characters are rejected to keep one line.
pub fn write_next_cursor(out: &mut dyn Write, cursor: &str) -> io::Result<()> {
    if cursor.is_empty() || cursor.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid cursor",
        ));
    }
    writeln!(out, "next: --cursor {cursor}")
}

/// Summarize normalized file types in picture, video, sound, then file order.
/// Each item is `image`, `video`, or `audio`; any other type counts as a file.
/// Empty categories are omitted, and every emitted line ends in a newline.
pub fn file_lines<'a>(types: impl IntoIterator<Item = &'a str>) -> String {
    let mut counts = [0usize; 4];
    for kind in types {
        counts[match kind {
            "image" => 0,
            "video" => 1,
            "audio" => 2,
            _ => 3,
        }] += 1;
    }
    let mut out = String::new();
    for (n, (one, many)) in counts.into_iter().zip([
        ("picture", "pictures"),
        ("video", "videos"),
        ("sound", "sounds"),
        ("file", "files"),
    ]) {
        match n {
            0 => {}
            1 => out.push_str(&format!("[1 {one}]\n")),
            n => out.push_str(&format!("[{n} {many}]\n")),
        }
    }
    out
}

/// Make the first paragraph of a clap error one line, without its `error: ` prefix.
pub fn first_paragraph(msg: &str) -> String {
    let para: Vec<&str> = msg
        .lines()
        .take_while(|l| !l.trim().is_empty())
        .map(str::trim)
        .collect();
    let line = para.join(" ");
    line.strip_prefix("error: ").unwrap_or(&line).to_string()
}

/// Format the common error object from JSON-encoded message and hint strings.
/// The client serializes the strings; a missing hint is emitted as JSON null.
/// This keeps serialization policy and its dependency in the client.
pub fn error_json(message_json: &str, hint_json: Option<&str>, status: u8) -> String {
    format!(
        "{{\"error\":{message_json},\"hint\":{},\"status\":{status}}}",
        hint_json.unwrap_or("null")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuation_is_one_line_and_propagates_write_errors() {
        let mut out = Vec::new();
        write_next_cursor(&mut out, "abc:123").unwrap();
        assert_eq!(out, b"next: --cursor abc:123\n");
        assert!(write_next_cursor(&mut out, "bad\nline").is_err());
        assert!(write_next_cursor(&mut out, "").is_err());
    }

    #[test]
    fn media_summaries_omit_empty_categories_and_group_in_display_order() {
        assert_eq!(file_lines([]), "");
        assert_eq!(
            file_lines(["image", "video", "audio", "unknown"]),
            "[1 picture]\n[1 video]\n[1 sound]\n[1 file]\n"
        );
        assert_eq!(
            file_lines([
                "file", "audio", "video", "image", "", "audio", "video", "image"
            ]),
            "[2 pictures]\n[2 videos]\n[2 sounds]\n[2 files]\n"
        );
    }

    #[test]
    fn output_preserves_newlines_and_error_json_escaping() {
        let mut bytes = Vec::new();
        write_text(&mut bytes, "a\nb").unwrap();
        write_json_line(&mut bytes, r#"{"text":"猫\n\""}"#).unwrap();
        assert_eq!(bytes, "a\nb{\"text\":\"猫\\n\\\"\"}\n".as_bytes());
        assert_eq!(
            error_json(r#""a\n\"""#, None, 3),
            r#"{"error":"a\n\"","hint":null,"status":3}"#
        );
        assert_eq!(
            first_paragraph("error: missing arguments:\n  <FILE>\n\nUsage: app"),
            "missing arguments: <FILE>"
        );
    }

    #[test]
    fn neither_writer_turns_broken_pipe_into_success() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(
            write_next_cursor(&mut Closed, "token").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert_eq!(
            write_text(&mut Closed, "text").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert_eq!(
            write_json_line(&mut Closed, "null").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
    }
}
