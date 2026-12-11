//! Besides the migrations' rerun, writes the modules of the docs' previews into `OUT_DIR`, which
//! `tests/docs_previews.rs` compiles. A sample of the Rust edition's pages, `docs/rust/`, asks for its live
//! preview with a `preview`
//! attribute in its fence, `rust,standalone_crate {title="…" preview="<alt text>"}`. Each such sample
//! gets a module that includes its code, with rustdoc's hidden lines shown, and a `scene` function that
//! calls the sample's own builder and draws its component as the page's section shows it. The scene is
//! named after the page and the sample's place among the page's fenced code blocks, from 1:
//! `forms/text-input/3` is the third block of `docs/rust/forms/text-input.md`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use quote::{ToTokens, format_ident};
use syn::visit::{self, Visit};
use syn::{
    Block, Expr, ExprCall, ExprPath, FnArg, GenericArgument, ImplItem, ImplItemFn, Item, ItemFn, Pat, PathArguments,
    ReturnType, Signature, Stmt, Type,
};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=../../../docs/rust");

    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/rust");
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
        for sample in previewed_samples(&markdown) {
            let name = format!("{page}/{}", sample.position);
            let (code, call) = preview(&name, &sample.code);
            let file = samples.join(format!("{name}.rs"));
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, code).unwrap();
            let module = format!("{}_{}", page.replace(['/', '-'], "_"), sample.position);
            writeln!(
                modules,
                "#[allow(dead_code, unused_imports)]\nmod {module} {{\n    include!({file:?});\n\n    pub fn scene() -> ::serde_json::Value {{\n        {call}\n    }}\n}}\n"
            )
            .unwrap();
            writeln!(scenes, "        ({name:?}, {module}::scene()),").unwrap();
        }
    }
    let index = format!(
        "{modules}\n/// Each preview's name, as `forms/text-input/3`, with its scene.\nfn scenes() -> Vec<(&'static str, ::serde_json::Value)> {{\n    vec![\n{scenes}    ]\n}}\n"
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

/// A sample whose fence has a `preview`: its place among the page's fenced code blocks, from 1, and its
/// code as rustdoc compiles it.
struct Sample {
    position: usize,
    code: String,
}

/// The page's samples that ask for a preview. `rust/halogen/tests/docs.rs` checks that each is a
/// compiled `rust,standalone_crate` sample with alt text.
fn previewed_samples(markdown: &str) -> Vec<Sample> {
    let (mut samples, mut position) = (Vec::new(), 0);
    let mut open: Option<Sample> = None;
    for event in Parser::new(markdown) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                position += 1;
                if attribute(&info, "preview").is_some() {
                    open = Some(Sample {
                        position,
                        code: String::new(),
                    });
                }
            }
            Event::Text(text) => {
                if let Some(sample) = &mut open {
                    sample.code.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(mut sample) = open.take() {
                    sample.code = sample.code.lines().map(shown).collect::<Vec<_>>().join("\n") + "\n";
                    samples.push(sample);
                }
            }
            _ => {}
        }
    }
    samples
}

/// The value of `key` in a fence's attribute block, as `preview` in `rust {title="…" preview="…"}`. A
/// value holds no `"`, which would make rustdoc drop the sample.
fn attribute<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    let block = info.split_once('{')?.1.trim_end().strip_suffix('}')?;
    let parts: Vec<&str> = block.split('"').collect();
    parts
        .chunks(2)
        .find(|pair| pair[0].trim().strip_suffix('=') == Some(key))
        .and_then(|pair| pair.get(1).copied())
}

/// A line of a sample as rustdoc compiles it: a hidden line (`# ` or a lone `#`) shown, and `##` read
/// as `#`.
fn shown(line: &str) -> &str {
    let trimmed = line.trim_start();
    match trimmed {
        "#" => "",
        _ if trimmed.starts_with("##") => &trimmed[1..],
        _ => trimmed.strip_prefix("# ").unwrap_or(line),
    }
}

/// What a page's preview draws, from its section: a resource's form on its Edit page (`forms/` and
/// `layouts/`), its list page (`tables/`), its infolist on its View page (`infolists/`), an action's modal
/// open over its page's header (`actions/`), a widget (`widgets/`), a resource's whole page (`resources/`)
/// or a notification's toast (`notifications/`).
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Form,
    List,
    Infolist,
    Action,
    Widget,
    ResourcePage,
    Notification,
}

