//! Edits of the host's Rust files, at the places that syn finds in them. Each one returns the source as
//! it is when it has the change already, and `None` when the file doesn't parse or isn't laid out as
//! expected, so that the command prints the code to add instead of guessing. rustfmt, which formats
//! every Rust file that a generator writes, orders what they insert and breaks its lines.

use std::ops::Range;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Block, Expr, ExprCall, ExprMethodCall, File, GenericArgument, Ident, ImplItem, ImplItemFn, Item, ItemImpl, ItemMod,
    ItemUse, Pat, Path, Stmt, Type, UseTree, Visibility,
};

use super::model::reexports;
use super::stub::use_path;

/// The trait of a resource's builders.
pub(super) const RESOURCE_HOOKS: &str = "ResourceHooks";

/// The panel's calls that register what it shows, which another one follows.
const REGISTRATIONS: [&str; 5] = ["resource", "page", "custom_page", "profile", "plugin"];

/// `source` as a file of Rust. `syn::parse_file` would cut a byte order mark or a shebang off first, which
/// shifts every span.
pub(super) fn parse(source: &str) -> Option<File> {
    syn::parse_str(source).ok()
}

/// The bytes of the parsed source that `span` covers.
pub(super) fn range(span: Span) -> Range<usize> {
    span.byte_range()
}

/// `source` with `text` at the byte `at`.
pub(super) fn insert(source: &str, at: usize, text: &str) -> String {
    format!("{}{text}{}", &source[..at], &source[at..])
}

/// `source` with `lines` below the code that ends at `at`, and below a comment on the rest of its line.
fn insert_below(source: &str, at: usize, lines: &str) -> String {
    let rest = source[at..].lines().next().unwrap_or_default();
    let comment = if rest.trim_start().starts_with("//") {
        rest.len()
    } else {
        0
    };
    insert(source, at + comment, &format!("\n{lines}"))
}

/// `source` with `line` and a blank line above the first item of `file`, or at the end of a file without one.
fn insert_first(source: &str, file: &File, line: &str) -> String {
    match file.items.first() {
        Some(item) => insert(source, range(item.span()).start, &format!("{line}\n\n")),
        None => {
            let separator = if source.is_empty() || source.ends_with('\n') {
                ""
            } else {
                "\n"
            };
            insert(source, source.len(), &format!("{separator}{line}\n"))
        }
    }
}

/// Whether `source` declares `struct name`.
pub(super) fn declares_struct(source: &str, name: &str) -> bool {
    parse(source).is_some_and(|file| {
        file.items
            .iter()
            .any(|item| matches!(item, Item::Struct(item) if item.ident == name))
    })
}

/// Declares `mod module;`, or with `public`, `pub mod module;`, below the file's other declarations. One
/// under an attribute, such as `#[cfg(doctest)] mod docs;` at the end of the file, isn't among them.
pub(super) fn declare_module(source: &str, module: &str, public: bool) -> Option<String> {
    let file = parse(source)?;
    if modules(&file).any(|declared| declared.ident == module) {
        return Some(source.to_owned());
    }
    let declaration = if public {
        format!("pub mod {module};")
    } else {
        format!("mod {module};")
    };
    Some(match modules(&file).filter(is_plain).last() {
        Some(last) => insert_below(source, range(last.span()).end, &declaration),
        None => insert_first(source, &file, &declaration),
    })
}

/// Declares `mod module;` and exports `items` from it with `pub use`.
pub(super) fn add_module(source: &str, module: &str, items: &[&str]) -> Option<String> {
    let source = declare_module(source, module, false)?;
    let file = parse(&source)?;
    let exports: Vec<&ItemUse> = uses(&file)
        .filter(|item| matches!(item.vis, Visibility::Public(_)))
        .collect();
    let missing: Vec<&str> = items
        .iter()
        .copied()
        .filter(|item| !exports.iter().any(|export| reexports(&export.tree, module, item)))
        .collect();
    if missing.is_empty() {
        return Some(source);
    }
    let export = format!("pub use {};", use_path(module, missing));
    Some(match exports.last() {
        Some(last) => insert_below(&source, range(last.span()).end, &export),
        None => {
            let last = modules(&file)
                .filter(is_plain)
                .last()
                .or_else(|| modules(&file).last())?;
            insert_below(&source, range(last.span()).end, &format!("\n{export}"))
        }
    })
}

