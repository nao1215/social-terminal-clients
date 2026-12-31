//! Which files of a client may depend on which, and how large a struct may
//! grow, checked on every `cargo test` with ArchUnitRust.
//!
//! Each client has an API client (`api`), a command line (`cli`, or
//! `commands.rs` in nstr) and a full-screen client (`tui`). The command line
//! and the full screen both use the API client and the settings but not each
//! other, and neither the API client nor the settings know about them.
//!
//! A struct holds at most [`FIELDS`] fields and has at most [`METHODS`]
//! methods that take `self`, counted over every `impl` of it in its crate. A
//! record that mirrors the server's JSON or the settings file may hold up to
//! [`RECORD_FIELDS`]. The structs that are larger today are in [`CEILINGS`],
//! which may only go down.
//!
//! Tests may use anything, so the rules look at a copy of the workspace
//! without the items marked `#[cfg(test)]`.
//!
//! The rules read the sources, which are the same on every system, so they
//! run on Linux only.

#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    reason = "a failed read or parse is the test failing"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use archunit::{TypeKind, assert_passes, files_in, metrics_in, pattern};
use proc_macro2 as _;
use syn::spanned::Spanned;

/// The most fields a struct may hold.
const FIELDS: usize = 12;
/// The most fields a record of the server's JSON or of the settings may hold.
const RECORD_FIELDS: usize = 32;
/// The most methods with a `self` receiver a struct may have.
const METHODS: usize = 16;

/// The files whose structs are records of what the server sends or what the
/// settings file holds.
const RECORDS: [&str; 2] = ["*/src/api/types.rs", "*/src/config.rs"];

/// The structs larger than the limits today, with the most fields and methods
/// each may have. A number goes down when the struct shrinks, and the line
/// goes when it is within the limits.
const CEILINGS: [(&str, &str, usize, usize); 11] = [
    (
        "crates/bluesky-terminal-client/src/tui/app/mod.rs",
        "App",
        52,
        154,
    ),
    (
        "crates/misskey-terminal-client/src/tui/app.rs",
        "App",
        55,
        150,
    ),
    (
        "crates/mastodon-terminal-client/src/tui/app.rs",
        "App",
        42,
        124,
    ),
    ("crates/nostr-terminal-client/src/tui/app.rs", "App", 27, 48),
    (
        "crates/nostr-terminal-client/src/tui/extras.rs",
        "Extra",
        33,
        0,
    ),
    (
        "crates/bluesky-terminal-client/src/api/mod.rs",
        "Client",
        10,
        55,
    ),
    (
        "crates/mastodon-terminal-client/src/api/mod.rs",
        "Client",
        4,
        52,
    ),
    (
        "crates/misskey-terminal-client/src/api/mod.rs",
        "Client",
        4,
        48,
    ),
    (
        "crates/nostr-terminal-client/src/api/mod.rs",
        "Client",
        2,
        30,
    ),
    ("crates/terminal-kit/src/media/images.rs", "Images", 22, 31),
    ("crates/terminal-kit/src/post.rs", "Post", 14, 7),
];

/// The four clients, by the folder name before `-terminal-client`.
const CLIENTS: [&str; 4] = ["bluesky", "misskey", "mastodon", "nostr"];

/// The workspace as it is checked out.
fn checkout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A copy of the workspace as it ships, without the code only tests build.
/// One place for each checkout, outside Cargo's target directory, which
/// ArchUnitRust leaves out.
static SHIPPED: LazyLock<PathBuf> = LazyLock::new(|| {
    let from = checkout().canonicalize().unwrap();
    let mut hasher = std::hash::DefaultHasher::new();
    from.hash(&mut hasher);
    let to = std::env::temp_dir().join(format!("stc-architecture-{:016x}", hasher.finish()));
    if to.exists() {
        std::fs::remove_dir_all(&to).unwrap();
    }
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "architecture/Cargo.toml",
        "architecture/lib.rs",
    ] {
        copy(&from, &to, Path::new(file), |text| text);
    }
    for member in members(&from) {
        let member = member.strip_prefix(&from).unwrap().to_path_buf();
        for file in ["Cargo.toml", "build.rs"] {
            copy(&from, &to, &member.join(file), |text| text);
        }
        for source in rust_files(&from.join(&member).join("src")) {
            copy(
                &from,
                &to,
                source.strip_prefix(&from).unwrap(),
                without_tests,
            );
        }
    }
    to
});

