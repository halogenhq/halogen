//! Reads the host's models from their source, so that a generator knows each column's exact Rust
//! type without compiling the host. The models are the `#[model]` structs of the crate's module tree,
//! from `src/lib.rs` down through its `mod` declarations, which also leads to its resources and
//! pages. The generators also read each model's table from its database, for what the Rust type
//! doesn't say: a column's length, its unique index and whether it holds long text.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use laravel::str::Str;
use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Fields, GenericArgument, Item, Meta, MetaNameValue, PathArguments, Token, Type};

/// A `#[model]` struct as its source file declares it.
#[derive(Debug)]
pub(super) struct Model {
    pub name: String,
    pub fields: Vec<Field>,
    /// The model's table: its `#[model(table = "..")]`, or else the one `#[model]` names after it.
    pub table: String,
    /// The database connection of its `#[model(connection = "..")]`, or else the default one.
    pub connection: Option<String>,
}

#[derive(Debug)]
pub(super) struct Field {
    pub name: String,
    pub kind: Kind,
    /// An `Option<_>` column, which takes null.
    pub nullable: bool,
    /// A `#[default]` column, which a create may leave out.
    pub has_default: bool,
    /// A secret, or a field kept out of the model's JSON: never shown in the panel.
    pub hidden: bool,
    /// A relationship, such as `#[belongs_to] user: BelongsTo<User>`, rather than a column.
    pub relation: Option<Relation>,
    /// The last segment of the column's type without its `Option`, such as `Stage` for
    /// `Option<Stage>`, or of a list's item type, such as `Audience` for `Json<Vec<Audience>>`.
    pub type_name: String,
    /// The crate's enum that the column's type, or its list's item type, names, which [`find`] reads
    /// from the crate.
    pub enumeration: Option<Enum>,
}

/// A relationship field: its attribute, such as `has_many`, the related model, such as `Post` in
/// `HasMany<Post>`, and the related model's column that holds its key, when the attribute names one.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Relation {
    pub kind: String,
    pub related: Option<String>,
    pub foreign_key: Option<String>,
    /// The related model's `#[morph_to]` relation that a `#[morph_many]` or `#[morph_one]` names, such
    /// as `commentable` in `#[morph_many(Comment::commentable)]`.
    pub morph_to: Option<String>,
}

/// What a column holds, as far as a generated field or column cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Text,
    Boolean,
    Timestamp,
    /// A `civil::Date`: a calendar date without a time.
    Date,
    /// A `civil::Time`: a time of day without a date.
    Time,
    /// An `i16`, `i32` or `i64`, the integers that a number input writes.
    Integer,
    /// An `f32`, an `f64` or a `Decimal`.
    Float,
    /// A list of text, as `Json<Vec<String>>`, which a tags input writes.
    List,
    /// A list of another type, as `Json<Vec<Audience>>`, whose item type the field's `type_name`
    /// names, which checkboxes or a multiple select write when it is an enum with options.
    OtherList,
    /// Text by key, as `Json<BTreeMap<String, String>>` or `Json<Vec<(String, String)>>`, which a key-value
    /// field writes.
    TextMap,
    /// A JSON `Value`, which a rich editor writes when the column holds prose, such as `description`.
    Document,
    /// A `PasswordHash`, which a form writes as a password and never shows.
    PasswordHash,
    Other,
}

/// The names of the JSON columns that hold a rich editor's document, rather than other JSON, such as
/// a map's location.
pub(super) const PROSE: [&str; 6] = ["body", "content", "description", "intro", "summary", "bio"];

/// What the database says of a model's table, which the generators read for what the model's Rust
/// types don't say.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Table {
    /// Each column's type as the database names it, such as `character varying(255)` on PostgreSQL
    /// and `varchar(255)` on MySQL, by column.
    pub types: BTreeMap<String, String>,
    /// The columns whose default is true.
    pub checked: BTreeSet<String>,
    /// The columns that a unique index other than the primary key holds alone.
    pub unique: BTreeSet<String>,
}

impl Table {
    /// Reads `model`'s table through its connection with laravel-rust's schema inspection. `None`
    /// when the table doesn't exist.
    pub(super) async fn read(model: &Model) -> laravel::Result<Option<Self>> {
        let connection = match &model.connection {
            Some(name) => laravel::db::connection(name)?,
            None => laravel::db::default_connection()?,
        };
        let columns = connection.schema().columns(model.table.as_str()).await?;
        if columns.is_empty() {
            return Ok(None);
        }
        let indexes = connection.schema().indexes(model.table.as_str()).await?;
        Ok(Some(Self {
            checked: columns
                .iter()
                .filter(|column| column.default.as_deref().is_some_and(is_true))
                .map(|column| column.name.clone())
                .collect(),
            types: columns
                .into_iter()
                .map(|column| (column.name, column.type_name))
                .collect(),
            unique: indexes
                .into_iter()
                .filter(|index| index.unique && !index.primary)
                .filter_map(|index| match index.columns.as_slice() {
                    [column] => Some(column.clone()),
                    _ => None,
                })
                .collect(),
        }))
    }

    /// The length of a `varchar(n)` or `char(n)` column, as each engine names it: PostgreSQL's
    /// `character varying(n)` and `character(n)`, MySQL's and MariaDB's `varchar(n)` and `char(n)`.
    /// SQLite's `varchar` has none.
    pub(super) fn max_length(&self, column: &str) -> Option<usize> {
        let type_name = self.types.get(column)?.to_ascii_lowercase();
        let (base, length) = type_name.split_once('(')?;
        if !matches!(base.trim(), "varchar" | "character varying" | "char" | "character") {
            return None;
        }
        length.strip_suffix(')')?.trim().parse().ok()
    }

