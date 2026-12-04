use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::model::{Kind, Model};
use super::stub::{self, MANAGED, Relation, Resource};

/// Create a Halogen resource for a model.
#[command("make:halogen-resource")]
pub async fn make_resource(
    /// The model, such as `Post`. Without it, the command asks for one.
    model: Option<String>,
    /// Choose the form fields and table columns from the model's fields.
    #[arg(short = 'G', long)]
    generate: bool,
    /// The model's column that labels its records, such as `title`. Without it, a text column such as
    /// `name` or `title` does.
    #[arg(long, value_name = "COLUMN")]
    record_title_attribute: Option<String>,
    /// Authorize the View page with the policy's own `view` method, rather than with `update`.
    #[arg(long)]
    view: bool,
    /// Overwrite the resource if it exists.
    #[arg(short = 'F', long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let base = laravel::config().app.base_path.clone();
    let model = match model {
        Some(model) => model,
        None => {
            console
                .ask("Which model is the resource for?")
                .placeholder("Post")
                .autocomplete(models(&base))
                .required(true)
                .await?
        }
    };
    let options = Options {
        generate,
        record_title_attribute: record_title_attribute.as_deref(),
        view,
        force,
    };
    Ok(match make(&base, &model, &options) {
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
    })
}

/// How `make:halogen-resource` writes the resource.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Options<'a> {
    /// Choose the form fields and table columns from the model's fields.
    pub(crate) generate: bool,
    /// The column that labels the records, rather than the one the command picks.
    pub(crate) record_title_attribute: Option<&'a str>,
    /// Authorize the View page with the policy's `view`.
    pub(crate) view: bool,
    /// Overwrite the resource if it exists.
    pub(crate) force: bool,
}

/// The models under `src/models` of the project at `base`, such as `BlogPost` for `blog_post.rs`.
fn models(base: &Path) -> Vec<String> {
    let mut models: Vec<String> = fs::read_dir(base.join("src/models"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".rs")?;
            (stem != "mod").then(|| stem.studly())
        })
        .collect();
    models.sort();
    models
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Note {
    Done(String),
    Warn(String),
    /// Code that the command couldn't add itself, for the user to paste.
    Snippet(String, String),
}

/// Writes `src/admin/resources/<plural>.rs` for `model` under the project at `base`, and registers it.
pub(crate) fn make(base: &Path, model: &str, options: &Options) -> Result<Vec<Note>, String> {
    let Options {
        generate,
        record_title_attribute,
        view,
        force,
    } = *options;
    let name = model.studly();
    let snake = name.snake();
    let module = name.plural().snake();
    let resource = format!("{name}Resource");
    let project = Project { base };

    let model_file = format!("src/models/{snake}.rs");
    let source = project.read(&model_file)?;
    let parsed = Model::parse(&source, &name).map_err(|error| format!("{model_file}: {error}"))?;
    if let Some(title) = record_title_attribute
        && !parsed.fields.iter().any(|f| f.name == title && f.relation.is_none())
    {
        return Err(format!("{name} has no `{title}` column to label its records."));
    }
    let resource_file = format!("src/admin/resources/{module}.rs");
    if project.path(&resource_file).exists() && !force {
        return Err(format!("{resource_file} already exists. Pass --force to overwrite it."));
    }

    let mut notes = Vec::new();
    project.ensure_columns(&model_file, &source, &parsed, &mut notes)?;
    let relations = match generate {
        true => project.relations(&parsed, &mut notes)?,
        false => Vec::new(),
    };
    let policy_module = project.policy(&name, &source, view, &mut notes)?;

    let code = Resource {
        model: &parsed,
        policy_module,
        generate,
        relations: &relations,
        record_title_attribute,
        view,
    }
    .render();
    project.write(&resource_file, &code)?;
    rustfmt(&project.path(&resource_file));
    notes.push(Note::Done(format!("Created {resource_file}.")));
    if generate {
        for field in skipped(&parsed, &relations) {
            notes.push(Note::Warn(format!(
                "No form field for `{field}`: Halogen can't edit its type yet, so add one by hand if you need it."
            )));
        }
    }
    project.register(&module, &resource, &mut notes)?;
    Ok(notes)
}

