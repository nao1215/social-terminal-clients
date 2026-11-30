//! Source marks and translation completeness checks.
use crate::i18n::{Catalog, Lang};
use std::{collections::BTreeSet, io, path::Path};

/// A path relative to the client's manifest, with the marks it uses.
pub struct SourceRoot<'a> {
    /// File or directory to scan.
    pub path: &'a str,
    /// Function or macro prefixes, including their opening parenthesis.
    pub marks: &'a [&'a str],
}

/// Collect marked strings outside comments, literals and test-only items.
/// Exclusions match directory or file names. Inline and external `cfg(test)`
/// modules, `cfg(all(...))` requiring test, and `#[test]` functions are omitted.
/// `cfg(any(...))` is test-only only when every alternative requires test.
pub fn marked_strings(
    manifest: &Path,
    roots: &[SourceRoot<'_>],
    exclusions: &[&str],
) -> io::Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for root in roots {
        let mut paths = vec![manifest.join(root.path)];
        let mut sources = Vec::new();
        let mut test_paths = Vec::new();
        while let Some(path) = paths.pop() {
            if exclusions.iter().any(|name| path.ends_with(name)) {
                continue;
            }
            if path.is_dir() {
                for entry in std::fs::read_dir(path)? {
                    paths.push(entry?.path());
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let text = std::fs::read_to_string(&path)?;
                let production = production_source(&text);
                let mask = code_mask(&text);
                let visible = code_mask(&production);
                // An external #[cfg(test)] module may have any name. Omit its
                // file or directory too, instead of relying on "tests.rs".
                for (at, _) in mask.match_indices("mod ") {
                    if visible.as_bytes()[at] != b' ' {
                        continue;
                    }
                    let tail = mask[at + 4..].trim_start();
                    let name: String = tail
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if name.is_empty() || !tail[name.len()..].trim_start().starts_with(';') {
                        continue;
                    }
                    let parent = path.parent().unwrap_or(manifest);
                    let item_start = mask[..at].rfind([';', '{', '}']).map_or(0, |i| i + 1);
                    let attributes = &text[item_start..at];
                    let attribute_mask = &mask[item_start..at];
                    let override_path =
                        attribute_mask.match_indices("#[").find_map(|(start, _)| {
                            let end = attribute_mask[start..].find(']')? + start;
                            if attribute_mask[start + 2..end]
                                .trim_start()
                                .starts_with("path")
                            {
                                let (_, value) = attributes[start..end].split_once('"')?;
                                return value.split_once('"').map(|(value, _)| value);
                            }
                            None
                        });
                    if let Some(relative) = override_path {
                        test_paths.push(parent.join(relative));
                        continue;
                    }
                    let owner = if matches!(
                        path.file_name().and_then(|s| s.to_str()),
                        Some("lib.rs" | "main.rs" | "mod.rs")
                    ) {
                        parent.to_path_buf()
                    } else {
                        parent.join(path.file_stem().unwrap_or_default())
                    };
                    test_paths.push(owner.join(format!("{name}.rs")));
                    test_paths.push(owner.join(name));
                }
                sources.push((path, production));
            }
        }
        for (path, production) in sources {
            if !test_paths.iter().any(|test| path.starts_with(test)) {
                found.extend(literals_marked(&production, root.marks));
            }
        }
    }
    Ok(found)
}

// Mask comments and literals while preserving byte offsets for the textual marks.
// This handles nested comments, escaped strings and Rust raw strings.
fn code_mask(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i..].starts_with(b"//") {
            i += bytes[i..]
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(bytes.len() - i);
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while i < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if bytes[i] == b'r' && bytes.get(i + 1).is_some_and(|b| matches!(b, b'#' | b'"')) {
            let mut quote = i + 1;
            while bytes.get(quote) == Some(&b'#') {
                quote += 1;
            }
            if bytes.get(quote) != Some(&b'"') {
                i += 1;
                continue;
            }
            let end = format!("\"{}", "#".repeat(quote - i - 1));
            i = text[quote + 1..]
                .find(&end)
                .map_or(bytes.len(), |n| quote + 1 + n + end.len());
        } else if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if bytes[i] == b'\'' && bytes.get(i + 2) == Some(&b'\'') {
            i += 3;
        } else {
            i += 1;
            continue;
        }
        for byte in &mut out[start..i] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

// cfg(test), cfg(all(...test...)) and #[test] items are test-only. An any()
// predicate is test-only only when every branch requires test; not(test) stays.
fn requires_test(cfg: &str) -> bool {
    if cfg == "test" {
        return true;
    }
    let Some((op, args)) = cfg.split_once('(') else {
        return false;
    };
    let Some(args) = args.strip_suffix(')') else {
        return false;
    };
    let mut depth = 0;
    let parts: Vec<_> = args
        .split(|c| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            c == ',' && depth == 0
        })
        .filter(|part| !part.is_empty())
        .collect();
    match op {
        "all" => parts.iter().any(|part| requires_test(part)),
        "any" => !parts.is_empty() && parts.iter().all(|part| requires_test(part)),
        _ => false,
    }
}

fn production_source(text: &str) -> String {
    let mask = code_mask(text);
    let mut out = text.as_bytes().to_vec();
    // A file-level cfg can make every item test-only. Inner attributes inside
    // a module are handled with that module, not as a whole-file exclusion.
    let mut header = mask.as_str().trim_start();
    while let Some(attr) = header.strip_prefix("#![") {
        let Some((attr, rest)) = attr.split_once(']') else {
            break;
        };
        let compact: String = attr.chars().filter(|c| !c.is_whitespace()).collect();
        if compact
            .strip_prefix("cfg(")
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(requires_test)
        {
            for byte in &mut out {
                if *byte != b'\n' {
                    *byte = b' ';
                }
            }
            return String::from_utf8_lossy(&out).into_owned();
        }
        header = rest.trim_start();
    }
    let mut offset = 0;
    while let Some(at) = mask[offset..].find("#[") {
        let start = offset + at;
        let Some(end) = mask[start..].find(']') else {
            break;
        };
        offset = start + end + 1;
        let attr: String = mask[start + 2..offset - 1]
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let test = attr == "test"
            || attr
                .strip_prefix("cfg(")
                .and_then(|s| s.strip_suffix(')'))
                .is_some_and(requires_test);
        if !test {
            continue;
        }
        let Some(body) = mask[offset..].find(['{', ';']) else {
            break;
        };
        let mut end = offset + body + 1;
        if mask.as_bytes()[end - 1] == b'{' {
            let mut depth = 1;
            while end < mask.len() && depth > 0 {
                match mask.as_bytes()[end] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                end += 1;
            }
        }
        for byte in &mut out[start..end] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
        offset = end;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn literals_marked(text: &str, marks: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mask = code_mask(text);
    for mark in marks {
        let mut offset = 0;
        while let Some(at) = mask[offset..].find(mark) {
            let at = offset + at;
            let before = text[..at].chars().next_back();
            offset = at + mark.len();
            let mut rest = &text[offset..];
            // The mark inside a longer name (`get(`, `println!(`) is not one.
            if !mark.starts_with('.') && before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            // The string may be on the next line, where rustfmt put it.
            // Catalog methods take a language before the marked English text.
            if matches!(*mark, ".t(" | ".tf(") {
                let Some((_, after_lang)) = rest.split_once(',') else {
                    continue;
                };
                rest = after_lang;
            }
            let Some(after) = rest.trim_start().strip_prefix('"') else {
                continue;
            };
            rest = after;
            let mut s = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('u') => {
                            let hex: String =
                                chars.by_ref().skip(1).take_while(|c| *c != '}').collect();
                            s.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
                        }
                        Some(other) => s.push(other),
                        None => {}
                    },
                    c => s.push(c),
                }
            }
            out.push(s);
        }
    }
    out
}