    /// Whether the column holds long text: `text` on every engine, and MySQL's and MariaDB's
    /// `mediumtext` and `longtext`.
    pub(super) fn is_long_text(&self, column: &str) -> bool {
        self.types.get(column).is_some_and(|type_name| {
            matches!(
                type_name.to_ascii_lowercase().as_str(),
                "text" | "mediumtext" | "longtext"
            )
        })
    }

    /// Whether the column's default is true.
    pub(super) fn is_checked(&self, column: &str) -> bool {
        self.checked.contains(column)
    }

    /// Whether a unique index holds the column alone.
    pub(super) fn is_unique(&self, column: &str) -> bool {
        self.unique.contains(column)
    }
}

impl Model {
    /// Parses the struct named `name` out of a model file.
    pub(super) fn parse(source: &str, name: &str) -> Result<Self, String> {
        let file = syn::parse_file(source).map_err(|error| format!("can't parse the model file: {error}"))?;
        let mut parsed = None;
        for item in &file.items {
            if let Item::Struct(item) = item
                && item.ident == name
            {
                let Fields::Named(named) = &item.fields else {
                    return Err(format!("`{name}` has no named fields"));
                };
                let fields = named.named.iter().filter_map(Field::parse).collect();
                parsed = Some((fields, model_options(&item.attrs)));
            }
        }
        let (fields, mut options) = parsed.ok_or_else(|| format!("the model file has no `struct {name}`"))?;
        Ok(Self {
            name: name.to_owned(),
            fields,
            table: options.remove("table").unwrap_or_else(|| default_table(name)),
            connection: options.remove("connection"),
        })
    }

    /// The text column that names a record, such as `name` or `title`.
    pub(super) fn title_column(&self) -> Option<&str> {
        let text = || self.fields.iter().filter(|f| f.kind == Kind::Text && !f.hidden);
        ["name", "title", "label", "email", "slug"]
            .into_iter()
            .find_map(|name| text().find(|f| f.name == name))
            .or_else(|| text().next())
            .map(|f| f.name.as_str())
    }
}

impl Field {
    fn parse(field: &syn::Field) -> Option<Self> {
        let name = field.ident.as_ref()?.to_string();
        let (ty, nullable) = match option_inner(&field.ty) {
            Some(inner) => (inner, true),
            None => (&field.ty, false),
        };
        let ident = last_ident(ty).unwrap_or_default();
        let item = list_item(ty).and_then(last_ident);
        let kind = match ident.as_str() {
            "String" => Kind::Text,
            "bool" => Kind::Boolean,
            "Timestamp" => Kind::Timestamp,
            "Date" => Kind::Date,
            "Time" => Kind::Time,
            "i16" | "i32" | "i64" => Kind::Integer,
            "f32" | "f64" | "Decimal" => Kind::Float,
            "Vec" | "Json" if item.as_deref() == Some("String") => Kind::List,
            "Vec" | "Json" if item.is_some() => Kind::OtherList,
            "Json" if is_text_map(ty) => Kind::TextMap,
            "Value" => Kind::Document,
            "PasswordHash" => Kind::PasswordHash,
            _ => Kind::Other,
        };
        let is_token = name == "token" || name.ends_with("_token") || ident.ends_with("Token");
        let type_name = match kind {
            Kind::OtherList => item.unwrap_or_default(),
            _ => ident.clone(),
        };
        Some(Self {
            kind,
            nullable,
            has_default: field.attrs.iter().any(|attr| attr.path().is_ident("default")),
            hidden: is_token || ident == "PasswordHash" || field.attrs.iter().any(is_serde_skip),
            relation: field.attrs.iter().find_map(|attr| relation(attr, ty)),
            name,
            type_name,
            enumeration: None,
        })
    }
}

/// A struct of the crate, or a resource or page that its attribute declares: the file that declares
/// it, relative to the project, and the module that imports it, such as `crate::models` for a model
/// that `src/models/mod.rs` re-exports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Declared {
    pub file: String,
    pub module: String,
    /// Whether the struct is a `#[model]`.
    pub is_model: bool,
    /// The paths that the `#[halogen::resource(..)]` or `#[halogen::page(..)]` of a resource or a page
    /// names, by argument, such as `model` → `Post` and `policy` → `AdminPolicy::view_panel`, and for
    /// a custom page, `impl` → `CustomPage` and `user` → the `type User` of its `impl PanelPage`. A page's
    /// `slug` is the text of its `const SLUG`.
    pub arguments: BTreeMap<String, String>,
}

impl Declared {
    /// The last segment of the path that the argument `name` names, such as `Post` for
    /// `model = crate::models::Post`.
    pub(super) fn argument(&self, name: &str) -> Option<&str> {
        let path = self.arguments.get(name)?;
        Some(path.rsplit("::").next().unwrap_or(path))
    }
}

/// An enum of the crate whose variants hold nothing, which a column of its type takes one of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Enum {
    pub name: String,
    /// The module that imports it, such as `crate::models`.
    pub module: String,
    pub variants: Vec<String>,
    /// Whether it derives `HasOptions`, whose `options()` lists the variants with their labels.
    pub has_options: bool,
}

