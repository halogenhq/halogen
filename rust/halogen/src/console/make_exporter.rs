use std::collections::HashSet;
use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;
use syn::ExprPath;
use syn::visit::Visit;

use super::edit::{self, RESOURCE_HOOKS};
use super::model::{self, Crate, Kind, Model};
use super::project::{Edit, Flags, Note, PANEL, Project, report};
use super::stub::resource::export_method;
use super::stub::use_path;

/// Let a model's resource export its list: a CSV file of the records that its search, filters and
/// sort select, or an Excel workbook.
#[command("make:halogen-exporter")]
pub(super) async fn make_exporter(
    /// The model whose resource exports, such as `Post`.
    #[arg(value_name = "MODEL")]
    name: Option<String>,
    /// Write an Excel workbook, which the queue writes and a database notification links to, rather
    /// than a CSV file streamed as it is written.
    #[arg(long)]
    xlsx: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .model_required(name.as_deref())
        .and_then(|model| make(&base, &model, &flags, xlsx));
    report(console, made)
}

/// Adds `fn export` to `model`'s resource under the project at `base`.
pub(crate) fn make(base: &Path, model: &str, flags: &Flags, xlsx: bool) -> Result<Vec<Note>, String> {
    let target = Target::read(base, model, flags, "export")?;
    let name = &target.model.name;
    let columns: Vec<&str> = if flags.generate {
        let shown = target.table_columns();
        target
            .model
            .fields
            .iter()
            .filter(|f| f.relation.is_none() && !f.hidden && f.kind != Kind::PasswordHash)
            .map(|f| f.name.as_str())
            .filter(|column| !shown.contains(*column))
            .collect()
    } else {
        Vec::new()
    };
    let mut items = vec!["ExportAction"];
    if !columns.is_empty() {
        items.push("ExportColumn");
    }
    if xlsx {
        items.push("Xlsx");
    }
    let method = export_method(&target.project, name, &columns, xlsx);
    let mut notes = target.put(&method, &[("halogen::export", &items)])?;
    let panel = target.project.read(PANEL).unwrap_or_default();
    if xlsx && !panel.contains(".database_notifications::<") {
        notes.push(Note::Warn(
            "A workbook arrives as a database notification: the panel needs `database_notifications`, which \
             `halogen:install --notifications` sets up, and a queue worker."
                .to_owned(),
        ));
    }
    Ok(notes)
}

/// The resource of a model, which a generator gives a method.
pub(super) struct Target<'a> {
    pub(super) project: Project<'a>,
    pub(super) model: Model,
    pub(super) resource: String,
    file: String,
    pub(super) source: String,
    method: &'static str,
}

impl<'a> Target<'a> {
    /// Reads `model`, in the module tree or the file that `--path` names, and its resource under the
    /// project at `base`, which gets the method `method`. An existing one is an error, unless `--force`
    /// replaces it.
    pub(super) fn read(base: &'a Path, model: &str, flags: &Flags, method: &'static str) -> Result<Self, String> {
        let name = model.studly();
        let project = Project { base };
        let model = model::find(base, &Crate::read(base), &name, flags.path.as_deref())?.model;
        let resource = format!("{name}Resource");
        let file = format!("src/admin/resources/{}.rs", name.plural().snake());
        let source = project
            .read(&file)
            .map_err(|error| format!("{error}. Create the resource first, with `make:halogen-resource {name}`."))?;
        let written = edit::parse(&source).is_some_and(|file| {
            edit::implementation(&file, RESOURCE_HOOKS, Some(&resource))
                .is_some_and(|hooks| edit::method(hooks, method).is_some())
        });
        if written && !flags.force {
            return Err(format!(
                "{resource} already has `fn {method}` in {file}. Pass --force to replace it."
            ));
        }
        Ok(Self {
            project,
            model,
            resource,
            file,
            source,
            method,
        })
    }

    /// Puts `code`, the method, in the resource's `impl`, with the `use` lines of `imports`, or says how
    /// to when the file has no such `impl`.
    pub(super) fn put(&self, code: &str, imports: &[(&str, &[&str])]) -> Result<Vec<Note>, String> {
        let Self {
            project,
            resource,
            file,
            method,
            ..
        } = self;
        let put = project.edit(file, |source| {
            let edited = edit::put_method(source, resource, method, code)?;
            imports
                .iter()
                .try_fold(edited, |edited, (module, items)| edit::add_uses(&edited, module, items))
        })?;
        if put == Edit::Unplaced {
            let uses: String = imports
                .iter()
                .map(|(module, items)| format!("use {};\n", use_path(module, *items)))
                .collect();
            return Ok(vec![Note::Snippet(
                format!("Add `fn {method}` to the `impl {resource}` in {file}"),
                format!("{uses}\n{code}"),
            )]);
        }
        Ok(vec![Note::Done(format!(
            "Added `fn {method}` to {resource} in {file}."
        ))])
    }

