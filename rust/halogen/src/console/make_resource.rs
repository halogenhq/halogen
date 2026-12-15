use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::model::{self, Crate, Found, Kind, Model, PROSE, Table};
use super::project::{Flags, Note, Project, report};
use super::stub::{self, MANAGED, Relation, RelationManager, Resource};
use super::stubs::render;
use super::{edit, make_relation_manager};
use crate::http::routes::PANEL_SEGMENTS;

/// Create a Halogen resource for a model, or with `--all`, for every model that has none. With
/// `--simple`, its list creates and edits the records in modals.
#[command("make:halogen-resource")]
pub(super) async fn make_resource(
    /// The model, such as `Post`. Without it, `--model` or `--all`, the command asks for one.
    #[arg(value_name = "MODEL")]
    name: Option<String>,
    /// The model's column that labels its records, such as `title`. Without it, a text column such as
    /// `name` or `title` does.
    #[arg(long, value_name = "COLUMN")]
    record_title_attribute: Option<String>,
    /// Authorize the View page with the policy's own `view` method, rather than with `update`.
    #[arg(long)]
    view: bool,
    /// Make a simple resource, whose list creates and edits the records in modals, with no create or
    /// edit page.
    #[arg(long)]
    simple: bool,
    /// Create a resource for each model of the crate that has none yet.
    #[arg(long)]
    all: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> laravel::Result<u8> {
    let base = laravel::config().app.base_path.clone();
    let mut options = Options {
        generate: flags.generate,
        record_title_attribute: record_title_attribute.as_deref(),
        view,
        simple,
        force: flags.force,
        path: flags.path.as_deref(),
        tables: None,
    };
    if all {
        if (&name, &flags.model, &flags.path, &record_title_attribute) != (&None, &None, &None, &None) {
            let refused =
                "--all creates a resource for every model: name no model, --path or --record-title-attribute.";
            return Ok(report(console, Err(refused.to_owned())));
        }
        let models: Vec<String> = without_resource(&Crate::read(&base))
            .into_iter()
            .filter(|model| !is_reserved(model))
            .collect();
        let (mut tables, mut notes) = read_tables(&base, &models, None, flags.generate).await;
        let related: Vec<String> = managed_models(&base, &models, None)
            .into_iter()
            .filter(|related| !models.contains(related))
            .collect();
        let (related, related_notes) = read_tables(&base, &related, None, flags.generate).await;
        tables.extend(related);
        notes.extend(related_notes);
        options.tables = Some(&tables);
        let made = make_all(&base, &options).map(|made| {
            notes.extend(made);
            notes
        });
        return Ok(report(console, made));
    }
    let model = match flags.model_or(name.as_deref()) {
        Ok(Some(model)) => model,
        Ok(None) => {
            console
                .ask("Which model is the resource for?")
                .placeholder("Post")
                .autocomplete(Crate::read(&base).models())
                .required(true)
                .await?
        }
        Err(error) => return Ok(report(console, Err(error))),
    };
    let (mut tables, mut notes) = read_tables(&base, std::slice::from_ref(&model), options.path, flags.generate).await;
    let related: Vec<String> = managed_models(&base, std::slice::from_ref(&model), options.path)
        .into_iter()
        .filter(|related| related.studly() != model.studly())
        .collect();
    let (related, related_notes) = read_tables(&base, &related, None, flags.generate).await;
    tables.extend(related);
    notes.extend(related_notes);
    options.tables = Some(&tables);
    let made = make(&base, &model, &options).map(|made| {
        notes.extend(made);
        notes
    });
    Ok(report(console, made))
}

/// What `--generate` reads of the models' tables, by model.
pub(crate) type Tables = BTreeMap<String, Table>;

/// Reads the table of each of `models` of the project at `base`, the one in `path` when it is
/// given, when `generate` asks for the fields: a column's length, its unique index and whether it
/// holds long text, which the model's Rust types don't say. A table that the database hasn't got, or
/// that it can't read, is a note, and its model's fields go without them.
pub(crate) async fn read_tables(
    base: &Path,
    models: &[String],
    path: Option<&Path>,
    generate: bool,
) -> (Tables, Vec<Note>) {
    let mut tables = Tables::new();
    let mut notes = Vec::new();
    if !generate {
        return (tables, notes);
    }
    let krate = Crate::read(base);
    for name in models {
        // `make` reports a model that it can't find.
        let Ok(found) = model::find(base, &krate, &name.studly(), path) else {
            continue;
        };
        let Model { name, table, .. } = &found.model;
        let without = "so its fields go without the lengths, unique checks and long text that the table would give";
        match Table::read(&found.model).await {
            Ok(Some(read)) => {
                tables.insert(name.clone(), read);
            }
            Ok(None) => notes.push(Note::Warn(format!(
                "The database has no table `{table}` for {name} yet, {without}: migrate it, then generate again."
            ))),
            Err(error) => notes.push(Note::Warn(format!(
                "Can't read the table `{table}` of {name} ({error}), {without}."
            ))),
        }
    }
    (tables, notes)
}

/// The models that the relation managers of `models` relate to, which `--generate` writes beside
/// their resources, each once.
fn managed_models(base: &Path, models: &[String], path: Option<&Path>) -> BTreeSet<String> {
    let krate = Crate::read(base);
    models
        .iter()
        .filter_map(|name| model::find(base, &krate, &name.studly(), path).ok())
        .flat_map(|found| found.model.fields)
        .filter_map(|field| field.relation)
        .filter(|relation| matches!(relation.kind.as_str(), "has_many" | "belongs_to_many"))
        .filter_map(|relation| relation.related)
        .filter(|related| krate.find(related).is_some_and(|declared| declared.is_model))
        .collect()
}

/// Whether the slug of `model`'s resource is one of the panel's own paths.
fn is_reserved(model: &str) -> bool {
    PANEL_SEGMENTS.contains(&slug(model).as_str())
}

fn slug(model: &str) -> String {
    model.studly().plural().snake().replace('_', "-")
}

/// The models of the crate that have no resource yet.
fn without_resource(krate: &Crate) -> Vec<String> {
    krate
        .models()
        .into_iter()
        .filter(|model| krate.resource_of(model).is_none())
        .collect()
}

/// How `make:halogen-resource` writes the resource.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Options<'a> {
    /// Choose the form fields, table columns and relation managers from the model's fields, and test
    /// the resource.
    pub(crate) generate: bool,
    /// The column that labels the records, rather than the one the command picks.
    pub(crate) record_title_attribute: Option<&'a str>,
    /// Authorize the View page with the policy's `view`.
    pub(crate) view: bool,
    /// Create and edit the records in modals on the list, with no create or edit page.
    pub(crate) simple: bool,
    /// Overwrite the resource, its test and its relation managers if they exist.
    pub(crate) force: bool,
    /// The model's file, when the module tree doesn't lead to it.
    pub(crate) path: Option<&'a Path>,
    /// The models' tables that [`read_tables`] read, which size and check the generated fields.
    pub(crate) tables: Option<&'a Tables>,
}