/// The structs, enums, resources and pages of the crate under `base`, by name, found through its
/// module tree.
#[derive(Debug, Default)]
pub(super) struct Crate {
    structs: BTreeMap<String, Declared>,
    enums: BTreeMap<String, Enum>,
}

impl Crate {
    /// Walks the module tree from `src/lib.rs`, or `src/main.rs`, through each `mod` declaration.
    pub(super) fn read(base: &Path) -> Self {
        let mut modules = Vec::new();
        let root = ["src/lib.rs", "src/main.rs"]
            .into_iter()
            .find(|root| base.join(root).exists());
        if let Some(root) = root {
            walk(base, Path::new(root), "crate", &mut modules);
        }
        let mut structs = BTreeMap::new();
        let mut enums = BTreeMap::new();
        for module in &modules {
            for (name, is_model, arguments) in &module.structs {
                let path = exported_from(&modules, &module.path, name);
                let declared = structs.entry(name.clone()).or_insert_with(|| Declared {
                    file: module.file.clone(),
                    module: path,
                    is_model: *is_model,
                    arguments: BTreeMap::new(),
                });
                for (argument, value) in arguments {
                    declared
                        .arguments
                        .entry(argument.clone())
                        .or_insert_with(|| value.clone());
                }
            }
            for declared in &module.enums {
                enums.entry(declared.name.clone()).or_insert_with(|| Enum {
                    module: exported_from(&modules, &module.path, &declared.name),
                    ..declared.clone()
                });
            }
        }
        Self { structs, enums }
    }

    /// Where the crate declares `struct name`, or the resource or page `name`.
    pub(super) fn find(&self, name: &str) -> Option<&Declared> {
        self.structs.get(name)
    }

    /// The resource `name` of a model.
    pub(super) fn resource(&self, name: &str) -> Option<(&str, &Declared)> {
        self.structs
            .get_key_value(name)
            .filter(|(_, declared)| declared.argument("model").is_some())
            .map(|(name, declared)| (name.as_str(), declared))
    }

    /// The module that exports the crate's `User`.
    pub(super) fn user_module(&self) -> &str {
        self.find("User").map_or("crate::models", |user| user.module.as_str())
    }

