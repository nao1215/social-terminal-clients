use quote::quote;
use std::{env, fs, path::PathBuf};

/// Copy the named items out of a source file so the harness tests the real code.
fn items(source: &str, wanted: &[&str]) -> Vec<syn::Item> {
    println!("cargo:rerun-if-changed={source}");
    let file = syn::parse_file(&fs::read_to_string(source).unwrap()).unwrap();
    let items: Vec<_> = file
        .items
        .into_iter()
        .filter(|item| match item {
            syn::Item::Enum(e) => wanted.iter().any(|name| e.ident == name),
            syn::Item::Fn(f) => wanted.iter().any(|name| f.sig.ident == name),
            _ => false,
        })
        .collect();
    assert_eq!(
        items.len(),
        wanted.len(),
        "Link parser items in {source} changed; update the harness"
    );
    items
}

fn main() {
    let mut all = items("../src/api/mod.rs", &["Next", "next_of", "percent_encode"]);
    all.extend(items("../src/query.rs", &["decode_query_component"]));
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("link.rs"),
        quote!(#(#all)*).to_string(),
    )
    .unwrap();
}
