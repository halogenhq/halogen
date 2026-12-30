use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use laravel::console::{Choice, Console, command};
use laravel::str::Str;

use super::make_relation_manager::{self, LISTED};
use super::model::{self, Crate, Found, Kind, Model, PROSE, Table};
use super::project::{Flags, Note, PanelModule, Project, report};
use super::stub::Uses;
use super::stub::resource::{MANAGED, Relation, RelationManager, Resource, policy, view_method};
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
    /// The panel that the resource joins, by its ID type, such as `Write`: the resource goes in its
    /// module, `src/write/resources/`. The admin panel by default.
    #[arg(long, value_name = "PANEL")]
    panel: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> laravel::Result<u8> {
    let base = laravel::config().app.base_path.clone();
    let mut options = Options {
        record_title_attribute: record_title_attribute.as_deref(),
        view,
        simple,
        force: flags.force,
        path: flags.path.as_deref(),
        tables: None,
        is_open: false,
        panel: panel.as_deref(),
        adding: &[],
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
        let (mut tables, mut notes) = read_tables(&base, &models, None).await;
        let related: Vec<String> = managed_models(&base, &models, None)
            .into_iter()
            .filter(|related| !models.contains(related))
            .collect();
        let (related, related_notes) = read_tables(&base, &related, None).await;
        tables.extend(related);
        notes.extend(related_notes);
        options.tables = Some(&tables);
        if models.iter().any(|model| lacks_policy(&base, model)) {
            options.is_open = asks_who(console, "the records").await?;
        }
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
    let (mut tables, mut notes) = read_tables(&base, std::slice::from_ref(&model), options.path).await;
    let related: Vec<String> = managed_models(&base, std::slice::from_ref(&model), options.path)
        .into_iter()
        .filter(|related| related.studly() != model.studly())
        .collect();
    let (related, related_notes) = read_tables(&base, &related, None).await;
    tables.extend(related);
    notes.extend(related_notes);
    options.tables = Some(&tables);
    if lacks_policy(&base, &model) {
        let records = model.studly().plural().snake().replace('_', " ");
        options.is_open = asks_who(console, &records).await?;
    }
    let made = make(&base, &model, &options).map(|made| {
        notes.extend(made);
        notes
    });
    Ok(report(console, made))
}

/// Whether the command writes a policy for `model`, which the project at `base` has none of.
fn lacks_policy(base: &Path, model: &str) -> bool {
    let krate = Crate::read(base);
    let model = model.studly();
    krate.find(&format!("{model}Policy")).is_none() && !base.join(format!("src/policies/{}.rs", model.snake())).exists()
}

/// Whether the policy that the command writes lets every panel user manage `records`, rather than nobody, as it does
/// without an answer.
async fn asks_who(console: &mut Console, records: &str) -> laravel::Result<bool> {
    let open = console
        .choice(
            format!("Who may view, create, update and delete {records}?"),
            [
                Choice::new(false, "Nobody, until you write the policy"),
                Choice::new(true, "Everyone who may open the panel"),
            ],
        )
        .default(false)
        .await?;
    Ok(open)
}

/// The models' tables that the generators read, by model.
pub(crate) type Tables = BTreeMap<String, Table>;

/// Reads the table of each of `models` of the project at `base`, the one in `path` when it is
/// given: a column's length, its unique index and whether it holds long text, which the model's Rust
/// types don't say. A table that the database hasn't got, or
/// that it can't read, is a note, and its model's fields go without them.
pub(crate) async fn read_tables(base: &Path, models: &[String], path: Option<&Path>) -> (Tables, Vec<Note>) {
    let mut tables = Tables::new();
    let mut notes = Vec::new();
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

/// The models that the relation managers of `models` relate to, which the command writes beside
/// their resources, each once.
fn managed_models(base: &Path, models: &[String], path: Option<&Path>) -> BTreeSet<String> {
    let krate = Crate::read(base);
    models
        .iter()
        .filter_map(|name| model::find(base, &krate, &name.studly(), path).ok())
        .flat_map(|found| found.model.fields)
        .filter_map(|field| field.relation)
        .filter(|relation| LISTED.contains(&relation.kind.as_str()))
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
    /// Whether a policy that the command writes lets every panel user manage the records, rather than nobody.
    pub(crate) is_open: bool,
    /// The panel's ID type, such as `Write`, or else the admin panel.
    pub(crate) panel: Option<&'a str>,
    /// The models that get a resource beside this one.
    pub(crate) adding: &'a [String],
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
    let mut writable = Vec::new();
    for model in models {
        if is_reserved(&model) {
            notes.push(Note::Warn(format!(
                "No resource for {model}: its slug `{}` is one of the panel's own paths.",
                slug(&model)
            )));
            continue;
        }
        // Another resource names this one in a select, so a resource that can't be written is left out before.
        match target(base, &model, options) {
            Ok(_) => writable.push(model),
            Err(error) => notes.push(Note::Warn(format!("No resource for {model}: {error}"))),
        }
    }
    let options = Options {
        adding: &writable,
        ..*options
    };
    for model in &writable {
        notes.extend(make(base, model, &options)?);
    }
    Ok(notes)
}

/// The files of a generated resource and its test.
struct Target {
    found: Found,
    resource: String,
    test: String,
}

/// Where the resource of `model` goes, which has the column that `options` names and no file yet.
fn target(base: &Path, model: &str, options: &Options) -> Result<Target, String> {
    let name = model.studly();
    let module = name.plural().snake();
    let panel = PanelModule::of(options.panel);
    let found = model::find(base, &Crate::read(base), &name, options.path)?;
    if let Some(title) = options.record_title_attribute
        && !found
            .model
            .fields
            .iter()
            .any(|f| f.name == title && f.relation.is_none())
    {
        return Err(format!("{name} has no `{title}` column to label its records."));
    }
    let project = Project { base };
    let target = Target {
        found,
        resource: panel.file(&format!("resources/{module}.rs")),
        test: project.test_file(&panel, &module),
    };
    project.refuse_existing(&target.resource, options.force)?;
    project.refuse_existing(&target.test, options.force)?;
    Ok(target)
}

/// The policy of a generated resource: the module that exports it, and whether it refuses everyone until the application
/// has its rules.
struct Policy {
    module: String,
    is_closed: bool,
}

/// Writes `resources/<plural>.rs` of the panel's module for `model` under the project at `base`, and registers
/// it. It also writes a relation manager for each of the model's relations that list their records, and
/// `tests/<panel>/<plural>.rs`, the resource's smoke test, or for a panel beside the admin panel, a
/// test that lists a record.
pub(crate) fn make(base: &Path, model: &str, options: &Options) -> Result<Vec<Note>, String> {
    let Options {
        record_title_attribute,
        view,
        simple,
        force,
        path,
        tables,
        is_open,
        panel,
        adding,
    } = *options;
    let panel = PanelModule::of(panel);
    let name = model.studly();
    let module = name.plural().snake();
    let resource = format!("{name}Resource");
    let project = Project { base };

    let krate = Crate::read(base);
    let Target {
        found,
        resource: resource_file,
        test: test_file,
    } = target(base, model, options)?;
    let parsed = &found.model;
    let mut adding = adding.to_vec();
    adding.push(name.clone());

    let mut notes = Vec::new();
    let relations = project.relations(&krate, &panel, &adding, parsed, &mut notes)?;
    let managers = project.managed_relations(&krate, &panel, &adding, parsed, force, &mut notes);
    let policy = project.policy(&krate, &found, view, is_open, &mut notes)?;

    let manager_names: Vec<String> = managers
        .iter()
        .map(|relation| RelationManager::name(relation))
        .collect();
    let code = Resource {
        model: parsed,
        module: &found.module,
        policy_module: &policy.module,
        table: tables.and_then(|tables| tables.get(&parsed.name)),
        relations: &relations,
        record_title_attribute,
        simple,
        manager_module: &panel.path("relation_managers"),
        managers: &manager_names,
    }
    .render(&project);
    project.write(&resource_file, &code)?;
    notes.push(Note::Done(format!("Created {resource_file}.")));
    for (field, why) in skipped(parsed) {
        notes.push(Note::Warn(format!("No form field for `{field}`: {why}.")));
    }
    notes.extend(unlisted(&panel, &name, &relations, &[]));
    project.export(&panel.file("resources/mod.rs"), &module, &[&resource], &mut notes)?;
    let call = format!(".resource::<resources::{resource}>()");
    project.add_to_panel(
        &panel.file("mod.rs"),
        "resources",
        "resource",
        &resource,
        &call,
        &mut notes,
    )?;
    let flags = Flags {
        force,
        path: path.map(Path::to_path_buf),
        ..Flags::default()
    };
    for relation in &managers {
        notes.extend(make_relation_manager::make(
            base, &panel, &adding, &name, relation, &flags, tables,
        )?);
    }
    project.test(&krate, &panel, &found, &policy, &test_file, &mut notes)?;
    Ok(notes)
}

/// What the form of `model` takes as a key for want of the related model's resource in `panel`, other than the columns
/// that a relation has `filled`, and what offers the records.
pub(super) fn unlisted<'a>(
    panel: &'a PanelModule,
    model: &'a str,
    relations: &'a [Relation],
    filled: &'a [String],
) -> impl Iterator<Item = Note> + 'a {
    relations
        .iter()
        .filter(|relation| !relation.is_listed && !filled.contains(&relation.column))
        .map(move |relation| {
            Note::Warn(format!(
                "The panel has no resource of {}, so the form takes `{}` as it is typed. Run `{}`, then write `{}` in its \
                 place and `{}` among the filters.",
                relation.model,
                relation.column,
                panel.command(&format!("halogen-resource {}", relation.model)),
                relation.select(model),
                relation.filter(model),
            ))
        })
}

