//! Besides the migrations' rerun, writes the modules of the docs' previews into `OUT_DIR`, which
//! `tests/docs_previews.rs` compiles: each page of `docs/` whose front matter has `preview` gets a
//! module that includes the page's first `rust,standalone_crate` sample, with rustdoc's hidden lines
//! shown, and a `scene` function that calls the sample's own builder.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use syn::{ImplItem, Item, Type};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=../../docs");

    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let samples = out.join("docs_previews");
    let mut pages = Vec::new();
    markdown_files(&docs, &mut pages);
    pages.sort();

    let (mut modules, mut scenes) = (String::new(), String::new());
    for path in pages {
        let page = path.strip_prefix(&docs).unwrap().with_extension("");
        let page = page.to_str().unwrap().replace('\\', "/");
        let markdown = fs::read_to_string(&path).unwrap();
        if !has_preview(&markdown) {
            continue;
        }
        let sample = first_sample(&markdown)
            .unwrap_or_else(|| panic!("docs/{page}.md has a `preview` but no `rust,standalone_crate` sample"));
        let call = scene_call(&page, &sample);
        let file = samples.join(format!("{page}.rs"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, &sample).unwrap();
        let module = page.replace(['/', '-'], "_");
        writeln!(
            modules,
            "#[allow(dead_code, unused_imports)]\nmod {module} {{\n    include!({file:?});\n\n    pub fn scene() -> ::serde_json::Value {{\n        {call}\n    }}\n}}\n"
        )
        .unwrap();
        writeln!(scenes, "        ({page:?}, {module}::scene()),").unwrap();
    }
    let index = format!(
        "{modules}\n/// Each preview's page, as `forms/text-input`, with its scene.\nfn scenes() -> Vec<(&'static str, ::serde_json::Value)> {{\n    vec![\n{scenes}    ]\n}}\n"
    );
    fs::write(out.join("docs_previews.rs"), index).unwrap();
}

fn markdown_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
}

/// Whether the page's front matter, between its first two `---` lines, has a `preview` key.
fn has_preview(markdown: &str) -> bool {
    let mut lines = markdown.lines();
    lines.next() == Some("---")
        && lines
            .take_while(|line| *line != "---")
            .any(|line| line.starts_with("preview:"))
}

/// The code of the page's first `rust,standalone_crate` sample, as rustdoc compiles it: a hidden line
/// (`# ` or a lone `#`) shown, and `##` read as `#`.
fn first_sample(markdown: &str) -> Option<String> {
    let mut code: Option<String> = None;
    for event in Parser::new(markdown) {
        match (&mut code, event) {
            (None, Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))) => {
                let attributes = info.split(['{', ' ']).next().unwrap_or_default();
                if attributes.split(',').any(|attribute| attribute == "standalone_crate")
                    && attributes.split(',').all(|attribute| attribute != "compile_fail")
                {
                    code = Some(String::new());
                }
            }
            (Some(code), Event::Text(text)) => code.push_str(&text),
            (Some(_), Event::End(TagEnd::CodeBlock)) => break,
            _ => {}
        }
    }
    Some(code?.lines().map(shown).collect::<Vec<_>>().join("\n") + "\n")
}

fn shown(line: &str) -> &str {
    let trimmed = line.trim_start();
    match trimmed {
        "#" => "",
        _ if trimmed.starts_with("##") => &trimmed[1..],
        _ => trimmed.strip_prefix("# ").unwrap_or(line),
    }
}

/// The expression that makes the scene of `page`'s section from the sample's builder: a resource's
/// form, list page or infolist, or the sample's free `form`, `table` or `infolist` function.
fn scene_call(page: &str, sample: &str) -> String {
    let file = syn::parse_file(sample).unwrap_or_else(|error| panic!("docs/{page}.md's sample doesn't parse: {error}"));
    let (builder, scene) = match page.split('/').next() {
        Some("forms") => ("form", "form_scene"),
        Some("tables") => ("table", "list_scene"),
        Some("infolists") => ("infolist", "infolist_scene"),
        _ => panic!("docs/{page}.md has a `preview`, which only the forms, tables and infolists pages draw"),
    };
    let resource = file.items.iter().find_map(|item| match item {
        Item::Impl(block)
            if block.trait_.is_none()
                && block.attrs.iter().any(|attribute| {
                    let segments: Vec<_> = attribute
                        .path()
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect();
                    segments == ["halogen", "resource"]
                }) =>
        {
            let Type::Path(path) = &*block.self_ty else { return None };
            let has_builder = block
                .items
                .iter()
                .any(|item| matches!(item, ImplItem::Fn(function) if function.sig.ident == builder));
            Some((path.path.segments.last()?.ident.to_string(), has_builder))
        }
        _ => None,
    });
    let has_free = file
        .items
        .iter()
        .any(|item| matches!(item, Item::Fn(function) if function.sig.ident == builder));
    let new = match builder {
        "form" => "::halogen::form::Form::new()",
        "table" => "::halogen::table::Table::new()",
        _ => "::halogen::entries::Infolist::new()",
    };
    match resource {
        Some((resource, _)) if builder == "table" => format!("super::{scene}::<{resource}>()"),
        Some((resource, true)) => format!("super::{scene}({resource}::{builder}({new}))"),
        _ if has_free && builder != "table" => format!("super::{scene}({builder}({new}))"),
        _ => panic!("docs/{page}.md's first sample has no `{builder}` to preview, or a list page without its resource"),
    }
}