/// Imports the `items` of `module` that no `use` of the file names yet, below its last `use` of the same
/// crate, or else below its last `use` or its modules.
pub(super) fn add_uses(source: &str, module: &str, items: &[&str]) -> Option<String> {
    let file = parse(source)?;
    let missing: Vec<&str> = items
        .iter()
        .copied()
        .filter(|item| !uses(&file).any(|statement| imports(&statement.tree, item)))
        .collect();
    if missing.is_empty() {
        return Some(source.to_owned());
    }
    let statement = format!("use {};", use_path(module, missing));
    let krate = module.split("::").next().unwrap_or(module);
    let sibling = uses(&file)
        .filter(|item| matches!(&item.tree, UseTree::Path(path) if path.ident == krate))
        .last();
    Some(match (sibling, uses(&file).last()) {
        (Some(last), _) => insert_below(source, range(last.span()).end, &statement),
        (None, Some(last)) => insert_below(source, range(last.span()).end, &format!("\n{statement}")),
        (None, None) => match modules(&file).filter(is_plain).last() {
            Some(last) => insert_below(source, range(last.span()).end, &format!("\n{statement}")),
            None => insert_first(source, &file, &statement),
        },
    })
}

/// Adds `call`, such as `.resource::<resources::PostResource>()`, to the panel: after its last call of that
/// method, or else its last registration, or else its `.id::<..>()`, whose handlers the call's pages route
/// with, or its `.renderer::<..>()`, or else `Panel::new(..)`. A panel has it already when any call of the file makes it, such as one in a
/// branch or in a function that the panel goes through.
pub(super) fn add_to_panel(source: &str, call: &str) -> Option<String> {
    let file = parse(source)?;
    let (panel, calls) = panel(&file)?;
    let added = parse_call(call)?;
    let mut registrations = Registrations {
        call: &added,
        found: false,
    };
    registrations.visit_file(&file);
    if registrations.found {
        return Some(source.to_owned());
    }
    let last = |methods: &[&str]| {
        calls
            .iter()
            .find(|call| methods.iter().any(|method| call.method == *method))
    };
    let after = last(&[added.method.to_string().as_str()])
        .or_else(|| last(&REGISTRATIONS))
        .or_else(|| last(&["id", "renderer"]))
        .map_or(panel.paren_token, |call| call.paren_token);
    Some(insert_below(
        source,
        range(after.span.close()).end,
        &format!("        {call}"),
    ))
}

/// Whether the table in `source` can sort by `column` of `model`: a column of it is `sortable`, or its default
/// sort is by it. The panel ignores any other sort.
pub(super) fn sorts_by(source: &str, model: &str, column: &str) -> bool {
    let mut sorts = Sorts {
        column: [model, column],
        found: false,
    };
    if let Some(file) = parse(source) {
        sorts.visit_file(&file);
    }
    sorts.found
}

struct Sorts<'a> {
    column: [&'a str; 2],
    found: bool,
}

impl<'ast> Visit<'ast> for Sorts<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let column = match (call.method.to_string().as_str(), chain(&call.receiver).0) {
            ("default_sort", _) => call.args.first(),
            ("sortable", Expr::Call(new)) => new.args.first(),
            _ => None,
        };
        self.found |= column.is_some_and(|column| is_path(column, &self.column));
        visit::visit_expr_method_call(self, call);
    }
}

/// Finds a call of the same method with the same type as `call`.
struct Registrations<'a> {
    call: &'a ExprMethodCall,
    found: bool,
}

impl<'ast> Visit<'ast> for Registrations<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        self.found |= is_same(call, self.call);
        visit::visit_expr_method_call(self, call);
    }
}