impl Project<'_> {
    /// The model's `#[belongs_to]` relations to models of the crate with a text column that labels
    /// their records, whose key a relationship select writes where `panel` has the related model's resource.
    pub(super) fn relations(
        &self,
        krate: &Crate,
        panel: &PanelModule,
        adding: &[String],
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
                is_listed: panel.has_resource(krate, adding, name),
            });
        }
        Ok(relations)
    }

    /// The model's relations to models of the crate that list their records, which a relation manager
    /// of the resource manages, other than those whose model `panel` has no resource of, and those whose manager's file
    /// exists, unless `force` overwrites it.
    fn managed_relations(
        &self,
        krate: &Crate,
        panel: &PanelModule,
        adding: &[String],
        model: &Model,
        force: bool,
        notes: &mut Vec<Note>,
    ) -> Vec<String> {
        let mut managed = Vec::new();
        for field in &model.fields {
            let Some(relation) = &field.relation else {
                continue;
            };
            let related = relation.related.as_deref().unwrap_or_default();
            if !LISTED.contains(&relation.kind.as_str())
                || !krate.find(related).is_some_and(|declared| declared.is_model)
            {
                continue;
            }
            if !panel.has_resource(krate, adding, related) {
                notes.push(Note::Warn(format!(
                    "No relation manager for `{}::{}`: the panel has no resource of {related}. Run `{}`, then `{}`.",
                    model.name,
                    field.name,
                    panel.command(&format!("halogen-resource {related}")),
                    panel.command(&format!("halogen-relation-manager {} {}", model.name, field.name)),
                )));
                continue;
            }
            let file = panel.file(&format!("relation_managers/{}.rs", field.name));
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

    /// Writes `file`, the smoke test of the model's resource, as a user whom the factory
    /// of the crate's `User` makes, and says which factories it still needs. That test runs in the admin
    /// panel, so a resource of another panel gets one that lists a record instead. It is ignored while the
    /// policy refuses everyone.
    fn test(
        &self,
        krate: &Crate,
        panel: &PanelModule,
        found: &Found,
        policy: &Policy,
        file: &str,
        notes: &mut Vec<Note>,
    ) -> Result<(), String> {
        let model = &found.model.name;
        let resource = format!("{model}Resource");
        let records = model.plural().snake();
        let mut uses = Uses::default();
        uses.add(&format!("app::{}::resources", panel.name), &resource);
        uses.add(&found.module.replacen("crate::", "app::", 1), model);
        uses.add(&krate.user_module().replacen("crate::", "app::", 1), "User");
        let stub = if let Some(id) = &panel.id {
            uses.add(&format!("app::{}", panel.name), id);
            uses.add("halogen::testing::prelude", "*");
            "resource.panel.test.rs.stub"
        } else {
            uses.add("halogen::testing", "assert_resource_smoke");
            "resource.test.rs.stub"
        };
        uses.add("laravel::testing::prelude", "*");
        let ignored = if policy.is_closed {
            format!("\n#[ignore = \"`{model}Policy` refuses everyone\"]")
        } else {
            String::new()
        };
        let code = self.render(
            stub,
            &[
                ("ignored", &ignored),
                ("uses", &uses.lines()),
                ("resource", &resource),
                ("model", model),
                ("user", "User"),
                ("records", &records),
                ("words", &records.replace('_', " ")),
                ("panel", panel.id.as_deref().unwrap_or("Admin")),
            ],
        );
        self.write(file, &code)?;
        notes.push(Note::Done(format!("Created {file}.")));
        self.declare_test(file, notes)?;
        if policy.is_closed {
            notes.push(Note::Warn(format!(
                "It is ignored while `{model}Policy` refuses everyone: write the policy, then remove \
                 `#[ignore]`."
            )));
        }
        self.check_factories(krate, file, BTreeSet::from(["User", model]), notes);
        Ok(())
    }

    /// The model's policy, and with `view`, says to add its `view` method when it has none. Without a policy, writes
    /// one, since a resource can't exist without it: one that lets every panel user manage the records when it
    /// `is_open`, and one that refuses everyone otherwise.
    fn policy(
        &self,
        krate: &Crate,
        found: &Found,
        view: bool,
        is_open: bool,
        notes: &mut Vec<Note>,
    ) -> Result<Policy, String> {
        let model = &found.model.name;
        let name = format!("{model}Policy");
        if let Some(declared) = krate.find(&name) {
            if view && !self.read(&declared.file).unwrap_or_default().contains("fn view(") {
                notes.push(Note::Snippet(
                    format!("Add `view` to `{name}`, which authorizes the View page"),
                    view_method(self, model, false),
                ));
            }
            return Ok(Policy {
                module: declared.module.clone(),
                is_closed: false,
            });
        }

        let snake = model.snake();
        let (file, policies) = (format!("src/policies/{snake}.rs"), "src/policies/mod.rs");
        let code = policy(self, model, &found.module, krate.user_module(), view, is_open);
        if !self.exists(policies) {
            notes.push(Note::Snippet(
                format!("Create {file} and export `{name}` from `crate::policies`"),
                code,
            ));
        } else if self.exists(&file) {
            notes.push(Note::Snippet(format!("Add `{name}` to {file}"), code));
        } else {
            self.write(&file, &code)?;
            self.export(policies, &snake, &[&name], notes)?;
            let records = snake.plural().replace('_', " ");
            notes.push(Note::Warn(if is_open {
                format!(
                    "Created {file}, which lets every panel user view, create, update and delete {records}: narrow it \
                     to your rules before you deploy."
                )
            } else {
                format!(
                    "Created {file}, which refuses everyone until you say who may view, create, update and delete \
                     {records}."
                )
            }));
        }
        Ok(Policy {
            module: "crate::policies".to_owned(),
            is_closed: !is_open,
        })
    }
}

/// The model's columns that a generated form has no field for, each with why.
fn skipped(model: &Model) -> Vec<(&str, String)> {
    let by_hand = "the generator writes no field for its type, so add one by hand if you need it";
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
    use super::*;
    use crate::console::project::PANEL;
    use crate::console::scratch::Scratch;

    /// The demo's layout, whose panel has the users' resource.
    fn blog() -> Scratch {
        Scratch::new(&[
            ("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n"),
            (
                "src/models/mod.rs",
                "mod post;\nmod tag;\nmod user;\n\npub use post::Post;\npub use tag::Tag;\npub use user::User;\n",
            ),
            (
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n}\n",
            ),
            (
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .resource::<resources::UserResource>()\n}\n",
            ),
            (
                "src/admin/resources/mod.rs",
                "mod users;\n\npub use users::UserResource;\n",
            ),
            (
                "src/admin/resources/users.rs",
                "#[halogen::resource(model = User, policy = UserPolicy)]\nimpl halogen::ResourceHooks for UserResource {}\n",
            ),
            ("src/policies/mod.rs", "mod admin;\n\npub use admin::AdminPolicy;\n"),
            ("src/policies/admin.rs", "pub struct AdminPolicy;\n"),
        ])
    }

    const FORCE: Options = Options {
        record_title_attribute: None,
        view: false,
        simple: false,
        force: true,
        path: None,
        tables: None,
        is_open: false,
        panel: None,
        adding: &[],
    };

    const TAG: &str = "#[model]\npub struct Tag {\n    pub id: i64,\n    pub user_id: Option<i64>,\n    pub name: String,\n    \
                       pub rank: Json<i64>,\n\n    #[belongs_to]\n    pub user: BelongsTo<Option<User>>,\n}\n";

    #[test]
    fn a_resource_joins_the_panel_that_it_names() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);
        project.write(
            "src/back_office/mod.rs",
            "use halogen::Panel;\n\npub struct BackOffice;\n\npub fn panel() -> Panel<User> {\n    \
             Panel::new(AdminPolicy::view_panel).id::<BackOffice>()\n}\n",
        );
        project.write("tests/admin/tags.rs", "// the admin panel's\n");
        let admin = project.read(PANEL);

        let options = Options {
            panel: Some("back-office"),
            ..Options::default()
        };
        make(&project.0, "Tag", &options).unwrap();

        assert!(project.exists("src/back_office/resources/tags.rs"));
        assert_eq!(
            project.read("src/back_office/resources/mod.rs"),
            "mod tags;\n\npub use tags::TagResource;\n"
        );
        let panel = project.read("src/back_office/mod.rs");
        assert!(panel.contains("pub mod resources;"), "{panel}");
        assert!(panel.contains(".resource::<resources::TagResource>()"), "{panel}");
        assert_eq!(project.read(PANEL), admin);
        let test = project.read("tests/back_office/tags.rs");
        assert!(
            test.contains("use app::back_office::BackOffice;\nuse app::back_office::resources::TagResource;\n"),
            "{test}"
        );
        assert!(
            test.contains(".panel::<BackOffice>()\n        .index::<TagResource>()"),
            "{test}"
        );
        assert!(
            test.contains("#[laravel::test]\n#[ignore = \"`TagPolicy` refuses everyone\"]\n"),
            "{test}"
        );
    }

    #[test]
    fn a_resource_keeps_its_relation_managers_in_its_panel() {
        let project = blog();
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub title: String,\n\n    #[has_many]\n    \
             pub tags: HasMany<Tag>,\n}\n",
        );
        project.write("src/models/tag.rs", TAG);
        project.write(
            "src/lib.rs",
            "pub mod admin;\npub mod models;\npub mod policies;\npub mod write;\n",
        );
        project.write("src/write/mod.rs", "use halogen::Panel;\n");

        let options = Options {
            panel: Some("Write"),
            ..Options::default()
        };
        let notes = make(&project.0, "Post", &options).unwrap();
        assert!(
            notes.contains(&Note::Warn(
                "No relation manager for `Post::tags`: the panel has no resource of Tag. Run `laravel make:halogen-resource \
                 Tag --panel Write`, then `laravel make:halogen-relation-manager Post tags --panel Write`."
                    .to_owned()
            )),
            "{notes:?}"
        );
        assert!(!project.exists("src/write/relation_managers/tags.rs"));

        let notes = make(&project.0, "Tag", &options).unwrap();
        assert!(
            notes.contains(&Note::Warn(
                "The panel has no resource of User, so the form takes `user_id` as it is typed. Run `laravel \
                 make:halogen-resource User --panel Write`, then write `Select::relationship(Tag::user_id, \
                 User::name).label(\"User\")` in its place and `SelectFilter::relationship(Tag::user, \
                 User::name).label(\"User\")` among the filters."
                    .to_owned()
            )),
            "{notes:?}"
        );
        let tags = project.read("src/write/resources/tags.rs");
        assert!(
            tags.contains("TextInput::new(Tag::user_id)")
                && tags.contains("TextColumn::relationship(Tag::user, User::name)"),
            "{tags}"
        );
        assert!(!tags.contains("Select"), "{tags}");

        make(&project.0, "Post", &Options { force: true, ..options }).unwrap();

        let posts = project.read("src/write/resources/posts.rs");
        assert!(
            posts.contains("use crate::write::relation_managers::TagsRelationManager;"),
            "{posts}"
        );
        assert!(project.exists("src/write/relation_managers/tags.rs"));
        assert!(!project.exists("src/admin/relation_managers/tags.rs"));
    }

    #[test]
    fn the_tests_of_a_panel_are_modules_of_one_program() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);
        let make = |model| make(&project.0, model, &FORCE).unwrap();
        let main = "tests/admin/main.rs";

        make("Tag");
        assert_eq!(project.read(main), "mod tags;\n");
        project.write(main, "mod support;\nmod tags;\n");
        make("User");
        make("Tag");
        assert_eq!(project.read(main), "mod support;\nmod tags;\nmod users;\n");

        project.write(main, "mod support\n");
        let notes = make("Tag");
        assert_eq!(project.read(main), "mod support\n");
        assert!(
            notes.contains(&Note::Snippet(
                format!("Declare the module in {main}"),
                "mod tags;".to_owned()
            )),
            "{notes:?}"
        );

        // Cargo refuses `tests/admin.rs` and `tests/admin/main.rs` together.
        project.write("tests/admin.rs", "");
        make("Tag");
        assert_eq!(project.read("tests/admin_panel/main.rs"), "mod tags;\n");
    }

    #[test]
    fn generates_and_registers_a_resource() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);

        let notes = make(&project.0, "Tag", &Options::default()).unwrap();

        let resource = project.read("src/admin/resources/tags.rs");
        assert!(
            resource.contains(
                "    record_title_attribute = Tag::name,\n    globally_searchable_attributes = [Tag::name]\n)]"
            )
        );
        assert!(resource.contains("use crate::policies::TagPolicy;"));
        assert!(resource.contains("Select::relationship(Tag::user_id, User::name)"));
        assert!(resource.contains("TextInput::new(Tag::name).required()"));
        assert_eq!(project.read("src/models/tag.rs"), TAG);
        let policy = project.read("src/policies/tag.rs");
        assert!(policy.contains("impl TagPolicy {"), "{policy}");
        assert_eq!(policy.matches("-> bool {\n        false\n").count(), 4, "{policy}");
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
                "Created src/policies/tag.rs, which refuses everyone until you say who may view, create, update and \
                 delete tags."
                    .to_owned()
            ))
        );
        assert!(notes.contains(&Note::Warn(
            "No form field for `rank`: the generator writes no field for its type, so add one by hand if you need it."
                .to_owned()
        )));
        let test = project.read("tests/admin/tags.rs");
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
            test.contains("#[laravel::test]\n#[ignore = \"`TagPolicy` refuses everyone\"]\n"),
            "{test}"
        );
        assert!(
            notes.contains(&Note::Warn(
                "tests/admin/tags.rs creates its Tag records with `Tag::factory()`: give Tag a factory before you run it."
                    .to_owned()
            ))
        );
    }

    #[test]
    fn a_policy_opens_to_every_panel_user_when_asked_to() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);
        assert!(lacks_policy(&project.0, "Tag"));
        let options = Options {
            view: true,
            is_open: true,
            ..Options::default()
        };

        let notes = make(&project.0, "Tag", &options).unwrap();

        assert!(!lacks_policy(&project.0, "Tag"));
        let policy = project.read("src/policies/tag.rs");
        assert_eq!(policy.matches("-> bool {\n        true\n").count(), 5, "{policy}");
        assert!(!project.read("tests/admin/tags.rs").contains("#[ignore"));
        assert!(notes.contains(&Note::Warn(
            "Created src/policies/tag.rs, which lets every panel user view, create, update and delete tags: narrow it \
             to your rules before you deploy."
                .to_owned()
        )));
    }

    #[test]
    fn never_overwrites_without_force() {
        let project = blog();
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
    fn a_project_without_a_panel_gets_the_command_that_creates_it() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);
        std::fs::remove_file(project.0.join(PANEL)).unwrap();

        let notes = make(&project.0, "Tag", &Options::default()).unwrap();
        assert!(
            notes.contains(&Note::Warn(
                "There's no src/admin/mod.rs: run `halogen:install` to create the panel.".to_owned()
            )),
            "{notes:?}"
        );
        assert!(
            notes.contains(&Note::Snippet(
                "Then declare the module in src/admin/mod.rs and add the resource to the panel".to_owned(),
                "pub mod resources;\n\n.resource::<resources::TagResource>()".to_owned()
            )),
            "{notes:?}"
        );
    }

    #[test]
    fn a_missing_model_is_an_error() {
        let project = blog();
        let error = make(&project.0, "Tag", &Options::default()).unwrap_err();
        assert!(error.starts_with("There's no `#[model] struct Tag`"), "{error}");
    }

    #[test]
    fn a_simple_resource_edits_its_records_in_modals() {
        let project = blog();
        project.write("src/models/tag.rs", TAG);
        let options = Options {
            simple: true,
            ..Options::default()
        };

        make(&project.0, "Tag", &options).unwrap();
        assert!(project.read("src/admin/resources/tags.rs").contains(
            "#[halogen::resource(\n    model = Tag,\n    policy = TagPolicy,\n    record_title_attribute = Tag::name,\n    \
             globally_searchable_attributes = [Tag::name],\n    simple\n)]"
        ));
    }

    #[test]
    fn a_view_page_and_title_of_its_own() {
        let project = blog();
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
        let project = blog();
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
        let project = blog();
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
            ..Table::default()
        };
        let tables = Tables::from([("Tag".to_owned(), table)]);
        let options = Options {
            tables: Some(&tables),
            ..Options::default()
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
        let project = blog();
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

        let notes = make_all(&project.0, &Options::default()).unwrap();
        let posts = project.read("src/admin/resources/posts.rs");
        // As rustfmt wraps them, or not where it isn't installed.
        let unwrapped: String = posts.split_whitespace().collect();
        for line in [
            "Select::relationship(Post::user_id, User::name).label(\"User\").required(),",
            "Select::new(Post::stage).enum_options(),",
            "TextColumn::new(Post::stage).badge().enum_labels().sortable(),",
            "SelectFilter::new(Post::stage).enum_options(),",
            "TextColumn::relationship(Post::user, User::name).label(\"User\"),",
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
        assert!(project.exists("tests/admin/posts.rs") && project.exists("tests/admin/tags.rs"));
        assert!(!project.exists("tests/admin/users.rs"), "the users have a resource");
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
        assert_eq!(make_all(&project.0, &Options::default()).unwrap(), [reserved]);
    }
}