/// Copies `file` of `from` into `to`, changed by `change`, if it exists.
fn copy(from: &Path, to: &Path, file: &Path, change: fn(String) -> String) {
    let Ok(text) = std::fs::read_to_string(from.join(file)) else {
        return;
    };
    let target = to.join(file);
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, change(text)).unwrap();
}

/// The folders of the crates in `crates/`.
fn members(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("Cargo.toml").is_file())
        .collect();
    found.sort();
    found
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The files of the copied crate `member` that its `mod` declarations reach
/// from `src/main.rs` or `src/lib.rs`.
fn shipped_files(member: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut todo: Vec<PathBuf> = ["src/main.rs", "src/lib.rs"]
        .iter()
        .map(|f| member.join(f))
        .filter(|f| f.is_file())
        .collect();
    while let Some(file) = todo.pop() {
        let tree = syn::parse_file(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let stem = file.file_stem().unwrap();
        let owns_folder = ["main", "lib", "mod"].iter().any(|s| stem == *s);
        let here = file.parent().unwrap().to_path_buf();
        let children = if owns_folder {
            here.clone()
        } else {
            here.join(stem)
        };
        modules(&tree.items, &here, &children, &mut todo);
        found.push(file);
    }
    found.sort();
    found
}

/// Pushes onto `todo` the files of the `mod name;` declarations among `items`.
/// A `#[path]` is read from `here`, a plain name from `children`.
fn modules(items: &[syn::Item], here: &Path, children: &Path, todo: &mut Vec<PathBuf>) {
    for item in items {
        let syn::Item::Mod(m) = item else { continue };
        let name = m.ident.to_string();
        let path = m
            .attrs
            .iter()
            .find(|a| a.path().is_ident("path"))
            .and_then(|a| match &a.meta {
                syn::Meta::NameValue(syn::MetaNameValue {
                    value:
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s),
                            ..
                        }),
                    ..
                }) => Some(s.value()),
                _ => None,
            });
        match (&m.content, path) {
            (Some((_, inner)), _) => modules(inner, here, &children.join(&name), todo),
            (None, Some(path)) => todo.push(here.join(path)),
            (None, None) => {
                let flat = children.join(format!("{name}.rs"));
                todo.push(if flat.is_file() {
                    flat
                } else {
                    children.join(&name).join("mod.rs")
                });
            }
        }
    }
}

/// `text` with every item marked `#[cfg(test)]` (or `#[cfg(all(test, ...))]`)
/// turned into blank lines, so the lines left keep their numbers.
fn without_tests(text: String) -> String {
    let file = syn::parse_file(&text).unwrap();
    let mut gone = Vec::new();
    test_items(&file.items, &mut gone);
    let mut lines: Vec<&str> = text.lines().collect();
    for (first, last) in gone {
        for line in &mut lines[first - 1..last] {
            *line = "";
        }
    }
    lines.join("\n") + "\n"
}