pub(super) struct Project<'a> {
    pub(super) base: &'a Path,
}

impl Project<'_> {
    pub(super) fn path(&self, file: &str) -> PathBuf {
        self.base.join(file)
    }

    pub(super) fn read(&self, file: &str) -> Result<String, String> {
        fs::read_to_string(self.path(file)).map_err(|error| format!("Can't read {file}: {error}"))
    }

    pub(super) fn write(&self, file: &str, contents: &str) -> Result<(), String> {
        let path = self.path(file);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|error| format!("Can't create {}: {error}", dir.display()))?;
        }
        fs::write(&path, contents).map_err(|error| format!("Can't write {file}: {error}"))
    }

    /// Adds `halogen::columns!(Model);` after the model, which the typed columns of the resource need.
    pub(super) fn ensure_columns(
        &self,
        file: &str,
        source: &str,
        model: &Model,
        notes: &mut Vec<Note>,
    ) -> Result<(), String> {
        if model.has_columns {
            return Ok(());
        }
        let line = format!("halogen::columns!({});", model.name);
        match edit::insert_after_struct(source, &model.name, &line) {
            Some(edited) => {
                self.write(file, &edited)?;
                notes.push(Note::Done(format!("Added `{line}` to {file}.")));
            }
            None => notes.push(Note::Snippet(
                format!("Add this line after `{}` in {file}", model.name),
                line,
            )),
        }
        Ok(())
    }

    /// The `*_id` columns whose prefix names a model with a text column to label its records.
    pub(super) fn relations(&self, model: &Model, notes: &mut Vec<Note>) -> Result<Vec<Relation>, String> {
        let mut relations = Vec::new();
        let keys = model.fields.iter().filter(|f| f.kind == Kind::Integer && !f.hidden);
        for key in keys {
            let Some(prefix) = key.name.strip_suffix("_id") else {
                continue;
            };
            let file = format!("src/models/{prefix}.rs");
            if !self.path(&file).exists() {
                continue;
            }
            let name = prefix.studly();
            let source = self.read(&file)?;
            let related = Model::parse(&source, &name).map_err(|error| format!("{file}: {error}"))?;
            let Some(title) = related.title_column() else {
                notes.push(Note::Warn(format!(
                    "No select for `{}`: {name} has no text column to label its records.",
                    key.name
                )));
                continue;
            };
            if related.name != model.name {
                self.ensure_columns(&file, &source, &related, notes)?;
            }
            relations.push(Relation {
                column: key.name.clone(),
                model: name,
                title: title.to_owned(),
            });
        }
        Ok(relations)
    }

    /// The module that exports the model's policy, and with `view`, says to add its `view` method when
    /// it has none. Without a policy, writes one that lets every panel user manage the records, since
    /// a resource can't exist without a policy, and warns that it does.
    fn policy(
        &self,
        model: &str,
        model_source: &str,
        view: bool,
        notes: &mut Vec<Note>,
    ) -> Result<&'static str, String> {
        let policy = format!("{model}Policy");
        let declared = |source: &str| edit::declares_struct(source, &policy);
        let found = if declared(model_source) {
            Some(("crate::models", model_source.to_owned()))
        } else {
            fs::read_dir(self.path("src/policies"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| fs::read_to_string(entry.path()).unwrap_or_default())
                .find(|source| declared(source))
                .map(|source| ("crate::policies", source))
        };
        if let Some((module, source)) = found {
            if view && !source.contains("fn view(") {
                notes.push(Note::Snippet(
                    format!("Add `view` to `{policy}`, which authorizes the View page"),
                    stub::view_method(model),
                ));
            }
            return Ok(module);
        }

        let snake = model.snake();
        let file = format!("src/policies/{snake}.rs");
        let code = stub::policy(model, view);
        let Ok(mod_source) = self.read("src/policies/mod.rs") else {
            notes.push(Note::Snippet(
                format!("Create {file} and export `{policy}` from `crate::policies`"),
                code,
            ));
            return Ok("crate::policies");
        };
        if self.path(&file).exists() {
            notes.push(Note::Snippet(format!("Add `{policy}` to {file}"), code));
            return Ok("crate::policies");
        }
        self.write(&file, &code)?;
        self.write("src/policies/mod.rs", &edit::add_module(&mod_source, &snake, &policy))?;
        notes.push(Note::Warn(format!(
            "Created {file}, which lets every panel user view, create, edit and delete every {}: narrow it to \
             your rules before you deploy.",
            model.snake().replace('_', " ")
        )));
        Ok("crate::policies")
    }

    /// Exports the resource from `src/admin/resources/mod.rs` and adds it to the panel.
    fn register(&self, module: &str, resource: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        let resources = "src/admin/resources/mod.rs";
        let source = self.read(resources).unwrap_or_default();
        self.write(resources, &edit::add_module(&source, module, resource))?;

        let panel = "src/admin/mod.rs";
        let call = format!(".resource(resources::{resource}::new())");
        let Ok(source) = self.read(panel) else {
            notes.push(Note::Warn(format!(
                "There's no {panel}: run `halogen:install` to create the panel."
            )));
            notes.push(Note::Snippet("Then add the resource to the panel".to_owned(), call));
            return Ok(());
        };
        let with_module = edit::add_public_module(&source, "resources");
        match edit::add_resource(&with_module, resource) {
            Some(edited) if edited == source => {}
            Some(edited) => {
                self.write(panel, &edited)?;
                notes.push(Note::Done(format!("Added {resource} to the panel in {panel}.")));
            }
            None => {
                if with_module != source {
                    self.write(panel, &with_module)?;
                }
                notes.push(Note::Snippet(format!("Add the resource to the panel in {panel}"), call));
            }
        }
        Ok(())
    }
}