    /// The names of the crate's models.
    pub(super) fn models(&self) -> Vec<String> {
        self.structs
            .iter()
            .filter(|(_, declared)| declared.is_model)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The crate's models whose resources a file under `directory` declares, such as `src/admin/`, in the
    /// order of the resources' names.
    pub(super) fn resource_models(&self, directory: &str) -> Vec<&str> {
        let mut models = Vec::new();
        for resource in self
            .structs
            .values()
            .filter(|declared| declared.file.starts_with(directory))
        {
            if let Some(model) = resource.argument("model")
                && self.find(model).is_some_and(|declared| declared.is_model)
                && !models.contains(&model)
            {
                models.push(model);
            }
        }
        models
    }

    /// The page of a file under `directory` that is its panel's home, whose slug is empty.
    pub(super) fn home(&self, directory: &str) -> Option<(&str, &Declared)> {
        self.structs
            .iter()
            .find(|(_, declared)| {
                declared.file.starts_with(directory) && declared.arguments.get("slug").is_some_and(String::is_empty)
            })
            .map(|(name, declared)| (name.as_str(), declared))
    }

    /// The enum `name` of the crate, whose variants hold nothing.
    pub(super) fn find_enum(&self, name: &str) -> Option<&Enum> {
        self.enums.get(name)
    }

    /// The resource of the model `name`, whose `#[halogen::resource(model = ..)]` names it.
    pub(super) fn resource_of(&self, model: &str) -> Option<&Declared> {
        self.resource_under("", model).map(|(_, declared)| declared)
    }

    /// The resource of `model` that a file under `directory` declares, with its name.
    pub(super) fn resource_under(&self, directory: &str, model: &str) -> Option<(&str, &Declared)> {
        self.resources_under(directory, model).next()
    }

    /// The resources of `model` in `directory`.
    pub(super) fn resources_under(&self, directory: &str, model: &str) -> impl Iterator<Item = (&str, &Declared)> {
        self.structs
            .iter()
            .filter(move |(_, declared)| {
                declared.file.starts_with(directory) && declared.argument("model") == Some(model)
            })
            .map(|(name, declared)| (name.as_str(), declared))
    }
}

/// A model, read from its file: found through the crate's module tree, or, with `path`, from that
/// file, which the generated code imports from its parent module.
#[derive(Debug)]
pub(super) struct Found {
    pub model: Model,
    pub module: String,
}

/// Finds and parses the model `name` of the project at `base`, in `path` when it is given.
pub(super) fn find(base: &Path, krate: &Crate, name: &str, path: Option<&Path>) -> Result<Found, String> {
    let (file, module) = match path {
        Some(path) => {
            let file = path.to_string_lossy().into_owned();
            let module = krate
                .find(name)
                .filter(|declared| Path::new(&declared.file) == path)
                .map_or_else(|| module_of_file(path), |declared| declared.module.clone());
            (file, module)
        }
        None => {
            let declared = krate.find(name).filter(|declared| declared.is_model).ok_or_else(|| {
                format!("There's no `#[model] struct {name}` in the modules of src/lib.rs. Pass its file with --path.")
            })?;
            (declared.file.clone(), declared.module.clone())
        }
    };
    let source = fs::read_to_string(base.join(&file)).map_err(|error| format!("Can't read {file}: {error}"))?;
    let mut model = Model::parse(&source, name).map_err(|error| format!("{file}: {error}"))?;
    for field in model
        .fields
        .iter_mut()
        .filter(|field| matches!(field.kind, Kind::Other | Kind::OtherList))
    {
        field.enumeration = krate.find_enum(&field.type_name).cloned();
    }
    Ok(Found { model, module })
}

/// A module of the crate: its path, such as `crate::models`, the file that holds it, its structs,
/// with whether each is a `#[model]`, its resources and pages, with their attribute's paths, its
/// enums, and what it re-exports.
struct Module {
    path: String,
    file: String,
    structs: Vec<(String, bool, BTreeMap<String, String>)>,
    enums: Vec<Enum>,
    exports: Vec<syn::UseTree>,
}

/// Reads the module in `file`, at `path`, and the modules it declares, into `modules`.
fn walk(base: &Path, file: &Path, path: &str, modules: &mut Vec<Module>) {
    let Ok(source) = fs::read_to_string(base.join(file)) else {
        return;
    };
    let Ok(parsed) = syn::parse_file(&source) else {
        return;
    };
    // A `mod.rs`, `lib.rs` or `main.rs` holds its children beside it; another file, in a directory
    // of its own name.
    let stem = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = file.parent().unwrap_or(Path::new(""));
    let children = match stem.as_str() {
        "mod" | "lib" | "main" => parent.to_path_buf(),
        _ => parent.join(&stem),
    };
    module_items(base, file, &children, path, &parsed.items, modules);
}

fn module_items(base: &Path, file: &Path, children: &Path, path: &str, items: &[Item], modules: &mut Vec<Module>) {
    let mut module = Module {
        path: path.to_owned(),
        file: file.to_string_lossy().into_owned(),
        structs: Vec::new(),
        enums: Vec::new(),
        exports: Vec::new(),
    };
    for item in items {
        match item {
            Item::Enum(item) => module.enums.extend(unit_enum(item, path)),
            Item::Struct(item) => {
                module
                    .structs
                    .push((item.ident.to_string(), is_model(&item.attrs), BTreeMap::new()));
            }
            Item::Impl(item) => {
                if let Some(declared) = declared_by_attribute(item).or_else(|| page_impl(item)) {
                    module.structs.push(declared);
                }
            }
            Item::Use(item) if matches!(item.vis, syn::Visibility::Public(_)) => module.exports.push(item.tree.clone()),
            Item::Mod(item) => {
                let child = format!("{path}::{}", item.ident);
                match &item.content {
                    Some((_, inline)) => {
                        module_items(
                            base,
                            file,
                            &children.join(item.ident.to_string()),
                            &child,
                            inline,
                            modules,
                        );
                    }
                    None => {
                        let at = path_attribute(&item.attrs)
                            .map(|relative| file.parent().unwrap_or(Path::new("")).join(relative))
                            .or_else(|| {
                                let name = item.ident.to_string();
                                [children.join(format!("{name}.rs")), children.join(&name).join("mod.rs")]
                                    .into_iter()
                                    .find(|candidate| base.join(candidate).exists())
                            });
                        if let Some(at) = at {
                            walk(base, &at, &child, modules);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    modules.push(module);
}

/// The module that imports `name`, declared in the module at `path`: the furthest ancestor that
/// re-exports it, as `crate::models` re-exports `crate::models::user::User` with `pub use user::User`.
fn exported_from(modules: &[Module], path: &str, name: &str) -> String {
    let mut at = path.to_owned();
    while let Some((parent, child)) = at.rsplit_once("::") {
        let reexports = modules
            .iter()
            .find(|module| module.path == parent)
            .is_some_and(|module| module.exports.iter().any(|tree| reexports(tree, child, name)));
        if !reexports {
            break;
        }
        at = parent.to_owned();
    }
    at
}

/// Whether `tree`, a `pub use` of the parent module, exports `name` from its child module `child`.
pub(super) fn reexports(tree: &syn::UseTree, child: &str, name: &str) -> bool {
    let syn::UseTree::Path(path) = tree else {
        return false;
    };
    if path.ident != child && path.ident != "self" {
        return false;
    }
    if path.ident == "self" {
        return reexports(&path.tree, child, name);
    }
    names(&path.tree, name)
}

fn names(tree: &syn::UseTree, name: &str) -> bool {
    match tree {
        syn::UseTree::Name(item) => item.ident == name,
        syn::UseTree::Glob(_) => true,
        syn::UseTree::Group(group) => group.items.iter().any(|item| names(item, name)),
        syn::UseTree::Rename(_) | syn::UseTree::Path(_) => false,
    }
}

/// `crate::models` for `src/models/user.rs` or `src/models.rs`: the parent module of a file that the
/// module tree doesn't reach, which is where a model's module usually re-exports it.
fn module_of_file(path: &Path) -> String {
    let relative = path.strip_prefix("src").unwrap_or(path);
    let segments: Vec<String> = relative
        .parent()
        .into_iter()
        .flat_map(|parent| parent.components())
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    std::iter::once("crate".to_owned())
        .chain(segments)
        .collect::<Vec<_>>()
        .join("::")
}

/// `#[path = ".."]` on a `mod` declaration.
fn path_attribute(attrs: &[Attribute]) -> Option<PathBuf> {
    attrs.iter().find_map(|attr| match &attr.meta {
        syn::Meta::NameValue(pair) if pair.path.is_ident("path") => match &pair.value {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(path),
                ..
            }) => Some(PathBuf::from(path.value())),
            _ => None,
        },
        _ => None,
    })
}

/// `#[model]` or `#[laravel::model::model(..)]`.
fn is_model(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "model")
    })
}

/// The resource or page that `#[halogen::resource(..)]` or `#[halogen::page(..)]` declares on `item`,
/// with the paths its arguments name.
fn declared_by_attribute(item: &syn::ItemImpl) -> Option<(String, bool, BTreeMap<String, String>)> {
    let attr = item.attrs.iter().find(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "resource" || segment.ident == "page")
    })?;
    let Type::Path(ty) = &*item.self_ty else {
        return None;
    };
    let name = ty.path.get_ident()?.to_string();
    let arguments = attr
        .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|meta| match meta {
            Meta::NameValue(MetaNameValue {
                path,
                value: Expr::Path(value),
                ..
            }) => {
                let segments: Vec<String> = value.path.segments.iter().map(|s| s.ident.to_string()).collect();
                Some((path.get_ident()?.to_string(), segments.join("::")))
            }
            _ => None,
        })
        .collect();
    Some((name, false, arguments))
}