/// The first `Panel::new(..)` of `file` and the calls on it, the last one first: those of its own chain, and
/// those of the statements after it in its block that go on from the variable that holds the panel. A call in a
/// branch, which not every panel gets, isn't among them.
pub(super) fn panel(file: &File) -> Option<(&ExprCall, Vec<&ExprMethodCall>)> {
    let mut panels = Panels(None);
    panels.visit_file(file);
    panels.0
}

struct Panels<'a>(Option<(&'a ExprCall, Vec<&'a ExprMethodCall>)>);

impl<'ast> Visit<'ast> for Panels<'ast> {
    fn visit_expr(&mut self, expr: &'ast Expr) {
        match chain(expr) {
            (Expr::Call(call), calls) if is_path(&call.func, &["Panel", "new"]) => {
                self.0.get_or_insert((call, calls));
            }
            _ => visit::visit_expr(self, expr),
        }
    }

    fn visit_block(&mut self, block: &'ast Block) {
        let mut holders: Vec<&Ident> = Vec::new();
        for statement in &block.stmts {
            if self.0.is_none() {
                self.visit_stmt(statement);
            }
            let Some((new, calls)) = &mut self.0 else {
                continue;
            };
            let (holder, value) = match statement {
                Stmt::Local(local) => match &local.init {
                    Some(init) => (variable(&local.pat), &*init.expr),
                    None => continue,
                },
                Stmt::Expr(Expr::Assign(assign), _) => (None, &*assign.right),
                Stmt::Expr(expr, _) => (None, expr),
                _ => continue,
            };
            match chain(value) {
                (Expr::Call(call), _) if std::ptr::eq(call, *new) => {}
                (Expr::Path(root), mut later) if holders.iter().any(|holder| root.path.is_ident(*holder)) => {
                    later.append(calls);
                    *calls = later;
                }
                _ => continue,
            }
            holders.extend(holder);
        }
    }
}

/// The variable that `pat` binds, as `panel` in `let panel: Panel<User> = ..`.
fn variable(pat: &Pat) -> Option<&Ident> {
    match pat {
        Pat::Ident(pat) => Some(&pat.ident),
        Pat::Type(pat) => variable(&pat.pat),
        _ => None,
    }
}

/// Puts `code`, the method `name`, in the `impl` of `resource`'s hooks: in place of the one that it has,
/// with its attributes and doc comments, or else at its end.
pub(super) fn put_method(source: &str, resource: &str, name: &str, code: &str) -> Option<String> {
    let file = parse(source)?;
    let hooks = implementation(&file, RESOURCE_HOOKS, Some(resource))?;
    if let Some(method) = method(hooks, name) {
        let Range { start, end } = range(method.span());
        return Some(format!("{}{}{}", &source[..start], code.trim(), &source[end..]));
    }
    let close = range(hooks.brace_token.span.close()).start;
    let blank = if hooks.items.is_empty() { "" } else { "\n" };
    Some(format!(
        "{}\n{blank}{code}{}",
        source[..close].trim_end(),
        &source[close..]
    ))
}

/// Adds `call`, such as `.add::<PostsOverview>()`, to the chain of calls on its argument that the method
/// `name` returns, in the `impl` of `hooks` for `ty`, or for any type.
pub(super) fn add_to_method(source: &str, hooks: &str, ty: Option<&str>, name: &str, call: &str) -> Option<String> {
    let file = parse(source)?;
    let method = method(implementation(&file, hooks, ty)?, name)?;
    let [Stmt::Expr(builder, None)] = method.block.stmts.as_slice() else {
        return None;
    };
    let (Expr::Path(_), calls) = chain(builder) else {
        return None;
    };
    let added = parse_call(call)?;
    if calls.iter().any(|call| is_same(call, &added)) {
        return Some(source.to_owned());
    }
    Some(insert_below(
        source,
        range(builder.span()).end,
        &format!("            {call}"),
    ))
}