/// The first and last lines of the test-only items among `items`, looking
/// into modules and impl blocks that ship.
fn test_items(items: &[syn::Item], gone: &mut Vec<(usize, usize)>) {
    for item in items {
        let attrs = match item {
            syn::Item::Mod(m) => &m.attrs,
            syn::Item::Impl(i) => &i.attrs,
            syn::Item::Fn(f) => &f.attrs,
            syn::Item::Use(u) => &u.attrs,
            syn::Item::Struct(s) => &s.attrs,
            syn::Item::Enum(e) => &e.attrs,
            syn::Item::Const(c) => &c.attrs,
            syn::Item::Static(s) => &s.attrs,
            syn::Item::Macro(m) => &m.attrs,
            syn::Item::Trait(t) => &t.attrs,
            syn::Item::Type(t) => &t.attrs,
            _ => continue,
        };
        if attrs.iter().any(only_in_tests) {
            gone.push((item.span().start().line, item.span().end().line));
            continue;
        }
        match item {
            syn::Item::Mod(syn::ItemMod {
                content: Some((_, items)),
                ..
            }) => test_items(items, gone),
            syn::Item::Impl(block) => {
                for inner in &block.items {
                    if let syn::ImplItem::Fn(f) = inner
                        && f.attrs.iter().any(only_in_tests)
                    {
                        gone.push((f.span().start().line, f.span().end().line));
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether `attr` is `#[cfg(test)]` or `#[cfg(all(test, ...))]`.
fn only_in_tests(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    let Ok(meta) = attr.parse_args::<syn::Meta>() else {
        return false;
    };
    match meta {
        syn::Meta::Path(path) => path.is_ident("test"),
        syn::Meta::List(list) if list.path.is_ident("all") => {
            list.tokens.into_iter().any(|t| t.to_string() == "test")
        }
        _ => false,
    }
}

/// The source folder of `client`, with `rest` after it.
fn of(client: &str, rest: &str) -> String {
    format!("crates/{client}-terminal-client/src/{rest}")
}

/// The command line of `client`.
fn cli(client: &str) -> String {
    if client == "nostr" {
        of(client, "commands.rs")
    } else {
        of(client, "cli/**")
    }
}

/// Checks that no file matching `from` but `allowed` depends on one matching `to`.
fn stays_off(from: &str, to: &str, allowed: &[&str]) {
    if allowed.contains(&from) {
        return;
    }
    let selected = pattern(from).except_all(allowed.iter().copied());
    let rule = files_in(&*SHIPPED)
        .in_path(selected)
        .should_not()
        .depend_on_files()
        .in_path(to);
    assert_passes!(rule);
}

#[test]
fn every_crate_takes_the_lints_of_the_workspace() {
    let root = checkout();
    let mut manifests: Vec<PathBuf> = members(&root)
        .iter()
        .map(|m| m.join("Cargo.toml"))
        .collect();
    manifests.push(root.join("architecture/Cargo.toml"));
    for manifest in manifests {
        let text = std::fs::read_to_string(&manifest).unwrap();
        assert!(
            text.contains("\n[lints]\nworkspace = true\n"),
            "{} does not take the workspace lints",
            manifest.display()
        );
    }
}

#[test]
fn the_api_client_knows_neither_the_command_line_nor_the_full_screen() {
    for client in CLIENTS {
        stays_off(&of(client, "api/**"), &cli(client), &[]);
        stays_off(&of(client, "api/**"), &of(client, "tui/**"), &[]);
    }
}

#[test]
fn the_command_line_does_not_use_the_full_screen() {
    for client in CLIENTS {
        stays_off(&cli(client), &of(client, "tui/**"), &[]);
    }
}

/// The full screen that still borrows from the command line, one file each.
/// The list may only get shorter.
const TUI_ON_CLI: [&str; 12] = [
    "crates/misskey-terminal-client/src/tui/app.rs",
    "crates/misskey-terminal-client/src/tui/app/report.rs",
    "crates/misskey-terminal-client/src/tui/app/write.rs",
    "crates/misskey-terminal-client/src/tui/view.rs",
    "crates/misskey-terminal-client/src/tui/view/compose.rs",
    "crates/misskey-terminal-client/src/tui/view/report.rs",
    "crates/misskey-terminal-client/src/tui/worker.rs",
    "crates/mastodon-terminal-client/src/tui/app.rs",
    "crates/mastodon-terminal-client/src/tui/app/browse.rs",
    "crates/mastodon-terminal-client/src/tui/app/chat.rs",
    "crates/mastodon-terminal-client/src/tui/view.rs",
    "crates/mastodon-terminal-client/src/tui/worker.rs",
];

#[test]
fn the_full_screen_does_not_use_the_command_line() {
    for client in CLIENTS {
        stays_off(&of(client, "tui/**"), &cli(client), &TUI_ON_CLI);
    }
}

/// The settings that still name a type of the full screen. The list may only
/// get shorter.
const SETTINGS_ON_TUI: [&str; 2] = [
    "crates/misskey-terminal-client/src/config.rs",
    "crates/mastodon-terminal-client/src/config.rs",
];

#[test]
fn the_settings_do_not_know_the_full_screen() {
    for client in CLIENTS {
        stays_off(
            &of(client, "config.rs"),
            &of(client, "tui/**"),
            &SETTINGS_ON_TUI,
        );
    }
}

/// The fields and methods of each struct, by file and name.
fn sizes() -> BTreeMap<(String, String), (usize, usize)> {
    let project = metrics_in(SHIPPED.as_path()).analyze().unwrap();
    let structs: Vec<_> = project
        .types()
        .iter()
        .filter(|t| matches!(t.kind(), TypeKind::Struct))
        .collect();
    let crate_of = |file: &str| file.split('/').take(2).collect::<Vec<_>>().join("/");
    let mut methods = vec![0; structs.len()];
    let mut unowned = Vec::new();
    for file in project.files() {
        for block in file.impls().iter().filter(|i| i.trait_name().is_none()) {
            let written = block.target_type().rsplit("::").next().unwrap();
            let name = renamed(&SHIPPED.join(block.file_path()), written);
            let name = name.as_str();
            // Of the structs of that name in the crate, the one whose folder
            // shares the most with the impl's.
            let owner = structs
                .iter()
                .enumerate()
                .filter(|(_, t)| {
                    t.simple_name() == name
                        && crate_of(t.file_path()) == crate_of(block.file_path())
                })
                .max_by_key(|(_, t)| common_prefix(t.file_path(), block.file_path()))
                .map(|(n, _)| n);
            match owner {
                Some(n) => methods[n] += block.methods().len(),
                None if !project.types().iter().any(|t| {
                    t.simple_name() == name
                        && crate_of(t.file_path()) == crate_of(block.file_path())
                }) =>
                {
                    unowned.push(format!("{}: impl {name}", block.file_path()));
                }
                None => {}
            }
        }
    }
    // An inherent impl is of a type of its crate. One that matches none means
    // the count above missed it.
    assert!(
        unowned.is_empty(),
        "impl blocks of no type the metrics know: {unowned:?}"
    );
    structs
        .iter()
        .zip(methods)
        .map(|(t, m)| {
            (
                (t.file_path().to_string(), t.simple_name().to_string()),
                (t.fields().len(), m),
            )
        })
        .collect()
}

/// The type that `name` stands for in `file`, following a `use ... as name`.
fn renamed(file: &Path, name: &str) -> String {
    fn find(tree: &syn::UseTree, name: &str) -> Option<String> {
        match tree {
            syn::UseTree::Path(p) => find(&p.tree, name),
            syn::UseTree::Rename(r) if r.rename == name => Some(r.ident.to_string()),
            syn::UseTree::Group(g) => g.items.iter().find_map(|t| find(t, name)),
            _ => None,
        }
    }
    let tree = syn::parse_file(&std::fs::read_to_string(file).unwrap()).unwrap();
    tree.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Use(u) => find(&u.tree, name),
            _ => None,
        })
        .unwrap_or_else(|| name.to_string())
}

/// How many leading characters `a` and `b` share.
fn common_prefix(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}

/// Whether `file` holds records, by [`RECORDS`].
fn holds_records(file: &str) -> bool {
    RECORDS
        .iter()
        .any(|r| file.ends_with(r.trim_start_matches('*')))
}

#[test]
fn no_struct_grows_past_its_limit() {
    let ceilings: BTreeMap<_, _> = CEILINGS
        .iter()
        .map(|&(file, name, f, m)| ((file.to_string(), name.to_string()), (f, m)))
        .collect();
    let mut wrong = String::new();
    let measured = sizes();
    for ((file, name), &(fields, methods)) in &measured {
        let most_fields = if holds_records(file) {
            RECORD_FIELDS
        } else {
            FIELDS
        };
        match ceilings.get(&(file.clone(), name.clone())) {
            Some(&(f, m)) if fields > f || methods > m => {
                writeln!(wrong, "{file}: {name} has {fields} fields and {methods} methods, more than its ceiling of {f} and {m}; give the new state or behaviour an owner of its own").unwrap();
            }
            Some(&(f, m)) if fields < f || methods < m => {
                let line = if fields <= most_fields && methods <= METHODS {
                    "remove its line".to_string()
                } else {
                    format!("lower it to {fields} and {methods}")
                };
                writeln!(wrong, "{file}: {name} shrank to {fields} fields and {methods} methods; {line} in CEILINGS").unwrap();
            }
            Some(_) => {}
            None if fields > most_fields || methods > METHODS => {
                writeln!(wrong, "{file}: {name} has {fields} fields and {methods} methods, past the limit of {most_fields} and {METHODS}; split it by what changes together").unwrap();
            }
            None => {}
        }
    }
    for key in ceilings.keys().filter(|k| !measured.contains_key(*k)) {
        writeln!(
            wrong,
            "{}: {} is gone; remove its line in CEILINGS",
            key.0, key.1
        )
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// The free functions, by file, that take a large struct by `&mut`, which
/// would get around the limit on methods. The number of each file may only go
/// down.
const MUT_APP_FUNCTIONS: [(&str, usize); 25] = [
    ("crates/bluesky-terminal-client/src/tui/mod.rs", 2),
    ("crates/bluesky-terminal-client/src/tui/view/compose.rs", 4),
    ("crates/bluesky-terminal-client/src/tui/view/mod.rs", 3),
    ("crates/bluesky-terminal-client/src/tui/view/overlays.rs", 1),
    ("crates/bluesky-terminal-client/src/tui/view/posts.rs", 3),
    ("crates/bluesky-terminal-client/src/tui/view/tabs.rs", 8),
    ("crates/mastodon-terminal-client/src/tui/mod.rs", 1),
    ("crates/mastodon-terminal-client/src/tui/view.rs", 5),
    ("crates/mastodon-terminal-client/src/tui/view/browse.rs", 2),
    ("crates/mastodon-terminal-client/src/tui/view/chat.rs", 1),
    ("crates/mastodon-terminal-client/src/tui/view/deck.rs", 1),
    (
        "crates/mastodon-terminal-client/src/tui/view/edit_profile.rs",
        1,
    ),
    ("crates/misskey-terminal-client/src/tui/mod.rs", 3),
    ("crates/misskey-terminal-client/src/tui/view.rs", 7),
    ("crates/misskey-terminal-client/src/tui/view/browse.rs", 3),
    ("crates/misskey-terminal-client/src/tui/view/chat.rs", 1),
    ("crates/misskey-terminal-client/src/tui/view/compose.rs", 3),
    (
        "crates/misskey-terminal-client/src/tui/view/edit_profile.rs",
        1,
    ),
    ("crates/nostr-terminal-client/src/tui/mod.rs", 2),
    ("crates/nostr-terminal-client/src/tui/state.rs", 1),
    ("crates/nostr-terminal-client/src/tui/view.rs", 5),
    ("crates/terminal-kit/src/composer.rs", 1),
    ("crates/terminal-kit/src/emoji.rs", 1),
    ("crates/terminal-kit/src/files/view.rs", 1),
    ("crates/terminal-kit/src/post.rs", 3),
];

#[test]
fn no_free_function_changes_a_large_struct() {
    let large: Vec<&str> = CEILINGS
        .iter()
        .filter(|c| c.3 > METHODS)
        .map(|c| c.1)
        .collect();
    let mut found = BTreeMap::new();
    for member in members(&SHIPPED) {
        for file in shipped_files(&member) {
            let tree = syn::parse_file(&std::fs::read_to_string(&file).unwrap()).unwrap();
            let count = free_functions_taking(&tree.items, &large);
            if count > 0 {
                let name = file
                    .strip_prefix(&*SHIPPED)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                found.insert(name, count);
            }
        }
    }
    let allowed: BTreeMap<String, usize> = MUT_APP_FUNCTIONS
        .iter()
        .map(|&(f, n)| (f.to_string(), n))
        .collect();
    assert_eq!(
        found, allowed,
        "a free function takes `&mut` of one of {large:?}; make it a method of a smaller owner, or update MUT_APP_FUNCTIONS when one went away"
    );
}

/// How many free functions among `items` (and in their modules) take `&mut` of one of `names`.
fn free_functions_taking(items: &[syn::Item], names: &[&str]) -> usize {
    items
        .iter()
        .map(|item| match item {
            syn::Item::Fn(f) => usize::from(f.sig.inputs.iter().any(|input| match input {
                syn::FnArg::Typed(arg) => mut_of(&arg.ty, names),
                syn::FnArg::Receiver(_) => false,
            })),
            syn::Item::Mod(syn::ItemMod {
                content: Some((_, items)),
                ..
            }) => free_functions_taking(items, names),
            _ => 0,
        })
        .sum()
}

/// Whether `ty` is `&mut` of one of `names`.
fn mut_of(ty: &syn::Type, names: &[&str]) -> bool {
    let syn::Type::Reference(reference) = ty else {
        return false;
    };
    let syn::Type::Path(path) = &*reference.elem else {
        return false;
    };
    reference.mutability.is_some()
        && path
            .path
            .segments
            .last()
            .is_some_and(|s| names.iter().any(|n| s.ident == n))
}

#[test]
fn the_copy_leaves_out_tests_and_keeps_line_numbers() {
    let text = "fn shipped() {}\n#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\n#[cfg(all(test, unix))]\nfn also() {}\n#[cfg(any(test, windows))]\nfn kept() {}\nimpl A {\n    #[cfg(test)]\n    fn only_for_tests(&self) {}\n    fn kept(&self) {}\n}\n";
    let copy = without_tests(text.to_string());
    let lines: Vec<&str> = copy.lines().collect();
    assert_eq!(lines.len(), text.lines().count());
    assert_eq!(lines[0], "fn shipped() {}");
    assert!(lines[1..7].iter().all(|l| l.is_empty()), "{copy}");
    assert_eq!(lines[8], "fn kept() {}");
    assert!(lines[10].is_empty() && lines[11].is_empty(), "{copy}");
    assert_eq!(lines[12], "    fn kept(&self) {}");
}