/// What a page's trait `impl` declares of it: `impl CustomPage for ReportsPage` makes it a custom
/// page, and `impl PanelPage for ReportsPage` gives its `type User` and its `const SLUG`, which the
/// crate's reading joins by the page's name.
fn page_impl(item: &syn::ItemImpl) -> Option<(String, bool, BTreeMap<String, String>)> {
    let (implemented, _) = item.trait_.as_ref()?;
    let Type::Path(ty) = &*item.self_ty else {
        return None;
    };
    let name = ty.path.get_ident()?.to_string();
    let mut arguments = BTreeMap::new();
    match implemented.segments.last()?.ident.to_string().as_str() {
        "CustomPage" => {
            arguments.insert("impl".to_owned(), "CustomPage".to_owned());
        }
        "PanelPage" => {
            for inner in &item.items {
                if let syn::ImplItem::Const(constant) = inner
                    && constant.ident == "SLUG"
                    && let Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(slug),
                        ..
                    }) = &constant.expr
                {
                    arguments.insert("slug".to_owned(), slug.value());
                }
                if let syn::ImplItem::Type(assigned) = inner
                    && assigned.ident == "User"
                    && let Type::Path(user) = &assigned.ty
                {
                    let segments: Vec<String> = user.path.segments.iter().map(|s| s.ident.to_string()).collect();
                    arguments.insert("user".to_owned(), segments.join("::"));
                }
            }
        }
        _ => return None,
    }
    Some((name, false, arguments))
}

/// The enum `item`, declared in the module at `path`, when none of its variants holds a value.
fn unit_enum(item: &syn::ItemEnum, path: &str) -> Option<Enum> {
    if item.variants.is_empty()
        || item
            .variants
            .iter()
            .any(|variant| !matches!(variant.fields, Fields::Unit))
    {
        return None;
    }
    let has_options = item.attrs.iter().any(|attr| {
        attr.path().is_ident("derive")
            && attr
                .parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
                .is_ok_and(|derives| {
                    derives.iter().any(|derive| {
                        derive
                            .segments
                            .last()
                            .is_some_and(|segment| segment.ident == "HasOptions")
                    })
                })
    });
    Some(Enum {
        name: item.ident.to_string(),
        module: path.to_owned(),
        variants: item.variants.iter().map(|variant| variant.ident.to_string()).collect(),
        has_options,
    })
}

/// `T` in `Option<T>`.
fn option_inner(ty: &Type) -> Option<&Type> {
    generic_of(ty, "Option")
}

/// `T` in `Vec<T>` or `Json<Vec<T>>`.
fn list_item(ty: &Type) -> Option<&Type> {
    generic_of(generic_of(ty, "Json").unwrap_or(ty), "Vec")
}

/// `Json<BTreeMap<String, String>>`.
// A `Json<BTreeMap<String, String>>`, or a `Json<Vec<(String, String)>>` that keeps the pairs' order.
fn is_text_map(ty: &Type) -> bool {
    let is_text = |ty: &Type| last_ident(ty).as_deref() == Some("String");
    let Some(inner) = generic_of(ty, "Json") else {
        return false;
    };
    if let Some(Type::Tuple(pair)) = generic_of(inner, "Vec") {
        return pair.elems.len() == 2 && pair.elems.iter().all(is_text);
    }
    let Type::Path(map) = inner else { return false };
    let Some(segment) = map.path.segments.last().filter(|segment| segment.ident == "BTreeMap") else {
        return false;
    };
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return false;
    };
    args.args.len() == 2
        && args.args.iter().all(|arg| match arg {
            GenericArgument::Type(ty) => is_text(ty),
            _ => false,
        })
}

/// The table that `#[model]` gives the struct `name`: an underscore before each capital but the
/// first, as the macro writes it rather than as `Str::snake` groups an acronym, and the last word in
/// the plural.
/// Whether `default`, as the database reports it, is true: `true` on PostgreSQL, `1` on MySQL and `'1'` on MariaDB
/// or SQLite.
fn is_true(default: &str) -> bool {
    let value = default.trim_start_matches('\'');
    let word = value
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();
    ["1", "t", "true"].iter().any(|truth| word.eq_ignore_ascii_case(truth))
}