/// Adds `admin::panel()`, the panel of the module `module`, to the application's providers: in a
/// `.with_providers(|providers| { .. })` of the builder that `fn configure` returns, or in one of its own at
/// the builder's end. It imports the module.
pub(super) fn add_provider(source: &str, module: &str) -> Option<String> {
    let file = parse(source)?;
    let configure = file.items.iter().find_map(|item| match item {
        Item::Fn(function) if function.sig.ident == "configure" => Some(function),
        _ => None,
    })?;
    let mut panels = Calls {
        path: &[module, "panel"],
        found: false,
    };
    panels.visit_block(&configure.block);
    if panels.found {
        return Some(source.to_owned());
    }
    let Some(Stmt::Expr(builder, None)) = configure.block.stmts.last() else {
        return None;
    };
    let (Expr::Call(application), calls) = chain(builder) else {
        return None;
    };
    if !is_path(&application.func, &["Application", "configure"]) {
        return None;
    }
    let edited = match calls.iter().find_map(|call| providers(call)) {
        Some((providers, body)) => insert(
            source,
            range(body.brace_token.span.close()).start,
            &format!("    {providers}.add({module}::panel());\n        "),
        ),
        None => insert_below(
            source,
            range(builder.span()).end,
            &format!(
                "        .with_providers(|providers| {{\n            providers.add({module}::panel());\n        }})"
            ),
        ),
    };
    add_uses(&edited, "crate", &[module])
}

/// The argument and the body of a `.with_providers(|providers| { .. })`, which takes another statement.
fn providers(call: &ExprMethodCall) -> Option<(&Ident, &Block)> {
    let Some(Expr::Closure(closure)) = call.args.first() else {
        return None;
    };
    let (Some(Pat::Ident(providers)), Expr::Block(body)) = (closure.inputs.first(), &*closure.body) else {
        return None;
    };
    let ends = !matches!(body.block.stmts.last(), Some(Stmt::Expr(_, None)));
    (call.method == "with_providers" && ends).then_some((&providers.ident, &body.block))
}

/// Finds a call of the function whose path ends with `path`.
struct Calls<'a> {
    path: &'a [&'a str],
    found: bool,
}

impl<'ast> Visit<'ast> for Calls<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        self.found |= is_path(&call.func, self.path);
        visit::visit_expr_call(self, call);
    }
}

/// The `impl` of the trait `name` in `file`, for `ty`, or for any type.
pub(super) fn implementation<'a>(file: &'a File, name: &str, ty: Option<&str>) -> Option<&'a ItemImpl> {
    file.items.iter().find_map(|item| match item {
        Item::Impl(item)
            if item.trait_.as_ref().is_some_and(|(path, _)| ends_with(path, &[name]))
                && ty.is_none_or(|ty| matches!(&*item.self_ty, Type::Path(path) if ends_with(&path.path, &[ty]))) =>
        {
            Some(item)
        }
        _ => None,
    })
}

pub(super) fn method<'a>(item: &'a ItemImpl, name: &str) -> Option<&'a ImplItemFn> {
    item.items.iter().find_map(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == name => Some(method),
        _ => None,
    })
}

/// What a chain of method calls starts from, and the calls, the last one first.
pub(super) fn chain(mut expr: &Expr) -> (&Expr, Vec<&ExprMethodCall>) {
    let mut calls = Vec::new();
    while let Expr::MethodCall(call) = expr {
        calls.push(call);
        expr = &call.receiver;
    }
    (expr, calls)
}

/// Whether `expr` is a path that ends with `segments`, as `halogen::Panel::new` ends with `Panel::new`.
pub(super) fn is_path(expr: &Expr, segments: &[&str]) -> bool {
    matches!(expr, Expr::Path(expr) if ends_with(&expr.path, segments))
}

fn ends_with(path: &Path, segments: &[&str]) -> bool {
    path.segments.len() >= segments.len()
        && path
            .segments
            .iter()
            .rev()
            .zip(segments.iter().rev())
            .all(|(segment, name)| segment.ident == *name)
}

/// `.method::<Type>(..)` as syn parses it.
fn parse_call(call: &str) -> Option<ExprMethodCall> {
    syn::parse_str(&format!("builder{call}")).ok()
}