/// The model's columns that a generated form has no field for.
fn skipped<'a>(model: &'a Model, relations: &[Relation]) -> Vec<&'a str> {
    model
        .fields
        .iter()
        .filter(|f| !f.hidden && f.relation.is_none() && !MANAGED.contains(&f.name.as_str()))
        .filter(|f| match f.kind {
            Kind::Integer => !relations.iter().any(|r| r.column == f.name),
            Kind::Boolean => f.nullable,
            Kind::Other => true,
            Kind::Text | Kind::Timestamp | Kind::Date | Kind::PasswordHash => false,
        })
        .map(|f| f.name.as_str())
        .collect()
}

/// Formats a generated file with the project's rustfmt settings, when rustfmt is installed.
pub(super) fn rustfmt(path: &Path) {
    let _ = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch project with the demo's layout.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-resource-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n}\n",
            );
            scratch.write(
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        .resource(resources::UserResource::new())\n}\n",
            );
            scratch.write(
                "src/admin/resources/mod.rs",
                "mod users;\n\npub use users::UserResource;\n",
            );
            scratch.write("src/policies/mod.rs", "mod admin;\n\npub use admin::AdminPolicy;\n");
            scratch.write("src/policies/admin.rs", "pub struct AdminPolicy;\n");
            scratch
        }

        fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const GENERATE: Options = Options {
        generate: true,
        record_title_attribute: None,
        view: false,
        force: false,
    };
    const FORCE: Options = Options {
        generate: false,
        record_title_attribute: None,
        view: false,
        force: true,
    };

    const TAG: &str = "#[model]\npub struct Tag {\n    pub id: i64,\n    pub user_id: Option<i64>,\n    pub name: String,\n    pub rank: Json<i64>,\n}\n";

    #[test]
    fn generates_and_registers_a_resource() {
        let project = Scratch::new("generate");
        project.write("src/models/tag.rs", TAG);

        let notes = make(&project.0, "Tag", &GENERATE).unwrap();

        let resource = project.read("src/admin/resources/tags.rs");
        assert!(
            resource
                .contains("#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::name)]")
        );
        assert!(resource.contains("use crate::policies::TagPolicy;"));
        assert!(resource.contains("Select::relationship(Tag::user_id, User::name)"));
        assert!(resource.contains("TextInput::new(Tag::name).required()"));
        assert!(
            project
                .read("src/models/tag.rs")
                .contains("}\n\nhalogen::columns!(Tag);\n")
        );
        assert!(
            project
                .read("src/models/user.rs")
                .ends_with("}\n\nhalogen::columns!(User);\n")
        );
        assert!(project.read("src/policies/tag.rs").contains("impl TagPolicy {"));
        assert_eq!(
            project.read("src/policies/mod.rs"),
            "mod admin;\nmod tag;\n\npub use admin::AdminPolicy;\npub use tag::TagPolicy;\n"
        );
        assert_eq!(
            project.read("src/admin/resources/mod.rs"),
            "mod tags;\nmod users;\n\npub use tags::TagResource;\npub use users::UserResource;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains(
            "        .resource(resources::UserResource::new())\n        .resource(resources::TagResource::new())\n}"
        ));
        assert!(
            notes.contains(&Note::Warn(
                "Created src/policies/tag.rs, which lets every panel user view, create, edit and delete every tag: \
             narrow it to your rules before you deploy."
                    .to_owned()
            ))
        );
        assert!(notes.contains(&Note::Warn(
            "No form field for `rank`: Halogen can't edit its type yet, so add one by hand if you need it.".to_owned()
        )));
    }

    #[test]
    fn never_overwrites_without_force() {
        let project = Scratch::new("force");
        project.write(
            "src/models/tag.rs",
            "pub struct Tag {\n    pub id: i64,\n}\n\nhalogen::columns!(Tag);\n\npub struct TagPolicy;\n",
        );
        project.write("src/admin/resources/tags.rs", "// mine\n");

        let error = make(&project.0, "Tag", &Options::default()).unwrap_err();
        assert_eq!(
            error,
            "src/admin/resources/tags.rs already exists. Pass --force to overwrite it."
        );
        assert_eq!(project.read("src/admin/resources/tags.rs"), "// mine\n");

        make(&project.0, "tag", &FORCE).unwrap();
        let resource = project.read("src/admin/resources/tags.rs");
        assert!(resource.contains("use crate::models::{Tag, TagPolicy};"));
        // Registering again leaves the panel as it is.
        make(&project.0, "Tag", &FORCE).unwrap();
        assert_eq!(project.read("src/admin/mod.rs").matches("TagResource").count(), 1);
        assert_eq!(
            project.read("src/admin/resources/mod.rs").matches("mod tags;").count(),
            1
        );
    }

    #[test]
    fn a_missing_model_is_an_error() {
        let project = Scratch::new("missing");
        let error = make(&project.0, "Tag", &GENERATE).unwrap_err();
        assert!(error.starts_with("Can't read src/models/tag.rs"), "{error}");
    }

    #[test]
    fn a_view_page_and_title_of_its_own() {
        let project = Scratch::new("view");
        project.write("src/models/tag.rs", TAG);
        let options = Options {
            record_title_attribute: Some("user_id"),
            view: true,
            ..Options::default()
        };

        make(&project.0, "Tag", &options).unwrap();
        assert!(project.read("src/admin/resources/tags.rs").contains(
            "#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::user_id, view = true)]"
        ));
        assert!(
            project
                .read("src/policies/tag.rs")
                .contains("pub fn view(_user: &User, _record: &Tag) -> bool")
        );

        // An existing policy without `view` gets the method to add.
        let options = Options { force: true, ..options };
        project.write("src/policies/tag.rs", "pub struct TagPolicy;\n");
        let notes = make(&project.0, "Tag", &options).unwrap();
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(title, code) if title.starts_with("Add `view` to `TagPolicy`") && code.contains("fn view("))),
            "{notes:?}"
        );

        let error = make(
            &project.0,
            "Tag",
            &Options {
                record_title_attribute: Some("title"),
                ..options
            },
        )
        .unwrap_err();
        assert_eq!(error, "Tag has no `title` column to label its records.");
    }

    #[test]
    fn the_models_to_choose_from_are_the_model_files() {
        let project = Scratch::new("models");
        project.write("src/models/blog_post.rs", "");
        project.write("src/models/mod.rs", "");
        assert_eq!(models(&project.0), ["BlogPost", "User"]);
    }
}
