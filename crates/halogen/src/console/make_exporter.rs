use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_resource::{Note, Project, rustfmt};
use super::model::{Kind, Model};
use super::stub;

/// Let a model's resource export its list: a CSV file of the records that its search, filters and
/// sort select, or an Excel workbook.
#[command("make:halogen-exporter")]
pub async fn make_exporter(
    /// The model whose resource exports, such as `Post`.
    model: String,
    /// Also export the model's columns that the table doesn't show.
    #[arg(short = 'G', long)]
    generate: bool,
    /// Write an Excel workbook, which the queue writes and a database notification links to, rather
    /// than a CSV file streamed as it is written.
    #[arg(long)]
    xlsx: bool,
    /// Replace the resource's `fn export` if it has one.
    #[arg(short = 'F', long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    report(console, make(&base, &model, generate, xlsx, force))
}

/// Prints a generator's notes, or its error, and returns its exit code.
pub(super) fn report(console: &mut Console, made: Result<Vec<Note>, String>) -> u8 {
    match made {
        Ok(notes) => {
            for note in notes {
                match note {
                    Note::Done(message) => console.success(message),
                    Note::Warn(message) => console.warn(message),
                    Note::Snippet(title, code) => console.note(title, code),
                }
            }
            0
        }
        Err(error) => {
            console.error(error);
            1
        }
    }
}

/// Adds `fn export` to `model`'s resource under the project at `base`.
pub(crate) fn make(base: &Path, model: &str, generate: bool, xlsx: bool, force: bool) -> Result<Vec<Note>, String> {
    let target = Target::read(base, model, "export", force)?;
    let columns: Vec<&str> = match generate {
        true => {
            let table = edit::function_body(&target.source, "table").unwrap_or_default();
            target
                .model
                .fields
                .iter()
                .filter(|f| f.relation.is_none() && !f.hidden && f.kind != Kind::PasswordHash)
                .map(|f| f.name.as_str())
                .filter(|column| named_at(table, &target.model.name, column).is_empty())
                .collect()
        }
        false => Vec::new(),
    };
    let mut items = vec!["ExportAction"];
    if !columns.is_empty() {
        items.push("ExportColumn");
    }
    if xlsx {
        items.push("ExportFormat");
    }
    let method = stub::export_method(&target.model.name, &columns, xlsx);
    let mut notes = target.add(base, &method, &[("halogen::export", &items)])?;
    let panel = Project { base }.read("src/admin/mod.rs").unwrap_or_default();
    if xlsx && !panel.contains(".database_notifications::<") {
        notes.push(Note::Warn(
            "A workbook arrives as a database notification: the panel needs `database_notifications`, which \
             `halogen:install --notifications` sets up, and a queue worker."
                .to_owned(),
        ));
    }
    Ok(notes)
}

/// The resource of a model, which a generator adds a method to.
pub(super) struct Target {
    pub(super) model: Model,
    pub(super) resource: String,
    pub(super) file: String,
    pub(super) source: String,
    method: &'static str,
}

impl Target {
    /// Reads `model` and its resource under the project at `base`, which gets the method `method`.
    /// With `force`, an existing `method` is removed; without it, it is an error.
    pub(super) fn read(base: &Path, model: &str, method: &'static str, force: bool) -> Result<Self, String> {
        let name = model.studly();
        let project = Project { base };
        let model_file = format!("src/models/{}.rs", name.snake());
        let parsed =
            Model::parse(&project.read(&model_file)?, &name).map_err(|error| format!("{model_file}: {error}"))?;
        let resource = format!("{name}Resource");
        let file = format!("src/admin/resources/{}.rs", name.plural().snake());
        let source = project
            .read(&file)
            .map_err(|error| format!("{error}. Create the resource first, with `make:halogen-resource {name}`."))?;
        let source = match edit::remove_method(&source, method) {
            Some(_) if !force => {
                return Err(format!(
                    "{resource} already has `fn {method}` in {file}. Pass --force to replace it."
                ));
            }
            Some(removed) => removed,
            None => source,
        };
        Ok(Self {
            model: parsed,
            resource,
            file,
            source,
            method,
        })
    }