/// Whether two calls are of one method with one type, which each may name by a path of its own.
fn is_same(a: &ExprMethodCall, b: &ExprMethodCall) -> bool {
    let (Some(a_type), Some(b_type)) = (type_argument(a), type_argument(b)) else {
        return false;
    };
    let mut segments = a_type.segments.iter().rev().zip(b_type.segments.iter().rev());
    a.method == b.method && segments.all(|(a, b)| a.ident == b.ident)
}

fn type_argument(call: &ExprMethodCall) -> Option<&Path> {
    match call.turbofish.as_ref()?.args.first()? {
        GenericArgument::Type(Type::Path(ty)) => Some(&ty.path),
        _ => None,
    }
}

fn modules(file: &File) -> impl Iterator<Item = &ItemMod> {
    file.items.iter().filter_map(|item| match item {
        Item::Mod(item) => Some(item),
        _ => None,
    })
}

/// Whether `item` is a `mod name;` without an attribute.
fn is_plain(item: &&ItemMod) -> bool {
    item.content.is_none() && item.attrs.is_empty()
}

fn uses(file: &File) -> impl Iterator<Item = &ItemUse> {
    file.items.iter().filter_map(|item| match item {
        Item::Use(item) => Some(item),
        _ => None,
    })
}

/// Whether `tree` brings `name` in scope.
fn imports(tree: &UseTree, name: &str) -> bool {
    match tree {
        UseTree::Path(path) => imports(&path.tree, name) || (path.ident == name && imports(&path.tree, "self")),
        UseTree::Name(item) => item.ident == name,
        UseTree::Rename(item) => item.rename == name,
        UseTree::Group(group) => group.items.iter().any(|tree| imports(tree, name)),
        UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::project::rustfmt;
    use super::*;

    /// What a generator writes of an edited file.
    fn formatted(source: Option<String>) -> String {
        rustfmt(
            &std::env::temp_dir(),
            &source.expect("the edit has a place in the file"),
        )
    }

    const RESOURCE: &str = "\
use halogen::form::Form;

use crate::models::Post;

impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    /// Exports.
    #[allow(unused)]
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.name(\"}\") // not the end }
    }
}
";

    #[test]
    fn a_method_is_added_or_replaced_in_the_impl_of_its_resource() {
        assert_eq!(
            formatted(put_method(RESOURCE, "PostResource", "table", "    fn table() {}\n")),
            RESOURCE.replace("end }\n    }\n", "end }\n    }\n\n    fn table() {}\n")
        );
        let replaced = formatted(put_method(RESOURCE, "PostResource", "export", "    fn export() {}\n"));
        assert!(
            replaced.ends_with("        form\n    }\n\n    fn export() {}\n}\n"),
            "{replaced}"
        );
        assert_eq!(
            formatted(put_method(
                "impl ResourceHooks for crate::PostResource {}\n",
                "PostResource",
                "table",
                "    fn table() {}\n"
            )),
            "impl ResourceHooks for crate::PostResource {\n    fn table() {}\n}\n"
        );
        assert_eq!(put_method(RESOURCE, "TagResource", "table", "fn table() {}"), None);
        assert_eq!(put_method("impl Broken {", "Broken", "table", "fn table() {}"), None);
    }

    #[test]
    fn a_call_is_added_to_the_builder_that_a_method_returns() {
        let source = "\
impl DashboardPage for AdminDashboard {
    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}
";
        let add = |source: &str, call: &str| add_to_method(source, "DashboardPage", None, "widgets", call);
        let one = formatted(add(source, ".add::<PostsOverview>()"));
        assert_eq!(
            one,
            source.replace("        widgets\n", "        widgets.add::<PostsOverview>()\n")
        );
        assert_eq!(add(&one, ".add::<crate::widgets::PostsOverview>()"), Some(one.clone()));
        assert!(formatted(add(&one, ".add::<PostsChart>()")).contains(".add::<PostsChart>()"));

        let computed = source.replace("        widgets\n", "        let all = widgets;\n        all\n");
        assert_eq!(add(&computed, ".add::<PostsOverview>()"), None);
        assert_eq!(add("fn widgets() {}\n", ".add::<PostsOverview>()"), None);
    }

    #[test]
    fn only_the_items_that_no_use_names_are_imported() {
        let source = formatted(add_uses(RESOURCE, "halogen::export", &["ExportAction", "ExportColumn"]));
        assert!(
            source.starts_with(
                "use halogen::export::{ExportAction, ExportColumn};\nuse halogen::form::Form;\n\nuse \
                 crate::models::Post;\n"
            ),
            "{source}"
        );
        assert_eq!(
            add_uses(&source, "halogen::export", &["ExportColumn"]),
            Some(source.clone())
        );
        assert_eq!(add_uses(&source, "crate::models", &["Post"]), Some(source.clone()));
        let source = formatted(add_uses(&source, "laravel::auth", &["Access"]));
        assert!(
            source.contains("use crate::models::Post;\n\nuse laravel::auth::Access;\n"),
            "{source}"
        );
        assert_eq!(
            formatted(add_uses("mod inspire;\n\nfn main() {}\n", "crate", &["admin"])),
            "mod inspire;\n\nuse crate::admin;\n\nfn main() {}\n"
        );
    }

    #[test]
    fn a_struct_is_found_by_its_whole_name() {
        assert!(declares_struct("pub struct TagPolicy;", "TagPolicy"));
        assert!(!declares_struct("pub struct TagPolicyExt;", "TagPolicy"));
        assert!(!declares_struct(
            "// struct TagPolicy;\nstruct MyTagPolicy;",
            "TagPolicy"
        ));
    }

    #[test]
    fn a_module_is_declared_and_exported_in_order() {
        let add = |source: &str, module: &str, item: &str| formatted(add_module(source, module, &[item]));
        let source =
            "mod categories;\nmod users;\n\npub use categories::CategoryResource;\npub use users::UserResource;\n";
        assert_eq!(
            add(source, "tags", "TagResource"),
            "mod categories;\nmod tags;\nmod users;\n\npub use categories::CategoryResource;\npub use \
             tags::TagResource;\npub use users::UserResource;\n"
        );
        assert_eq!(add_module(source, "users", &["UserResource"]), Some(source.to_owned()));
        assert_eq!(
            add("", "tags", "TagResource"),
            "mod tags;\n\npub use tags::TagResource;\n"
        );

        let grouped = "mod post;\n\npub use post::{\n    // the model\n    Post,\n    PostPolicy,\n};\n";
        let added = add(grouped, "tag", "TagPolicy");
        assert!(added.starts_with("mod post;\nmod tag;\n\npub use post::{\n"), "{added}");
        assert!(added.ends_with("};\npub use tag::TagPolicy;\n"), "{added}");
    }

    #[test]
    fn an_item_is_exported_from_a_module_that_is_declared() {
        let add = |source: &str| add_module(source, "admin", &["AdminPolicy"]);
        assert_eq!(
            formatted(add("mod admin;\nmod post;\n\npub use post::PostPolicy;\n")),
            "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n"
        );
        assert_eq!(
            formatted(add("mod admin; // the panel's\n")),
            "mod admin; // the panel's\n\npub use admin::AdminPolicy;\n"
        );
        for exported in [
            "mod admin;\n\npub use admin::{AdminPolicy, Other};\n",
            "mod admin;\n\npub use admin::{\n    Other,\n    AdminPolicy,\n};\n",
            "mod admin;\n\npub use admin::*;\n",
        ] {
            assert_eq!(add(exported).as_deref(), Some(exported));
        }
        assert_eq!(
            formatted(add("mod admin;\n\npub use admin::AdminPolicyExt;\n")),
            "mod admin;\n\npub use admin::AdminPolicy;\npub use admin::AdminPolicyExt;\n"
        );
    }

    #[test]
    fn an_attribute_stays_with_its_item() {
        let source = "\
mod category;
#[path = \"custom_post.rs\"]
mod post;

pub use category::Category;
#[cfg(feature = \"posts\")]
pub use post::Post;
";
        assert_eq!(
            formatted(add_module(source, "file", &["File"])),
            source
                .replace("mod category;\n", "mod category;\nmod file;\n")
                .replace("Category;\n#", "Category;\npub use file::File;\n#")
        );
        assert_eq!(
            formatted(declare_module(
                "pub mod models;\n\n#[cfg(doctest)]\nmod docs;\n",
                "admin",
                true
            )),
            "pub mod admin;\npub mod models;\n\n#[cfg(doctest)]\nmod docs;\n"
        );
    }

    #[test]
    fn a_module_is_declared_above_the_items_of_a_file_without_one() {
        let declare = |source: &str| declare_module(source, "resources", true);
        assert_eq!(
            formatted(declare("//! The panel.\n\n/// Builds it.\nfn panel() {}\n")),
            "//! The panel.\n\npub mod resources;\n\n/// Builds it.\nfn panel() {}\n"
        );
        assert_eq!(
            declare("//! The panel.\n").as_deref(),
            Some("//! The panel.\npub mod resources;\n")
        );
        assert_eq!(
            declare("//! The panel.").as_deref(),
            Some("//! The panel.\npub mod resources;\n")
        );
        assert_eq!(declare("").as_deref(), Some("pub mod resources;\n"));
        let declared = "pub mod resources;\n\nuse halogen::Panel;\n";
        assert_eq!(declare(declared).as_deref(), Some(declared));
        assert_eq!(declare("pub mod resources\n"), None);
    }

    #[test]
    fn a_place_is_found_after_a_byte_order_mark_and_text_of_several_bytes() {
        assert_eq!(
            declare_module("\u{feff}// Bài viết, 記事\nmod post;\nfn é() {}\n", "tag", false).as_deref(),
            Some("\u{feff}// Bài viết, 記事\nmod post;\nmod tag;\nfn é() {}\n")
        );
    }

    #[test]
    fn a_call_follows_the_panels_last_one_of_its_kind() {
        let source = "\
pub fn panel() -> Panel<User, Admin> {
    Panel::new(AdminPolicy::view_panel)
        .id::<Admin>()
        .resource::<resources::UserResource>() // staff, with a )
        .brand_name(\"The (Forge\")
}
";
        assert_eq!(
            formatted(add_to_panel(source, ".resource::<resources::TagResource>()")),
            source.replace(
                "with a )\n",
                "with a )\n        .resource::<resources::TagResource>()\n"
            )
        );
        // What the panel has, under any path of the type.
        assert_eq!(
            add_to_panel(source, ".resource::<UserResource>()").as_deref(),
            Some(source)
        );
        // A first page follows the other registrations, and any of them follows the panel's ID.
        assert_eq!(
            formatted(add_to_panel(source, ".page::<pages::Reports>()")),
            source.replace("with a )\n", "with a )\n        .page::<pages::Reports>()\n")
        );
        let empty = source.replace(
            "        .resource::<resources::UserResource>() // staff, with a )\n",
            "",
        );
        assert_eq!(
            formatted(add_to_panel(&empty, ".page::<pages::Reports>()")),
            empty.replace(
                "        .id::<Admin>()\n",
                "        .id::<Admin>()\n        .page::<pages::Reports>()\n"
            )
        );
    }

    #[test]
    fn a_call_is_added_to_a_panel_without_one() {
        let bare = "fn panel() -> Panel<User> {\n    let panel = Panel::new(AdminPolicy::view_panel);\n    panel\n}\n";
        let added = formatted(add_to_panel(bare, ".resource::<resources::TagResource>()"));
        assert!(
            added.contains("Panel::new(AdminPolicy::view_panel)")
                && added.contains(".resource::<resources::TagResource>();"),
            "{added}"
        );
        let resource = ".resource::<resources::TagResource>()";
        assert_eq!(add_to_panel("fn panel() {}\n", resource), None);
        assert_eq!(add_to_panel("// Panel::new(AdminPolicy::view_panel)\n", resource), None);
    }

    // The panel is configured over several statements, as The Forge's is.
    const SPLIT: &str = "\
pub fn panel() -> Panel<User> {
    let panel = Panel::new(AdminPolicy::view_panel).brand_name(\"The Forge\");
    let panel = match demo() {
        Some(_) => panel.custom_page::<pages::Reset>(),
        None => panel,
    };
    let panel = panel.resource::<resources::PostResource>();
    panel
        .dashboard::<AdminDashboard>()
        .resource::<resources::CommentResource>()
        .theme(\"/theme.css\")
}
";

    #[test]
    fn a_call_on_the_variable_that_holds_the_panel_is_the_panels() {
        for registered in [
            ".resource::<resources::PostResource>()",
            ".resource::<resources::CommentResource>()",
            ".dashboard::<AdminDashboard>()",
            // In a branch.
            ".custom_page::<pages::Reset>()",
        ] {
            assert_eq!(add_to_panel(SPLIT, registered).as_deref(), Some(SPLIT), "{registered}");
        }
        assert_eq!(
            formatted(add_to_panel(SPLIT, ".resource::<resources::TagResource>()")),
            SPLIT.replace(
                "CommentResource>()\n",
                "CommentResource>()\n        .resource::<resources::TagResource>()\n"
            )
        );
        // After the last registration, not the one in the branch.
        assert_eq!(
            formatted(add_to_panel(SPLIT, ".custom_page::<pages::Calendar>()")),
            SPLIT.replace(
                "CommentResource>()\n",
                "CommentResource>()\n        .custom_page::<pages::Calendar>()\n"
            )
        );
    }

    #[test]
    fn a_call_that_the_panel_gets_in_another_function_is_the_panels() {
        let source = "\
pub fn panel() -> Panel<User> {
    resources(Panel::new(AdminPolicy::view_panel))
}

fn resources(panel: Panel<User>) -> Panel<User> {
    panel.resource::<resources::PostResource>()
}
";
        assert_eq!(
            add_to_panel(source, ".resource::<resources::PostResource>()").as_deref(),
            Some(source)
        );
    }

    #[test]
    fn a_call_follows_the_panels_id_in_a_later_statement() {
        let source = "\
pub fn panel() -> Panel<User, Support> {
    let panel: Panel<User> = Panel::new(SupportPolicy::view_panel);
    let mut panel = panel.id::<Support>();
    panel = panel.brand_name(\"Support\");
    panel
}
";
        let added = add_to_panel(source, ".page::<pages::Reports>()").expect("the panel takes the page");
        assert!(
            added.contains("panel.id::<Support>()\n        .page::<pages::Reports>();\n"),
            "{added}"
        );
    }

    const APP: &str = "\
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_middleware(|middleware, _| {
            middleware.web(|web| web);
        })
}

