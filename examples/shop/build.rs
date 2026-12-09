//! Besides the migrations' rerun, writes the modules of the docs' previews into `OUT_DIR`, which
//! `tests/docs_previews.rs` compiles: each page of `docs/` whose front matter has `preview` gets a
//! module that includes the page's first `rust,standalone_crate` sample, with rustdoc's hidden lines
//! shown, and a `scene` function that calls the sample's own builder. A sample that shows a resource's
//! `infolist` as a free function gets it back inside a `#[halogen::resource]` of its model, which
//! names the relations of its relationship entries as it does in an app.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use quote::{ToTokens, format_ident};
use syn::{GenericArgument, ImplItem, Item, ItemFn, PathArguments, ReturnType, Type};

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
        let (code, call) = preview(&page, &sample);
        let file = samples.join(format!("{page}.rs"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, code).unwrap();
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

/// The sample's code and the expression that makes the scene of `page`'s section from its builder: a
/// resource's form, list page or infolist, or the sample's free `form` function. A free `infolist`
/// function goes into a resource of its model, `Preview`, with the model's policy and an empty form and
/// table, since only a resource's infolist names the relations of its relationship entries.
fn preview(page: &str, sample: &str) -> (String, String) {
    let mut file =
        syn::parse_file(sample).unwrap_or_else(|error| panic!("docs/{page}.md's sample doesn't parse: {error}"));
    let builder = match page.split('/').next() {
        Some("forms") => "form",
        Some("tables") => "table",
        Some("infolists") => "infolist",
        _ => panic!("docs/{page}.md has a `preview`, which only the forms, tables and infolists pages draw"),
    };
    let call = |resource: &str| match builder {
        "form" => format!("super::form_scene({resource}::form(::halogen::form::Form::new()))"),
        "table" => format!("super::list_scene::<{resource}>()"),
        _ => format!("super::infolist_scene::<{resource}>()"),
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
    let free = file
        .items
        .iter()
        .position(|item| matches!(item, Item::Fn(function) if function.sig.ident == builder));
    match (resource, free) {
        (Some((resource, has_builder)), _) if has_builder || builder == "table" => (sample.to_owned(), call(&resource)),
        (None, Some(_)) if builder == "form" => (
            sample.to_owned(),
            "super::form_scene(form(::halogen::form::Form::new()))".to_owned(),
        ),
        (None, Some(index)) if builder == "infolist" => {
            let Item::Fn(function) = file.items.remove(index) else {
                unreachable!()
            };
            let model = model_of(page, &function);
            let policy = format_ident!("{}Policy", model.segments.last().unwrap().ident);
            file.items.push(syn::parse_quote! {
                #[halogen::resource(model = #model, policy = crate::models::#policy)]
                impl Preview {
                    #function

                    fn form(form: ::halogen::form::Form<#model>) -> ::halogen::form::Form<#model> {
                        form
                    }

                    fn table(table: ::halogen::table::Table<#model>) -> ::halogen::table::Table<#model> {
                        table
                    }
                }
            });
            (file.into_token_stream().to_string(), call("Preview"))
        }
        _ => panic!("docs/{page}.md's first sample has no `{builder}` to preview, or a list page without its resource"),
    }
}

/// The model of a free builder, `Order` in `fn infolist(infolist: Infolist<Order>) -> Infolist<Order>`.
fn model_of(page: &str, function: &ItemFn) -> syn::Path {
    let ReturnType::Type(_, output) = &function.sig.output else {
        panic!("docs/{page}.md's `{}` returns nothing", function.sig.ident)
    };
    let Type::Path(path) = &**output else {
        panic!("docs/{page}.md's `{}` doesn't return a builder", function.sig.ident)
    };
    let PathArguments::AngleBracketed(arguments) = &path.path.segments.last().unwrap().arguments else {
        panic!("docs/{page}.md's `{}` doesn't name its model", function.sig.ident)
    };
    match arguments.args.first() {
        Some(GenericArgument::Type(Type::Path(model))) => model.path.clone(),
        _ => panic!("docs/{page}.md's `{}` doesn't name its model", function.sig.ident),
    }
}