    /// Adds `code`, the method, to the resource's `impl`, with the `use` lines of `imports`, or says
    /// how to when the file has no such `impl`.
    pub(super) fn add(&self, base: &Path, code: &str, imports: &[(&str, &[&str])]) -> Result<Vec<Note>, String> {
        let Self {
            resource,
            file,
            source,
            method,
            ..
        } = self;
        let Some(mut edited) = edit::add_method(source, resource, code) else {
            let uses: String = imports
                .iter()
                .map(|(module, items)| format!("use {module}::{{{}}};\n", items.join(", ")))
                .collect();
            return Ok(vec![Note::Snippet(
                format!("Add `fn {method}` to the `impl {resource}` in {file}"),
                format!("{uses}\n{code}"),
            )]);
        };
        for (module, items) in imports {
            edited = edit::add_uses(&edited, module, items);
        }
        let project = Project { base };
        project.write(file, &edited)?;
        rustfmt(&project.path(file));
        Ok(vec![Note::Done(format!(
            "Added `fn {method}` to {resource} in {file}."
        ))])
    }
}

/// Where `code` names `model`'s `column`, as in `TextColumn::new(Post::title)`.
pub(super) fn named_at(code: &str, model: &str, column: &str) -> Vec<usize> {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    let needle = format!("{model}::{column}");
    code.match_indices(&needle)
        .map(|(at, _)| at)
        .filter(|&at| !code[at + needle.len()..].starts_with(is_ident) && !code[..at].ends_with(is_ident))
        .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A scratch project with a post model and its resource, whose table shows its title.
    pub(crate) struct Scratch(pub(crate) PathBuf);

    impl Scratch {
        pub(crate) fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write(
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub category_id: Option<i64>,\n    pub title: \
                 String,\n    pub excerpt: Option<String>,\n    #[default]\n    pub published: bool,\n    \
                 #[serde(skip)]\n    pub secret: String,\n    pub created_at: Timestamp,\n\n    #[belongs_to]\n    \
                 pub category: BelongsTo<Category>,\n}\n\nhalogen::columns!(Post);\n",
            );
            scratch.write(
                "src/admin/resources/posts.rs",
                "use halogen::form::{Form, Select, TextEntry, TextInput, Toggle};\nuse halogen::table::{Table, \
                 TextColumn};\n\nuse crate::models::{Category, Post, PostPolicy};\n\n#[halogen::resource(model = \
                 Post, policy = PostPolicy)]\nimpl PostResource {\n    fn form(form: Form<Post>) -> Form<Post> {\n        \
                 form.components((\n            TextInput::new(Post::title).required(),\n            \
                 Select::relationship(Post::category_id, Category::name).label(\"Section\"),\n            \
                 Toggle::new(Post::published),\n            TextEntry::new(Post::created_at),\n        ))\n    \
                 }\n\n    fn table(table: Table<Post>) -> Table<Post> {\n        \
                 table.columns((TextColumn::new(Post::title),))\n    }\n}\n",
            );
            scratch
        }

        pub(crate) fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        pub(crate) fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn exports_the_table_or_with_generate_the_models_other_columns() {
        let project = Scratch::new("make-exporter");

        let notes = make(&project.0, "Post", false, false, false).unwrap();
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
            make(&project.0, "Post", true, true, false).unwrap_err(),
            "PostResource already has `fn export` in src/admin/resources/posts.rs. Pass --force to replace it."
        );
        let notes = make(&project.0, "Post", true, true, true).unwrap();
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
        assert!(resource.contains(".format(ExportFormat::Xlsx)"));
    }

    #[test]
    fn a_model_without_a_resource_is_an_error() {
        let project = Scratch::new("make-exporter-errors");
        project.write("src/models/tag.rs", "#[model]\npub struct Tag {\n    pub id: i64,\n}\n");
        let error = make(&project.0, "Tag", false, false, false).unwrap_err();
        assert!(
            error.ends_with("Create the resource first, with `make:halogen-resource Tag`."),
            "{error}"
        );
    }

    #[test]
    fn a_column_is_named_whole() {
        assert_eq!(named_at("TextColumn::new(Post::title)", "Post", "title"), [16]);
        assert!(named_at("TextColumn::new(Post::title_case)", "Post", "title").is_empty());
        assert!(named_at("TextColumn::new(BlogPost::title)", "Post", "title").is_empty());
    }
}