pub fn create() -> Application {
    configure().create()
}
";

    #[test]
    fn a_provider_is_added_to_the_application_or_to_the_providers_it_has() {
        let providers = concat!(
            "        .with_providers(|providers| {\n",
            "            providers.add(admin::panel());\n",
            "        })\n",
        );
        let installed = formatted(add_provider(APP, "admin"));
        assert!(
            installed.starts_with(
                "use laravel::Application;\nuse laravel::foundation::ApplicationBuilder;\n\nuse crate::admin;\n"
            ),
            "{installed}"
        );
        assert!(
            installed.contains(&format!("        }})\n{providers}}}\n")),
            "{installed}"
        );
        assert_eq!(add_provider(&installed, "admin"), Some(installed.clone()));

        let two = formatted(add_provider(&installed, "support"));
        assert!(
            two.contains("            providers.add(admin::panel());\n            providers.add(support::panel());\n"),
            "{two}"
        );
        assert!(two.contains("use crate::admin;\nuse crate::support;\n"), "{two}");
    }

    #[test]
    fn a_provider_is_left_to_an_application_of_another_shape() {
        for source in [
            "pub fn create() -> Application {\n    build()\n}\n",
            "pub fn configure() -> ApplicationBuilder {\n    build()\n}\n",
            "pub fn configure() -> ApplicationBuilder {\n    Application::configure();\n}\n",
        ] {
            assert_eq!(add_provider(source, "admin"), None, "{source}");
        }
    }
}