fn default_table(name: &str) -> String {
    let mut snake = String::with_capacity(name.len() + 4);
    for (index, character) in name.chars().enumerate() {
        if character.is_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.extend(character.to_lowercase());
    }
    snake.plural()
}

/// The `table` and `connection` that `#[model(..)]` names.
fn model_options(attrs: &[Attribute]) -> BTreeMap<String, String> {
    let mut options = BTreeMap::new();
    for attr in attrs.iter().filter(|attr| is_model(std::slice::from_ref(attr))) {
        if !matches!(attr.meta, Meta::List(_)) {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            let key = meta.path.get_ident().map(ToString::to_string).unwrap_or_default();
            if matches!(key.as_str(), "table" | "connection") {
                options.insert(key, meta.value()?.parse::<syn::LitStr>()?.value());
            } else if meta.input.peek(Token![=]) {
                meta.value()?.parse::<Expr>()?;
            }
            Ok(())
        });
    }
    options
}

/// The type argument of `ty` when its last segment is `name`, as `T` in `Vec<T>`.
fn generic_of<'a>(ty: &'a Type, name: &str) -> Option<&'a Type> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != name {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

fn last_ident(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn is_serde_skip(attr: &Attribute) -> bool {
    let syn::Meta::List(list) = &attr.meta else {
        return false;
    };
    list.path.is_ident("serde")
        && list
            .tokens
            .clone()
            .into_iter()
            .any(|token| matches!(token.to_string().as_str(), "skip" | "skip_serializing"))
}

/// The relationship that `attr` declares on a field of type `ty`, such as `#[has_many(foreign_key =
/// "reviewer_id")]` on `HasMany<Post>`.
fn relation(attr: &Attribute, ty: &Type) -> Option<Relation> {
    let kind = attr.path().get_ident()?.to_string();
    if !(kind.starts_with("belongs_to") || kind.starts_with("has_") || kind.starts_with("morph")) {
        return None;
    }
    let mut foreign_key = None;
    let mut morph_to = None;
    if let syn::Meta::List(_) = &attr.meta {
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("foreign_key") {
                foreign_key = Some(meta.value()?.parse::<syn::LitStr>()?.value());
            } else if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<syn::Expr>()?;
            } else if matches!(kind.as_str(), "morph_many" | "morph_one") && meta.path.segments.len() == 2 {
                morph_to = meta.path.segments.last().map(|segment| segment.ident.to_string());
            }
            Ok(())
        });
    }
    // `User` in `BelongsTo<User>` and in `BelongsTo<Option<User>>`.
    let related = match ty {
        Type::Path(path) => path.path.segments.last().and_then(|segment| match &segment.arguments {
            PathArguments::AngleBracketed(args) => args.args.iter().find_map(|arg| match arg {
                GenericArgument::Type(related) => last_ident(option_inner(related).unwrap_or(related)),
                _ => None,
            }),
            _ => None,
        }),
        _ => None,
    };
    Some(Relation {
        kind,
        related,
        foreign_key,
        morph_to,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    const USER: &str = r#"
        use laravel::model::model;

        #[model]
        #[derive(Authenticatable)]
        pub struct User {
            pub id: i64,
            pub name: String,
            pub email: String,
            pub email_verified_at: Option<Timestamp>,
            #[serde(skip)]
            pub password: PasswordHash,
            #[serde(skip)]
            pub remember_token: Option<RememberToken>,
            #[default]
            pub active: bool,
            pub tags: Json<Vec<String>>,
            pub settings: Json<Settings>,
            pub score: f64,
            pub rate: Option<Decimal>,
            pub opens_at: Option<Time>,
            pub rank: u8,
            #[belongs_to]
            pub team: BelongsTo<Team>,
            #[belongs_to(foreign_key = "mentor_id")]
            pub mentor: BelongsTo<Option<User>>,
        }
    "#;

    fn field<'a>(model: &'a Model, name: &str) -> &'a Field {
        model.fields.iter().find(|f| f.name == name).unwrap()
    }

    #[test]
    fn fields_keep_their_rust_types() {
        let user = Model::parse(USER, "User").unwrap();
        assert_eq!(field(&user, "id").kind, Kind::Integer);
        assert_eq!(field(&user, "name").kind, Kind::Text);
        let verified = field(&user, "email_verified_at");
        assert_eq!((verified.kind, verified.nullable), (Kind::Timestamp, true));
        let active = field(&user, "active");
        assert_eq!((active.kind, active.has_default), (Kind::Boolean, true));
        assert_eq!(field(&user, "tags").kind, Kind::List);
        assert_eq!(field(&user, "settings").kind, Kind::Other);
        assert_eq!(field(&user, "score").kind, Kind::Float);
        assert_eq!(field(&user, "rate").kind, Kind::Float);
        assert_eq!(field(&user, "opens_at").kind, Kind::Time);
        // A number input writes no `u8`.
        assert_eq!(field(&user, "rank").kind, Kind::Other);
        assert_eq!(
            field(&user, "team").relation,
            Some(Relation {
                kind: "belongs_to".into(),
                related: Some("Team".into()),
                foreign_key: None,
                morph_to: None,
            })
        );
        assert_eq!(
            field(&user, "mentor").relation,
            Some(Relation {
                kind: "belongs_to".into(),
                related: Some("User".into()),
                foreign_key: Some("mentor_id".into()),
                morph_to: None,
            })
        );
    }

    #[test]
    fn a_relation_keeps_its_kind_its_related_model_and_a_morph_manys_morph_to() {
        let source = "struct Post { #[morph_many(Issue::lead)] issues: MorphMany<Issue>, \
                      #[has_many_through(Post::threads, Thread::comments)] comments: HasManyThrough<Comment>, \
                      #[morph_to_many(Tagging::taggable)] tags: MorphToMany<Tag, Tagging> }";
        let post = Model::parse(source, "Post").unwrap();
        let relation = |name| field(&post, name).relation.as_ref().unwrap();
        assert_eq!(
            relation("issues"),
            &Relation {
                kind: "morph_many".into(),
                related: Some("Issue".into()),
                foreign_key: None,
                morph_to: Some("lead".into()),
            }
        );
        let comments = relation("comments");
        assert_eq!(
            (
                comments.kind.as_str(),
                comments.related.as_deref(),
                comments.morph_to.as_deref()
            ),
            ("has_many_through", Some("Comment"), None)
        );
        let tags = relation("tags");
        assert_eq!(
            (tags.kind.as_str(), tags.related.as_deref(), tags.morph_to.as_deref()),
            ("morph_to_many", Some("Tag"), None)
        );
    }

    #[test]
    fn lists_maps_and_json_documents_have_kinds_of_their_own() {
        let source = "struct Venue { amenities: Json<Vec<Amenity>>, details: Json<BTreeMap<String, String>>, \
                      notes: Option<Json<BTreeMap<String, String>>>, description: Option<Value>, counts: \
                      Json<BTreeMap<String, i32>>, speakers: Json<Vec<Speaker>>, links: \
                      Json<Vec<(String, String)>>, scores: Json<Vec<(String, i32)>> }";
        let venue = Model::parse(source, "Venue").unwrap();
        let amenities = field(&venue, "amenities");
        assert_eq!(
            (amenities.kind, amenities.type_name.as_str()),
            (Kind::OtherList, "Amenity")
        );
        assert_eq!(field(&venue, "details").kind, Kind::TextMap);
        assert_eq!(field(&venue, "notes").kind, Kind::TextMap);
        assert_eq!(field(&venue, "description").kind, Kind::Document);
        assert_eq!(field(&venue, "counts").kind, Kind::Other);
        assert_eq!(field(&venue, "speakers").type_name, "Speaker");
        assert_eq!(field(&venue, "links").kind, Kind::TextMap);
        assert_eq!(field(&venue, "scores").kind, Kind::Other);
    }

    #[test]
    fn the_table_is_the_models_own_or_its_plural_name() {
        let post = Model::parse("#[model]\nstruct BlogPost { id: i64 }", "BlogPost").unwrap();
        assert_eq!((post.table.as_str(), post.connection), ("blog_posts", None));
        let person = Model::parse("#[model(hooks)]\nstruct Person { id: i64 }", "Person").unwrap();
        assert_eq!(person.table, "people");
        let log = Model::parse("#[model]\nstruct HTTPLog { id: i64 }", "HTTPLog").unwrap();
        assert_eq!(log.table, "h_t_t_p_logs");
        let archived = Model::parse(
            "#[laravel::model::model(table = \"old_posts\", connection = \"archive\", route_key = \"slug\")]\nstruct Post { id: i64 }",
            "Post",
        )
        .unwrap();
        assert_eq!(
            (archived.table.as_str(), archived.connection.as_deref()),
            ("old_posts", Some("archive"))
        );
    }

    #[test]
    fn each_engines_default_of_true_is_read() {
        for default in ["true", "TRUE", "1", "'1'", "'t'::boolean"] {
            assert!(is_true(default), "{default}");
        }
        for default in ["false", "0", "'0'", "10", "NULL", ""] {
            assert!(!is_true(default), "{default}");
        }
    }

    #[test]
    fn each_engines_type_names_give_the_length_and_long_text() {
        let table = Table {
            types: BTreeMap::from([
                ("postgres".to_owned(), "character varying(120)".to_owned()),
                ("mysql".to_owned(), "varchar(80)".to_owned()),
                ("code".to_owned(), "character(2)".to_owned()),
                ("sqlite".to_owned(), "varchar".to_owned()),
                ("body".to_owned(), "text".to_owned()),
                ("long".to_owned(), "longtext".to_owned()),
                ("medium".to_owned(), "MEDIUMTEXT".to_owned()),
                ("tiny".to_owned(), "tinytext".to_owned()),
                ("views".to_owned(), "integer".to_owned()),
            ]),
            unique: ["slug".to_owned()].into(),
            ..Table::default()
        };
        let lengths: Vec<_> = ["postgres", "mysql", "code", "sqlite", "views", "missing"]
            .map(|column| table.max_length(column))
            .into();
        assert_eq!(lengths, [Some(120), Some(80), Some(2), None, None, None]);
        let long: Vec<_> = ["body", "long", "medium", "tiny", "mysql"]
            .map(|column| table.is_long_text(column))
            .into();
        assert_eq!(long, [true, true, true, false, false]);
        assert!(table.is_unique("slug") && !table.is_unique("body"));
    }

    #[test]
    fn secrets_and_skipped_fields_are_hidden() {
        let user = Model::parse(USER, "User").unwrap();
        assert!(field(&user, "password").hidden);
        assert!(field(&user, "remember_token").hidden);
        assert!(!field(&user, "email").hidden);

        let source = "struct Key { api_token: String, #[serde(rename = \"x\", skip_serializing)] note: String }";
        let key = Model::parse(source, "Key").unwrap();
        assert!(field(&key, "api_token").hidden);
        assert!(field(&key, "note").hidden);
    }

    #[test]
    fn the_title_is_a_well_known_text_column() {
        let user = Model::parse(USER, "User").unwrap();
        assert_eq!(user.title_column(), Some("name"));
        let tag = Model::parse("struct Tag { id: i64, code: String, label: Option<String> }", "Tag").unwrap();
        assert_eq!(tag.title_column(), Some("label"));
        let only = Model::parse("struct Tag { id: i64, code: String }", "Tag").unwrap();
        assert_eq!(only.title_column(), Some("code"));
    }

    #[test]
    fn a_missing_struct_is_reported() {
        assert!(Model::parse("struct Other { id: i64 }", "Tag").is_err());
    }

    #[test]
    fn models_are_found_through_the_module_tree() {
        let project = Scratch::new(&[
            (
                "src/lib.rs",
                "pub mod admin;\npub mod models;\npub mod policies;\n#[path = \"../domain/blog.rs\"]\npub mod blog;\n",
            ),
            (
                "src/models/mod.rs",
                "mod user;\npub mod shop;\n\npub use user::{Role, User, UserFactory};\n",
            ),
            (
                "src/models/user.rs",
                "#[derive(Clone, halogen::HasLabel, halogen::HasOptions)]\npub enum Role { Admin, Viewer }\n\
                     pub enum Shape { Circle(f64) }\n#[model]\npub struct User { pub id: i64, pub role: Option<Role> }\n\
                     pub struct UserFactory;\n",
            ),
            ("src/models/shop/mod.rs", "mod order;\n\npub use order::*;\n"),
            (
                "src/models/shop/order.rs",
                "#[model]\npub struct Order { pub id: i64 }\n",
            ),
            ("src/policies/mod.rs", "mod post;\n\npub use post::PostPolicy;\n"),
            ("src/policies/post.rs", "pub struct PostPolicy;\n"),
            ("src/admin/mod.rs", "pub mod pages;\npub mod resources;\n"),
            (
                "src/admin/resources/mod.rs",
                "mod orders;\n\npub use orders::OrderResource;\n",
            ),
            (
                "src/admin/resources/orders.rs",
                "#[halogen::resource(model = Order, policy = crate::policies::OrderPolicy, navigation_sort = 2)]\n\
                     impl halogen::ResourceHooks for OrderResource {}\n",
            ),
            (
                "src/admin/pages/mod.rs",
                "mod settings;\n\npub use settings::SettingsPage;\n",
            ),
            (
                "src/admin/pages/settings.rs",
                "#[halogen::page(policy = AdminPolicy::view_settings)]\nimpl halogen::Page for SettingsPage {}\n",
            ),
            (
                "domain/blog.rs",
                "pub mod inline {\n    #[model]\n    pub struct Post { pub id: i64 }\n}\n",
            ),
            // Not in the module tree.
            ("src/models/stray.rs", "#[model]\npub struct Stray { pub id: i64 }\n"),
        ]);
        let krate = Crate::read(&project.0);
        assert_eq!(krate.models(), ["Order", "Post", "User"]);
        let declared = |name: &str| krate.find(name).map(|d| (d.file.as_str(), d.module.as_str()));
        assert_eq!(declared("User"), Some(("src/models/user.rs", "crate::models")));
        assert_eq!(
            declared("Order"),
            Some(("src/models/shop/order.rs", "crate::models::shop"))
        );
        assert_eq!(
            declared("PostPolicy"),
            Some(("src/policies/post.rs", "crate::policies"))
        );
        assert_eq!(declared("Post"), Some(("src/../domain/blog.rs", "crate::blog::inline")));
        let resource = krate.find("OrderResource").unwrap();
        assert_eq!(resource.module, "crate::admin::resources");
        assert_eq!(
            (resource.argument("model"), resource.argument("policy")),
            (Some("Order"), Some("OrderPolicy"))
        );
        assert!(!resource.arguments.contains_key("navigation_sort"));
        let page = krate.find("SettingsPage").unwrap();
        assert_eq!(page.module, "crate::admin::pages");
        assert_eq!(
            page.arguments.get("policy").map(String::as_str),
            Some("AdminPolicy::view_settings")
        );

        assert!(krate.find_enum("Shape").is_none(), "its variant holds a value");
        let role = Enum {
            name: "Role".into(),
            module: "crate::models".into(),
            variants: vec!["Admin".into(), "Viewer".into()],
            has_options: true,
        };
        assert_eq!(krate.find_enum("Role"), Some(&role));
        assert_eq!(
            krate.resource_of("Order").map(|d| d.module.as_str()),
            Some("crate::admin::resources")
        );
        assert!(krate.resource_of("User").is_none());
        assert!(krate.resource_under("src/desk/", "Order").is_none());

        let user = find(&project.0, &krate, "User", None).unwrap();
        assert_eq!(
            (user.model.name.as_str(), user.module.as_str()),
            ("User", "crate::models")
        );
        assert_eq!(user.model.fields[1].enumeration, Some(role));
        let error = find(&project.0, &krate, "Stray", None).unwrap_err();
        assert!(error.contains("Pass its file with --path"), "{error}");
        let stray = find(&project.0, &krate, "Stray", Some(Path::new("src/models/stray.rs"))).unwrap();
        assert_eq!(stray.module, "crate::models");
    }
}