    /// The model's columns that the resource's `fn table` names, as in `TextColumn::new(Post::title)`.
    fn table_columns(&self) -> HashSet<String> {
        let mut shown = NamedColumns {
            model: &self.model.name,
            columns: HashSet::new(),
        };
        if let Some(file) = edit::parse(&self.source)
            && let Some(hooks) = edit::implementation(&file, RESOURCE_HOOKS, Some(&self.resource))
            && let Some(table) = edit::method(hooks, "table")
        {
            shown.visit_block(&table.block);
        }
        shown.columns
    }
}

/// Collects the columns of `model` that code names, such as `title` of `Post::title`.
struct NamedColumns<'a> {
    model: &'a str,
    columns: HashSet<String>,
}

impl<'ast> Visit<'ast> for NamedColumns<'_> {
    fn visit_expr_path(&mut self, expr: &'ast ExprPath) {
        let mut segments = expr.path.segments.iter().rev();
        if let (Some(column), Some(owner)) = (segments.next(), segments.next())
            && owner.ident == self.model
        {
            self.columns.insert(column.ident.to_string());
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    /// A project with a post model and its resource, whose table shows its title.
    pub(in crate::console) fn blog() -> Scratch {
        Scratch::new(&[
            ("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n"),
            (
                "src/models/mod.rs",
                "mod post;\nmod tag;\nmod user;\n\npub use post::Post;\npub use tag::Tag;\npub use user::User;\n",
            ),
            (
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub category_id: Option<i64>,\n    pub title: \
                 String,\n    pub excerpt: Option<String>,\n    #[default]\n    pub published: bool,\n    \
                 #[serde(skip)]\n    pub secret: String,\n    pub created_at: Timestamp,\n\n    #[belongs_to]\n    \
                 pub category: BelongsTo<Category>,\n}\n",
            ),
            (
                "src/admin/resources/posts.rs",
                "use halogen::form::{Form, Select, TextEntry, TextInput, Toggle};\nuse halogen::table::{Table, \
                 TextColumn};\n\nuse crate::models::{Category, Post, PostPolicy};\n\n#[halogen::resource(model = \
                 Post, policy = PostPolicy)]\nimpl halogen::ResourceHooks for PostResource {\n    fn form(form: \
                 Form<Post>) -> Form<Post> {\n        form.components((\n            \
                 TextInput::new(Post::title).required(),\n            Select::relationship(Post::category_id, \
                 Category::name).label(\"Section\"),\n            Toggle::new(Post::published),\n            \
                 TextEntry::new(Post::created_at),\n        ))\n    }\n\n    fn table(table: Table<Post>) -> \
                 Table<Post> {\n        table.columns((TextColumn::new(Post::title),))\n    }\n}\n",
            ),
        ])
    }

    #[test]
    fn exports_the_table_or_with_generate_the_models_other_columns() {
        let project = blog();

        let notes = make(&project.0, "Post", &Flags::with(false, false), false).unwrap();
        assert_eq!(
            notes,
            [Note::Done(
                "Added `fn export` to PostResource in src/admin/resources/posts.rs.".to_owned()
            )]
        );
        let resource = project.read("src/admin/resources/posts.rs");
        assert!(resource.contains("use halogen::export::ExportAction;\n"), "{resource}");
        assert!(resource.contains("fn export(action: ExportAction<Post>) -> ExportAction<Post> {"));

        assert_eq!(
            make(&project.0, "Post", &Flags::with(true, false), true).unwrap_err(),
            "PostResource already has `fn export` in src/admin/resources/posts.rs. Pass --force to replace it."
        );
        let notes = make(&project.0, "Post", &Flags::with(true, true), true).unwrap();
        assert!(matches!(&notes[1], Note::Warn(warning) if warning.contains("database_notifications")));
        let resource = project.read("src/admin/resources/posts.rs");
        assert_eq!(resource.matches("fn export(").count(), 1, "{resource}");
        for column in ["id", "category_id", "excerpt", "published", "created_at"] {
            assert!(
                resource.contains(&format!("ExportColumn::new(Post::{column})")),
                "{resource}"
            );
        }
        assert!(!resource.contains("ExportColumn::new(Post::title)") && !resource.contains("Post::secret"));
        assert!(resource.contains(".formats(Xlsx)"));
    }

    #[test]
    fn a_model_without_a_resource_is_an_error() {
        let project = blog();
        project.write("src/models/tag.rs", "#[model]\npub struct Tag {\n    pub id: i64,\n}\n");
        let error = make(&project.0, "Tag", &Flags::with(false, false), false).unwrap_err();
        assert!(
            error.ends_with("Create the resource first, with `make:halogen-resource Tag`."),
            "{error}"
        );
    }

    #[test]
    fn a_resource_without_hooks_gets_the_method_to_paste() {
        let project = blog();
        project.write("src/admin/resources/posts.rs", "// Post::title\n");
        assert_eq!(
            make(&project.0, "Post", &Flags::with(false, false), false).unwrap(),
            [Note::Snippet(
                "Add `fn export` to the `impl PostResource` in src/admin/resources/posts.rs".into(),
                format!(
                    "use halogen::export::ExportAction;\n\n{}",
                    export_method(&project.project(), "Post", &[], false)
                ),
            )]
        );
        assert_eq!(project.read("src/admin/resources/posts.rs"), "// Post::title\n");
    }
}