fn placeholders(s: &str) -> Vec<String> {
    let mut out: Vec<String> = s
        .match_indices('{')
        .filter_map(|(i, _)| {
            let close = s[i..].find('}')?;
            Some(s[i..i + close + 1].to_string())
        })
        .collect();
    out.sort();
    out
}

/// Check duplicate, unused, missing, empty and mismatched-placeholder translations.
pub fn validate_catalog(
    marked: &BTreeSet<String>,
    catalog: &Catalog,
    languages: &[Lang],
    minimum: usize,
) -> Vec<String> {
    validate_tables(
        marked,
        catalog,
        languages,
        minimum,
        crate::i18n::fallback_table,
    )
}

fn validate_tables(
    marked: &BTreeSet<String>,
    catalog: &Catalog,
    languages: &[Lang],
    minimum: usize,
    fallback: impl Fn(Lang) -> &'static [(&'static str, &'static str)],
) -> Vec<String> {
    let mut problems = Vec::new();
    if marked.len() <= minimum {
        problems.push(format!("too few marked strings: {}", marked.len()));
    }
    for lang in languages.iter().copied().filter(|l| *l != Lang::En) {
        let table = catalog.table(lang);
        let mut seen = BTreeSet::new();
        for (shared, (en, tr)) in table
            .iter()
            .map(|row| (false, row))
            .chain(fallback(lang).iter().map(|row| (true, row)))
        {
            if !seen.insert(*en) {
                problems.push(format!("{}: twice: {en:?}", lang.code()));
            }
            if !shared && !marked.contains(*en) {
                problems.push(format!("{}: not in the source: {en:?}", lang.code()));
            }
            if tr.trim().is_empty() {
                problems.push(format!("{}: empty for {en:?}", lang.code()));
            }
            let (want, got) = (placeholders(en), placeholders(tr));
            let mut by_position: Vec<String> =
                (0..want.len()).map(|i| format!("{{{i}}}")).collect();
            by_position.sort();
            if got != want && got != by_position {
                problems.push(format!("{}: {{}} differ: {en:?} -> {tr:?}", lang.code()));
            }
        }
        for en in marked {
            if !seen.contains(en.as_str()) {
                problems.push(format!("{}: missing: {en:?}", lang.code()));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanner_keeps_the_client_specific_test_exclusions_and_external_marks() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(
            dir.path().join("src/main.rs"),
            "t(\"shown\"); get(\"ignored\");\n#[cfg(test)]\nmod tests { t(\"test\"); }",
        )
        .unwrap();
        std::fs::write(dir.path().join("src/tests.rs"), "n!(\"separate test\")").unwrap();
        std::fs::write(dir.path().join("browser.rs"), "translate(\"browser\")").unwrap();
        let roots = [
            SourceRoot {
                path: "src",
                marks: &["n!(", "t("],
            },
            SourceRoot {
                path: "browser.rs",
                marks: &["translate("],
            },
        ];
        let with_tests = marked_strings(dir.path(), &roots, &[]).unwrap();
        let without_tests = marked_strings(dir.path(), &roots, &["tests.rs"]).unwrap();
        assert_eq!(
            with_tests,
            ["shown", "separate test", "browser"]
                .map(str::to_owned)
                .into()
        );
        assert_eq!(
            without_tests,
            ["shown", "browser"].map(str::to_owned).into()
        );
        assert_eq!(
            literals_marked(r#"tf("a\n\t\u{732b}\"")"#, &["tf("]),
            ["a\n\t猫\""]
        );
    }

    #[test]
    fn scanner_excludes_test_items_comments_and_keeps_later_production_items() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("main.rs"),
            r##"
            t("before");
            // t("comment");
            /* t("block comment"); */
            const EXAMPLE: &str = r#"t("example")"#;
            #[cfg ( test )]
            mod cases { t("test"); const BRACE: &str = "}"; }
            #[cfg(all(test, unix))]
            mod platform_cases { t("platform test"); }
            #[test]
            fn standalone() { t("standalone test"); }
            t("after");
            #[cfg(not(test))]
            fn production() { t("production"); }
        "##,
        )
        .unwrap();
        let found = marked_strings(
            dir.path(),
            &[SourceRoot {
                path: "main.rs",
                marks: &["t("],
            }],
            &[],
        )
        .unwrap();
        assert_eq!(
            found,
            ["before", "after", "production"].map(str::to_owned).into()
        );
    }

    #[test]
    fn scanner_excludes_external_test_modules_with_arbitrary_names() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lib.rs"),
            "#[cfg(test)] mod checks;\nmod live;",
        )
        .unwrap();
        std::fs::create_dir(dir.path().join("checks")).unwrap();
        std::fs::write(dir.path().join("checks/mod.rs"), "t(\"test only\");").unwrap();
        std::fs::write(dir.path().join("live.rs"), "t(\"live\");").unwrap();
        let found = marked_strings(
            dir.path(),
            &[SourceRoot {
                path: ".",
                marks: &["t("],
            }],
            &[],
        )
        .unwrap();
        assert_eq!(found, ["live"].map(str::to_owned).into());
    }

    #[test]
    fn scanner_excludes_test_files_with_path_attributes_and_inner_cfg() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lib.rs"),
            "#[cfg(test)] #[path = \"separate.rs\"] mod checks;\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("separate.rs"), "t(\"external test\");").unwrap();
        std::fs::write(
            dir.path().join("test_file.rs"),
            "#![cfg(test)]\nt(\"inner test\");",
        )
        .unwrap();
        let found = marked_strings(
            dir.path(),
            &[SourceRoot {
                path: ".",
                marks: &["t("],
            }],
            &[],
        )
        .unwrap();
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn unused_fallback_rows_still_require_valid_translations() {
        let problems = validate_tables(
            &["used".to_owned()].into(),
            &Catalog::new(&[]),
            &[Lang::Ja],
            0,
            |_| &[("used", "使用"), ("unused {}", ""), ("unused {}", "重複")],
        )
        .join("\n");
        for kind in ["empty for", "twice:", "{} differ:"] {
            assert!(problems.contains(kind), "{problems}");
        }
    }

    #[test]
    fn completeness_reports_missing_unused_duplicate_empty_and_invalid_placeholders() {
        let catalog = Catalog::new(&[(
            Lang::Ja,
            &[("hello {}", "空"), ("unused", " "), ("hello {}", "重複")],
        )]);
        let marked = ["hello {}", "missing"].map(str::to_owned).into();
        let problems = validate_catalog(&marked, &catalog, &[Lang::Ja], 0).join("\n");
        for kind in [
            "missing:",
            "not in the source:",
            "twice:",
            "empty for",
            "{} differ:",
        ] {
            assert!(problems.contains(kind), "{problems}");
        }
    }
}