impl Kind {
    fn of(name: &str) -> Kind {
        match name.split('/').next() {
            Some("forms" | "layouts") => Kind::Form,
            Some("tables") => Kind::List,
            Some("infolists") => Kind::Infolist,
            Some("actions") => Kind::Action,
            Some("widgets") => Kind::Widget,
            Some("resources") => Kind::ResourcePage,
            Some("notifications") => Kind::Notification,
            _ => panic!(
                "docs/rust/{name} has a `preview`, which only the forms, layouts, tables, infolists, actions, \
                 widgets, resources and notifications pages draw"
            ),
        }
    }

    /// The resource's builder that holds the kind's components.
    fn builder(self) -> &'static str {
        match self {
            Kind::Form => "form",
            Kind::List => "table",
            Kind::Infolist => "infolist",
            Kind::Action | Kind::Widget | Kind::ResourcePage | Kind::Notification => {
                unreachable!("{} has no builder", self.section())
            }
        }
    }

    /// The expression that makes the scene of `resource`'s builder.
    fn scene(self, resource: &str) -> String {
        match self {
            Kind::Form => format!("super::form_scene({resource}::form(::halogen::form::Form::new()))"),
            Kind::List => format!("super::list_scene::<{resource}>()"),
            Kind::Infolist => format!("super::infolist_scene::<{resource}>()"),
            Kind::Action | Kind::Widget | Kind::ResourcePage | Kind::Notification => {
                unreachable!("{} has no builder", self.section())
            }
        }
    }

    fn section(self) -> &'static str {
        match self {
            Kind::Form => "forms",
            Kind::List => "tables",
            Kind::Infolist => "infolists",
            Kind::Action => "actions",
            Kind::Widget => "widgets",
            Kind::ResourcePage => "resources",
            Kind::Notification => "notifications",
        }
    }
}