/// Writes a resource for each model of the project at `base` that has none, as [`make`] does, and
/// says why it skipped a model it couldn't write one for, as one whose slug the panel's own routes
/// take, such as the notifications of `halogen:install --notifications`.
pub(crate) fn make_all(base: &Path, options: &Options) -> Result<Vec<Note>, String> {
    let models = without_resource(&Crate::read(base));
    if models.is_empty() {
        return Ok(vec![Note::Done("Every model has a resource already.".to_owned())]);
    }
    let mut notes = Vec::new();
    for model in models {
        if is_reserved(&model) {
            notes.push(Note::Warn(format!(
                "No resource for {model}: its slug `{}` is one of the panel's own paths.",
                slug(&model)
            )));
            continue;
        }
        match make(base, &model, options) {
            Ok(made) => notes.extend(made),
            Err(error) => notes.push(Note::Warn(format!("No resource for {model}: {error}"))),
        }
    }
    Ok(notes)
}

/// Writes `src/admin/resources/<plural>.rs` for `model` under the project at `base`, and registers it.
/// With `generate`, it also writes a relation manager for each of the model's `#[has_many]` and
/// `#[belongs_to_many]` relations, and `tests/<plural>_resource.rs`, the resource's smoke and snapshot
/// tests.
pub(crate) fn make(base: &Path, model: &str, options: &Options) -> Result<Vec<Note>, String> {
    let Options {
        generate,
        record_title_attribute,
        view,
        simple,
        force,
        path,
        tables,
    } = *options;
    let name = model.studly();
    let module = name.plural().snake();
    let resource = format!("{name}Resource");
    let project = Project { base };

    let krate = Crate::read(base);
    let found = model::find(base, &krate, &name, path)?;
    let parsed = &found.model;
    if let Some(title) = record_title_attribute
        && !parsed.fields.iter().any(|f| f.name == title && f.relation.is_none())
    {
        return Err(format!("{name} has no `{title}` column to label its records."));
    }
    let resource_file = format!("src/admin/resources/{module}.rs");
    let test_file = format!("tests/{module}_resource.rs");
    project.refuse_existing(&resource_file, force)?;
    if generate {
        project.refuse_existing(&test_file, force)?;
    }

    let mut notes = Vec::new();
    let (relations, managers) = match generate {
        true => (
            project.relations(&krate, parsed, &mut notes)?,
            project.managed_relations(&krate, parsed, force, &mut notes),
        ),
        false => (Vec::new(), Vec::new()),
    };
    let policy_module = project.policy(&krate, &found, view, &mut notes)?;

    let manager_names: Vec<String> = managers
        .iter()
        .map(|relation| RelationManager::name(relation))
        .collect();
    let code = Resource {
        model: parsed,
        module: &found.module,
        policy_module: &policy_module,
        generate,
        table: tables.and_then(|tables| tables.get(&parsed.name)),
        relations: &relations,
        record_title_attribute,
        simple,
        managers: &manager_names,
    }
    .render(&project.stub("resource.rs.stub"));
    project.write(&resource_file, &code)?;
    notes.push(Note::Done(format!("Created {resource_file}.")));
    if generate {
        for (field, why) in skipped(parsed) {
            notes.push(Note::Warn(format!("No form field for `{field}`: {why}.")));
        }
    }
    project.register(&module, &resource, &mut notes)?;
    let flags = Flags {
        generate: true,
        force,
        path: path.map(Path::to_path_buf),
        ..Flags::default()
    };
    for relation in &managers {
        notes.extend(make_relation_manager::make(base, &name, relation, &flags, tables)?);
    }
    if generate {
        project.test(&krate, &found, &test_file, &mut notes)?;
    }
    Ok(notes)
}