/// The sample's code and the expression that makes its scene. The sample shows its component in one of
/// three ways:
///
/// - a `#[halogen::resource]` impl, whose builder of the kind the scene draws;
/// - a free builder function, `fn form(form: Form<Product>) -> Form<Product>`, as most option samples
///   hold behind hidden lines;
/// - a component's expression in `main`, `let _ = TextInput::new(Customer::email).email();` or
///   `IconColumn::new(Product::featured).boolean();`.
///
/// A form takes its free function or its component as it is. A list or an infolist goes into a resource
/// of its model, `Preview`, with the model's policy, since only a resource's table and infolist name the
/// relations of their relationship columns and entries. A struct of the sample's that derives
/// `halogen::Input` gets the samples' trait with no records, so that its form shows on a Create page.
fn preview(name: &str, sample: &str) -> (String, String) {
    let mut file =
        syn::parse_file(sample).unwrap_or_else(|error| panic!("docs/rust/{name}'s sample doesn't parse: {error}"));
    let kind = Kind::of(name);
    let call = match kind {
        Kind::Action => Some(action_call(name, &file)),
        Kind::Widget => Some(widget_call(name, &file)),
        Kind::ResourcePage => Some(resource_page_call(name, &file)),
        Kind::Notification => Some(notification_call(name, &file)),
        _ => None,
    };
    if let Some(call) = call {
        return (file.into_token_stream().to_string(), call);
    }
    let builder = kind.builder();
    let inputs: Vec<_> = file.items.iter().filter_map(input_struct).collect();
    for input in inputs {
        file.items.push(syn::parse_quote!(impl super::Sample for #input {}));
    }

    if let Some(resource) = resource_with(&file, builder, kind) {
        return (file.into_token_stream().to_string(), kind.scene(&resource));
    }
    let free = file
        .items
        .iter()
        .position(|item| matches!(item, Item::Fn(function) if function.sig.ident == builder));
    if let Some(index) = free {
        if kind == Kind::Form {
            return (
                file.into_token_stream().to_string(),
                "super::form_scene(form(::halogen::form::Form::new()))".to_owned(),
            );
        }
        let Item::Fn(function) = file.items.remove(index) else {
            unreachable!()
        };
        let model = model_of(name, &function);
        file.items.push(preview_resource(kind, &model, function));
        return (file.into_token_stream().to_string(), kind.scene("Preview"));
    }
    let component = component_in_main(&file)
        .unwrap_or_else(|| panic!("docs/rust/{name}'s sample has no `{builder}` or component to preview"));
    match kind {
        Kind::Form => {
            let call = format!(
                "super::form_scene(::halogen::form::Form::new().components(({},)))",
                component.to_token_stream()
            );
            (file.into_token_stream().to_string(), call)
        }
        _ => {
            let model = model_in(&component)
                .unwrap_or_else(|| panic!("docs/rust/{name}'s component names no column of a model"));
            let function: ItemFn = match kind {
                Kind::List => syn::parse_quote! {
                    fn table(table: ::halogen::table::Table<#model>) -> ::halogen::table::Table<#model> {
                        table.columns((#component,))
                    }
                },
                _ => syn::parse_quote! {
                    fn infolist(
                        infolist: ::halogen::entries::Infolist<#model>,
                    ) -> ::halogen::entries::Infolist<#model> {
                        infolist.components((#component,))
                    }
                },
            };
            file.items.push(preview_resource(kind, &model, function));
            (file.into_token_stream().to_string(), kind.scene("Preview"))
        }
    }
}

/// The scene of the sample's action: the first `impl Action<R> for A`, on the first sample record of `R`,
/// or `impl ResourceAction<R> for A`, from `R`'s list. Its modal opens as a click on its trigger opens it.
fn action_call(name: &str, file: &syn::File) -> String {
    file.items
        .iter()
        .find_map(|item| {
            let Item::Impl(block) = item else { return None };
            let (_, path, _) = block.trait_.as_ref()?;
            let trait_ = path.segments.last()?;
            let PathArguments::AngleBracketed(arguments) = &trait_.arguments else {
                return None;
            };
            let Some(GenericArgument::Type(resource)) = arguments.args.first() else {
                return None;
            };
            let (resource, action) = (resource.to_token_stream(), block.self_ty.to_token_stream());
            let add = match trait_.ident.to_string().as_str() {
                "Action" => "add",
                "ResourceAction" => "add_resource_action",
                _ => return None,
            };
            Some(format!(
                "super::action_scene(::halogen::action::Actions::<{resource}>::new().{add}::<{action}>())"
            ))
        })
        .unwrap_or_else(|| {
            panic!("docs/rust/{name}'s sample has no `impl Action<R>` or `impl ResourceAction<R>` to preview")
        })
}

/// The scene of the widget content that the sample's free function returns, as a stats overview's
/// `fn overview() -> StatsOverviewWidget`, a stat's `fn stat() -> Stat` or a chart's
/// `fn chart() -> ChartWidget`, none of which reads the database. A `Widget`'s own content does, and has no
/// preview.
fn widget_call(name: &str, file: &syn::File) -> String {
    file.items
        .iter()
        .find_map(|item| {
            let Item::Fn(function) = item else { return None };
            let ReturnType::Type(_, output) = &function.sig.output else {
                return None;
            };
            let output = output.to_token_stream().to_string();
            let is_content = ["StatsOverviewWidget", "Stat", "ChartWidget"].iter().any(|content| {
                output
                    .split(|char: char| !char.is_alphanumeric())
                    .any(|word| word == *content)
            });
            is_content.then(|| format!("super::widget_scene({}())", function.sig.ident))
        })
        .unwrap_or_else(|| panic!("docs/rust/{name}'s sample returns no widget content from a free function"))
}

/// The scene of the sample's `#[halogen::resource]` impl, on the page that it shapes: its View page when it
/// declares an `infolist` or `view_header_actions`, its edit page with `edit_header_actions`, its create
/// page with `create_header_actions`, and else the page that the docs page is about, the View page's,
/// the Edit page's or the Create page's, or its list.
fn resource_page_call(name: &str, file: &syn::File) -> String {
    let (resource, functions) = file
        .items
        .iter()
        .find_map(|item| {
            let Item::Impl(block) = item else { return None };
            let is_resource = block.trait_.is_none()
                && block.attrs.iter().any(|attribute| {
                    let segments: Vec<_> = attribute
                        .path()
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect();
                    segments == ["halogen", "resource"]
                });
            let functions: Vec<String> = block
                .items
                .iter()
                .filter_map(|item| match item {
                    ImplItem::Fn(function) => Some(function.sig.ident.to_string()),
                    _ => None,
                })
                .collect();
            is_resource.then(|| (block.self_ty.to_token_stream().to_string(), functions))
        })
        .unwrap_or_else(|| panic!("docs/rust/{name}'s sample has no `#[halogen::resource]` to preview"));
    let has = |function: &str| functions.iter().any(|name| name == function);
    let page = match () {
        _ if has("infolist") || has("view_header_actions") => "view",
        _ if has("edit_header_actions") => "edit",
        _ if has("create_header_actions") => "create",
        _ if name.starts_with("resources/view-page/") => "view",
        _ if name.starts_with("resources/edit-page/") => "edit",
        _ if name.starts_with("resources/create-page/") => "create",
        _ => "index",
    };
    format!(
        "super::resource_page_scene::<{resource}>({page:?}, |record| {resource}::form(::halogen::form::Form::new()).format_states(record).unwrap())"
    )
}

/// The methods that deliver a notification: as a toast on the next page, to a user's stored notifications
/// or to their open pages.
const DELIVERIES: &[&str] = &["send", "send_to_database", "broadcast"];

/// The types of a function's parameters that a notification's preview gives their default, as the URL of
/// an action, which its toast doesn't show.
const PLAIN: &[&str] = &[
    "String",
    "& str",
    "& 'static str",
    "i32",
    "i64",
    "u32",
    "u64",
    "usize",
    "bool",
];

/// The scene of the toast of the first notification that the sample builds: `Notification::new(..)` and
/// its builder's calls, up to the call that delivers it. The notification may read its function's
/// parameters of plain types, which take their default; one that reads a record, a user, `self` or a
/// value that its function computes, such as a resource's URL, needs a request or the database, and has
/// no preview.
fn notification_call(name: &str, file: &syn::File) -> String {
    #[derive(Default)]
    struct First<'a> {
        function: Option<(&'a Signature, &'a Block)>,
        found: Option<(&'a Expr, Option<(&'a Signature, &'a Block)>)>,
    }

    impl<'a> Visit<'a> for First<'a> {
        fn visit_item_fn(&mut self, function: &'a ItemFn) {
            let outer = self.function.replace((&function.sig, &function.block));
            visit::visit_item_fn(self, function);
            self.function = outer;
        }

        fn visit_impl_item_fn(&mut self, function: &'a ImplItemFn) {
            let outer = self.function.replace((&function.sig, &function.block));
            visit::visit_impl_item_fn(self, function);
            self.function = outer;
        }

        fn visit_expr(&mut self, expr: &'a Expr) {
            if self.found.is_some() {
                return;
            }
            if is_notification(expr) {
                self.found = Some((expr, self.function));
                return;
            }
            visit::visit_expr(self, expr);
        }
    }

    let mut first = First::default();
    first.visit_file(file);
    let (notification, function) = first
        .found
        .unwrap_or_else(|| panic!("docs/rust/{name}'s sample builds no `Notification::new(..)` to preview"));
    let notification = notification.to_token_stream().to_string();
    let reads = |name: &str| {
        notification
            .split(|char: char| !char.is_alphanumeric() && char != '_')
            .any(|word| word == name)
    };
    let mut bindings = String::new();
    if let Some((signature, block)) = function {
        for statement in &block.stmts {
            let Stmt::Local(local) = statement else { continue };
            let pattern = match &local.pat {
                Pat::Type(typed) => &*typed.pat,
                pattern => pattern,
            };
            if let Pat::Ident(local) = pattern
                && reads(&local.ident.to_string())
            {
                panic!(
                    "docs/rust/{name}'s notification reads `{}`, which its function computes, and has no preview",
                    local.ident
                );
            }
        }
        for input in &signature.inputs {
            let (parameter, ty) = match input {
                FnArg::Receiver(_) => ("self".to_owned(), "Self".to_owned()),
                FnArg::Typed(typed) => match &*typed.pat {
                    Pat::Ident(pattern) => (pattern.ident.to_string(), typed.ty.to_token_stream().to_string()),
                    _ => continue,
                },
            };
            if !reads(&parameter) {
                continue;
            }
            assert!(
                PLAIN.contains(&ty.as_str()),
                "docs/rust/{name}'s notification reads `{parameter}`, a `{ty}`, which a preview has no value for"
            );
            writeln!(bindings, "let {parameter}: {ty} = ::std::default::Default::default();").unwrap();
        }
    }
    format!("{bindings}super::notification_scene({notification})")
}

/// Whether `expr` builds a notification: `Notification::new(..)`, and its builder's calls before the one
/// that delivers it.
fn is_notification(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(call) => {
            !DELIVERIES.contains(&call.method.to_string().as_str()) && is_notification(&call.receiver)
        }
        Expr::Call(call) => matches!(&*call.func, Expr::Path(path) if {
            let segments: Vec<String> = path.path.segments.iter().map(|segment| segment.ident.to_string()).collect();
            segments.ends_with(&["Notification".to_owned(), "new".to_owned()])
        }),
        _ => false,
    }
}

/// The name of the sample's `#[halogen::resource]` that draws `kind`: one with the kind's builder, or
/// any for a list, whose resource always has a table.
fn resource_with(file: &syn::File, builder: &str, kind: Kind) -> Option<String> {
    file.items.iter().find_map(|item| {
        let Item::Impl(block) = item else { return None };
        let is_resource = block.trait_.is_none()
            && block.attrs.iter().any(|attribute| {
                let segments: Vec<_> = attribute
                    .path()
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect();
                segments == ["halogen", "resource"]
            });
        let Type::Path(path) = &*block.self_ty else { return None };
        let has_builder = block
            .items
            .iter()
            .any(|item| matches!(item, ImplItem::Fn(function) if function.sig.ident == builder));
        (is_resource && (has_builder || kind == Kind::List))
            .then(|| path.path.segments.last().unwrap().ident.to_string())
    })
}

/// A resource of `model`, with the model's policy, whose builder of `kind` is `function` and whose
/// others are empty.
fn preview_resource(kind: Kind, model: &syn::Path, function: ItemFn) -> Item {
    let policy = format_ident!("{}Policy", model.segments.last().unwrap().ident);
    let form: ItemFn = syn::parse_quote! {
        fn form(form: ::halogen::form::Form<#model>) -> ::halogen::form::Form<#model> {
            form
        }
    };
    let table: ItemFn = syn::parse_quote! {
        fn table(table: ::halogen::table::Table<#model>) -> ::halogen::table::Table<#model> {
            table
        }
    };
    let builders = match kind {
        Kind::List => vec![form, function],
        _ => vec![function, form, table],
    };
    syn::parse_quote! {
        #[halogen::resource(model = #model, policy = crate::models::#policy)]
        impl Preview {
            #(#builders)*
        }
    }
}

/// The name of a struct that derives `halogen::Input`, as an action's or a repeater's item's.
fn input_struct(item: &Item) -> Option<syn::Ident> {
    let Item::Struct(item) = item else { return None };
    let derives_input = item.attrs.iter().any(|attribute| {
        attribute.path().is_ident("derive")
            && attribute
                .to_token_stream()
                .to_string()
                .split([' ', ',', '(', ')'])
                .any(|word| word == "Input")
    });
    derives_input.then(|| item.ident.clone())
}

/// The component that the sample's `main` builds: `let _ = <component>;` or `<component>;`.
fn component_in_main(file: &syn::File) -> Option<Expr> {
    let main = file.items.iter().find_map(|item| match item {
        Item::Fn(function) if function.sig.ident == "main" => Some(function),
        _ => None,
    })?;
    let mut components = main.block.stmts.iter().filter_map(|statement| match statement {
        Stmt::Local(local) => local.init.as_ref().map(|init| (*init.expr).clone()),
        Stmt::Expr(expr, _) => Some(expr.clone()),
        _ => None,
    });
    let component = components.next()?;
    components.next().is_none().then_some(component)
}

/// The model of a free builder, `Order` in `fn infolist(infolist: Infolist<Order>) -> Infolist<Order>`.
fn model_of(name: &str, function: &ItemFn) -> syn::Path {
    let ReturnType::Type(_, output) = &function.sig.output else {
        panic!("docs/rust/{name}'s `{}` returns nothing", function.sig.ident)
    };
    let Type::Path(path) = &**output else {
        panic!("docs/rust/{name}'s `{}` doesn't return a builder", function.sig.ident)
    };
    let PathArguments::AngleBracketed(arguments) = &path.path.segments.last().unwrap().arguments else {
        panic!("docs/rust/{name}'s `{}` doesn't name its model", function.sig.ident)
    };
    match arguments.args.first() {
        Some(GenericArgument::Type(Type::Path(model))) => model.path.clone(),
        _ => panic!("docs/rust/{name}'s `{}` doesn't name its model", function.sig.ident),
    }
}

/// The model whose column a component names first, `Product` in
/// `IconColumn::new(Product::featured).boolean()`: the path before a column, `Product::featured`, which
/// is the first path to a lowercase item that isn't the function of a call.
fn model_in(component: &Expr) -> Option<syn::Path> {
    #[derive(Default)]
    struct FirstColumn(Option<syn::Path>);

    impl<'a> Visit<'a> for FirstColumn {
        fn visit_expr_call(&mut self, call: &'a ExprCall) {
            for argument in &call.args {
                self.visit_expr(argument);
            }
        }

        fn visit_expr_path(&mut self, path: &'a ExprPath) {
            let segments = &path.path.segments;
            let is_column = segments.len() >= 2
                && segments
                    .last()
                    .unwrap()
                    .ident
                    .to_string()
                    .starts_with(|char: char| char.is_ascii_lowercase())
                && segments[segments.len() - 2]
                    .ident
                    .to_string()
                    .starts_with(|char: char| char.is_ascii_uppercase());
            if self.0.is_none() && is_column {
                let mut model = path.path.clone();
                model.segments.pop();
                model.segments.pop_punct();
                self.0 = Some(model);
            }
        }
    }

    let mut found = FirstColumn::default();
    found.visit_expr(component);
    found.0
}