impl Project<'_> {
    /// The model's `#[belongs_to]` relations to models of the crate with a text column that labels
    /// their records, whose key a relationship select writes.
    pub(super) fn relations(
        &self,
        krate: &Crate,
        model: &Model,
        notes: &mut Vec<Note>,
    ) -> Result<Vec<Relation>, String> {
        let mut relations = Vec::new();
        for field in &model.fields {
            let Some(declared) = field.relation.as_ref().filter(|relation| relation.kind == "belongs_to") else {
                continue;
            };
            let Some(name) = declared.related.as_deref() else {
                continue;
            };
            let column = declared
                .foreign_key
                .clone()
                .unwrap_or_else(|| format!("{}_id", field.name));
            let has_column = model.fields.iter().any(|f| f.name == column && f.relation.is_none());
            if !has_column || !krate.find(name).is_some_and(|declared| declared.is_model) {
                continue;
            }
            let related = model::find(self.base, krate, name, None)?;
            let Some(title) = related.model.title_column() else {
                notes.push(Note::Warn(format!(
                    "No select for `{column}`: {name} has no text column to label its records."
                )));
                continue;
            };
            let title = title.to_owned();
            relations.push(Relation {
                name: field.name.clone(),
                column,
                model: name.to_owned(),
                module: related.module,
                title,
            });
        }
        Ok(relations)
    }

    /// The model's `#[has_many]` and `#[belongs_to_many]` relations to models of the crate, which a
    /// relation manager of the resource manages, other than those whose manager's file exists, unless
    /// `force` overwrites it.
    fn managed_relations(&self, krate: &Crate, model: &Model, force: bool, notes: &mut Vec<Note>) -> Vec<String> {
        let mut managed = Vec::new();
        for field in &model.fields {
            let Some(relation) = &field.relation else {
                continue;
            };
            let related = relation.related.as_deref().unwrap_or_default();
            if !matches!(relation.kind.as_str(), "has_many" | "belongs_to_many")
                || !krate.find(related).is_some_and(|declared| declared.is_model)
            {
                continue;
            }
            let file = format!("src/admin/relation_managers/{}.rs", field.name);
            if self.exists(&file) && !force {
                notes.push(Note::Warn(format!(
                    "No relation manager for `{}::{}`: {file} exists already.",
                    model.name, field.name
                )));
                continue;
            }
            managed.push(field.name.clone());
        }
        managed
    }

    /// Writes `file`, the smoke and snapshot tests of the model's resource, as a user whom the factory
    /// of the crate's `User` makes, and says which factories it still needs.
    fn test(&self, krate: &Crate, found: &Found, file: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        let model = &found.model.name;
        let user_module = krate.find("User").map_or("crate::models", |user| user.module.as_str());
        let mut uses: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        uses.entry(found.module.replacen("crate::", "app::", 1))
            .or_default()
            .insert(model);
        uses.entry(user_module.replacen("crate::", "app::", 1))
            .or_default()
            .insert("User");
        let resource = format!("{model}Resource");
        uses.entry("app::admin::resources".to_owned())
            .or_default()
            .insert(&resource);
        uses.entry("halogen::testing".to_owned())
            .or_default()
            .extend(["assert_resource_smoke", "assert_schema_snapshot"]);
        let mut lines: Vec<String> = uses
            .iter()
            .map(|(module, items)| {
                let items: Vec<&str> = items.iter().copied().collect();
                match items.as_slice() {
                    [one] => format!("use {module}::{one};"),
                    many => format!("use {module}::{{{}}};", many.join(", ")),
                }
            })
            .collect();
        lines.push("use laravel::testing::prelude::*;".to_owned());
        let records = model.plural().snake();
        let code = render(
            &self.stub("resource.test.rs.stub"),
            &[
                ("uses", &lines.join("\n")),
                ("resource", &resource),
                ("model", model),
                ("user", "User"),
                ("records", &records),
                ("words", &records.replace('_', " ")),
                ("slug", &records.replace('_', "-")),
            ],
        );
        self.write(file, &code)?;
        notes.push(Note::Done(format!(
            "Created {file}, whose first run writes the schema's snapshot for you to review and commit."
        )));
        for factory in ["User", model.as_str()].into_iter().collect::<BTreeSet<_>>() {
            if krate.find(&format!("{factory}Factory")).is_none() {
                notes.push(Note::Warn(format!(
                    "{file} creates its {factory} records with `{factory}::factory()`: give {factory} a factory before you run it."
                )));
            }
        }
        Ok(())
    }

    /// The module that exports the model's policy, and with `view`, says to add its `view` method when
    /// it has none. Without a policy, writes one that lets every panel user manage the records, since
    /// a resource can't exist without a policy, and warns that it does.
    fn policy(&self, krate: &Crate, found: &Found, view: bool, notes: &mut Vec<Note>) -> Result<String, String> {
        let model = &found.model.name;
        let policy = format!("{model}Policy");
        if let Some(declared) = krate.find(&policy) {
            if view && !self.read(&declared.file).unwrap_or_default().contains("fn view(") {
                notes.push(Note::Snippet(
                    format!("Add `view` to `{policy}`, which authorizes the View page"),
                    stub::view_method(model),
                ));
            }
            return Ok(declared.module.clone());
        }

        let snake = model.snake();
        let file = format!("src/policies/{snake}.rs");
        let user_module = krate.find("User").map_or("crate::models", |user| user.module.as_str());
        let code = stub::policy(&self.stub("policy.rs.stub"), model, &found.module, user_module, view);
        let policies = "crate::policies".to_owned();
        let Ok(mod_source) = self.read("src/policies/mod.rs") else {
            notes.push(Note::Snippet(
                format!("Create {file} and export `{policy}` from `crate::policies`"),
                code,
            ));
            return Ok(policies);
        };
        if self.exists(&file) {
            notes.push(Note::Snippet(format!("Add `{policy}` to {file}"), code));
            return Ok(policies);
        }
        self.write(&file, &code)?;
        self.write("src/policies/mod.rs", &edit::add_module(&mod_source, &snake, &policy))?;
        notes.push(Note::Warn(format!(
            "Created {file}, which lets every panel user view, create, edit and delete every {}: narrow it to \
             your rules before you deploy.",
            model.snake().replace('_', " ")
        )));
        Ok(policies)
    }

    /// Exports the resource from `src/admin/resources/mod.rs` and adds it to the panel.
    fn register(&self, module: &str, resource: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        let resources = "src/admin/resources/mod.rs";
        let source = self.read(resources).unwrap_or_default();
        self.write(resources, &edit::add_module(&source, module, resource))?;

        let panel = "src/admin/mod.rs";
        let call = format!(".resource::<resources::{resource}>()");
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

/// The model's columns that a generated form has no field for, each with why.
fn skipped(model: &Model) -> Vec<(&str, String)> {
    let by_hand = "Halogen can't edit its type yet, so add one by hand if you need it";
    model
        .fields
        .iter()
        .filter(|f| !f.hidden && f.relation.is_none() && !MANAGED.contains(&f.name.as_str()))
        .filter_map(|f| {
            let why = match (f.kind, &f.enumeration) {
                (Kind::Boolean, _) if f.nullable => by_hand.to_owned(),
                (Kind::Other, None) => by_hand.to_owned(),
                (Kind::OtherList, None) => format!(
                    "the generator writes no field for a list of `{}`, so add one by hand, such as a `Repeater` of its \
                     fields",
                    f.type_name
                ),
                (Kind::OtherList, Some(enumeration)) if !enumeration.has_options => format!(
                    "derive `HasOptions` on `{}`, whose options checkboxes or a multiple select show, then generate \
                     again",
                    enumeration.name
                ),
                (Kind::Document, _) if !PROSE.contains(&f.name.as_str()) => "the generator writes a rich editor only \
                                                                             for prose, such as a `description`, so \
                                                                             add the field that edits its JSON by hand"
                    .to_owned(),
                _ => return None,
            };
            Some((f.name.as_str(), why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A scratch project with the demo's layout.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-resource-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            // The modules that lead to the models, which the generators find them through.
            scratch.write("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n");
            scratch.write(
                "src/models/mod.rs",
                "mod post;\nmod tag;\nmod user;\n\npub use post::Post;\npub use tag::Tag;\npub use user::User;\n",
            );
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n}\n",
            );
            scratch.write(
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        .resource::<resources::UserResource>()\n}\n",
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

        fn exists(&self, file: &str) -> bool {
            self.0.join(file).exists()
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
        simple: false,
        force: false,
        path: None,
        tables: None,
    };
    const FORCE: Options = Options {
        generate: false,
        record_title_attribute: None,
        view: false,
        simple: false,
        force: true,
        path: None,
        tables: None,
    };

    const TAG: &str = "#[model]\npub struct Tag {\n    pub id: i64,\n    pub user_id: Option<i64>,\n    pub name: String,\n    \
                       pub rank: Json<i64>,\n\n    #[belongs_to]\n    pub user: BelongsTo<Option<User>>,\n}\n";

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
        assert_eq!(project.read("src/models/tag.rs"), TAG);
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
            "        .resource::<resources::UserResource>()\n        .resource::<resources::TagResource>()\n}"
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
        let test = project.read("tests/tags_resource.rs");
        assert!(
            test.contains("use app::admin::resources::TagResource;\nuse app::models::{Tag, User};\n"),
            "{test}"
        );
        assert!(
            test.contains(
                "assert_resource_smoke::<TagResource>(&app, &user, [], async || Tag::factory().create().await)"
            ),
            "{test}"
        );
        assert!(
            test.contains("assert_schema_snapshot::<TagResource>(&user, \"user\").await"),
            "{test}"
        );
        assert!(
            notes.contains(&Note::Warn(
                "tests/tags_resource.rs creates its Tag records with `Tag::factory()`: give Tag a factory before you run it."
                    .to_owned()
            ))
        );
    }

    #[test]
    fn never_overwrites_without_force() {
        let project = Scratch::new("force");
        project.write(
            "src/models/tag.rs",
            "#[model]\npub struct Tag {\n    pub id: i64,\n}\n\npub struct TagPolicy;\n",
        );
        project.write("src/models/mod.rs", "mod tag;\n\npub use tag::{Tag, TagPolicy};\n");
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
        assert!(error.starts_with("There's no `#[model] struct Tag`"), "{error}");
    }

    #[test]
    fn a_simple_resource_edits_its_records_in_modals() {
        let project = Scratch::new("simple");
        project.write("src/models/tag.rs", TAG);
        let options = Options {
            simple: true,
            ..Options::default()
        };

        make(&project.0, "Tag", &options).unwrap();
        assert!(project.read("src/admin/resources/tags.rs").contains(
            "#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::name, simple)]"
        ));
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
        assert!(
            project.read("src/admin/resources/tags.rs").contains(
                "#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::user_id)]"
            )
        );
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
    fn a_model_outside_the_module_tree_is_read_from_its_path() {
        let project = Scratch::new("path");
        project.write("src/domain/tag.rs", TAG);
        let error = make(&project.0, "Tag", &Options::default()).unwrap_err();
        assert!(error.contains("Pass its file with --path"), "{error}");

        let options = Options {
            path: Some(Path::new("src/domain/tag.rs")),
            ..Options::default()
        };
        make(&project.0, "Tag", &options).unwrap();
        let resource = project.read("src/admin/resources/tags.rs");
        assert!(resource.contains("use crate::domain::Tag;"), "{resource}");
        assert!(
            project
                .read("src/policies/tag.rs")
                .contains("use crate::domain::Tag;\nuse crate::models::User;")
        );
    }

    #[test]
    fn the_table_sizes_and_checks_the_fields_and_the_json_columns_are_named() {
        let project = Scratch::new("tables");
        project.write(
            "src/models/tag.rs",
            "#[derive(Clone, Copy, Serialize, Deserialize)]\npub enum Shade {\n    Light,\n    Dark,\n}\n\n#[model(table = \
             \"labels\")]\npub struct Tag {\n    pub id: i64,\n    pub name: String,\n    pub notes: Option<String>,\n    \
             pub shades: Json<Vec<Shade>>,\n    pub location: Option<Value>,\n    pub body: Option<Value>,\n}\n",
        );
        let table = Table {
            types: BTreeMap::from([
                ("id".to_owned(), "bigint".to_owned()),
                ("name".to_owned(), "character varying(60)".to_owned()),
                ("notes".to_owned(), "text".to_owned()),
            ]),
            unique: ["name".to_owned()].into(),
        };
        let tables = Tables::from([("Tag".to_owned(), table)]);
        let options = Options {
            tables: Some(&tables),
            ..GENERATE
        };

        let notes = make(&project.0, "Tag", &options).unwrap();
        let resource = project.read("src/admin/resources/tags.rs");
        for line in [
            "TextInput::new(Tag::name).required().max_length(60).unique(),",
            "Textarea::new(Tag::notes),",
            "RichEditor::new(Tag::body),",
            "TextColumn::new(Tag::name).sortable().searchable(),",
        ] {
            assert!(resource.contains(line), "{line} in {resource}");
        }
        assert!(!resource.contains("TextColumn::new(Tag::notes)"), "{resource}");
        for warning in [
            "No form field for `shades`: derive `HasOptions` on `Shade`, whose options checkboxes or a multiple select \
             show, then generate again.",
            "No form field for `location`: the generator writes a rich editor only for prose, such as a `description`, \
             so add the field that edits its JSON by hand.",
        ] {
            assert!(
                notes.contains(&Note::Warn(warning.to_owned())),
                "{warning} in {notes:?}"
            );
        }
    }

    #[test]
    fn all_scaffolds_each_model_without_a_resource_from_its_enums_and_relations() {
        let project = Scratch::new("all");
        project.write(
            "src/models/mod.rs",
            "mod database_notification;\nmod post;\nmod tag;\nmod user;\n\npub use \
             database_notification::DatabaseNotification;\npub use post::{Post, PostFactory, Stage};\npub use \
             tag::Tag;\npub use user::User;\n",
        );
        project.write(
            "src/models/database_notification.rs",
            "#[model]\npub struct DatabaseNotification {\n    pub id: String,\n}\n",
        );
        project.write(
            "src/models/post.rs",
            "#[derive(Clone, Copy, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]\npub enum Stage \
             {\n    Draft,\n    InReview,\n}\n\n#[model]\npub struct Post {\n    pub id: i64,\n    pub user_id: i64,\n    \
             pub title: String,\n    #[default]\n    pub stage: Stage,\n\n    #[belongs_to]\n    pub user: \
             BelongsTo<User>,\n    #[belongs_to_many]\n    pub tags: BelongsToMany<Tag>,\n}\n\npub struct PostFactory;\n",
        );
        project.write("src/models/tag.rs", TAG);
        project.write(
            "src/admin/resources/users.rs",
            "#[halogen::resource(model = User, policy = UserPolicy)]\nimpl halogen::ResourceHooks for UserResource {}\n",
        );

        let notes = make_all(&project.0, &GENERATE).unwrap();
        let posts = project.read("src/admin/resources/posts.rs");
        // As rustfmt wraps them, or not where it isn't installed.
        let unwrapped: String = posts.split_whitespace().collect();
        for line in [
            "Select::relationship(Post::user_id, User::name).label(\"User\").required(),",
            "Select::new(Post::stage).enum_options(),",
            "TextColumn::new(Post::stage).badge().labels(Stage::options()).sortable(),",
            "SelectFilter::new(Post::stage).options(Stage::options()),",
            "SelectFilter::relationship(Post::user, User::name).label(\"User\"),",
            "managers.add::<TagsRelationManager>()",
            "use crate::admin::relation_managers::TagsRelationManager;",
        ] {
            let line: String = line.split_whitespace().collect();
            assert!(unwrapped.contains(&line), "{line} in {posts}");
        }
        assert!(
            project.read("src/admin/relation_managers/tags.rs").contains(
                "#[halogen::relation_manager(relationship = Post::tags, record_title_attribute = Tag::name)]"
            )
        );
        assert!(project.exists("tests/posts_resource.rs") && project.exists("tests/tags_resource.rs"));
        assert!(!project.exists("tests/users_resource.rs"), "the users have a resource");
        assert!(
            notes.contains(&Note::Done("Created src/admin/resources/tags.rs.".to_owned())),
            "{notes:?}"
        );
        let reserved = Note::Warn(
            "No resource for DatabaseNotification: its slug `database-notifications` is one of the panel's own paths."
                .to_owned(),
        );
        assert!(notes.contains(&reserved), "{notes:?}");
        assert!(!project.exists("src/admin/resources/database_notifications.rs"));
        assert_eq!(make_all(&project.0, &GENERATE).unwrap(), [reserved]);
    }
}
