use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit::{self, RESOURCE_HOOKS};
use super::make_resource::{Tables, read_tables, unlisted};
use super::model::{self, Crate};
use super::project::{Edit, Flags, Note, PanelModule, Project, report};
use super::stub::resource::{RelationManager, relation_managers_method};

/// Create a relation manager of a model's relation, under its resource's edit page.
#[command("make:halogen-relation-manager")]
pub(super) async fn make_relation_manager(
    /// The model that owns the relation, such as `User`. A `--model` must name the same.
    #[arg(value_name = "MODEL")]
    owner: String,
    /// The relation, such as `posts`.
    relation: String,
    /// The panel whose resource gets the relation manager, by its ID type, such as `Write`. The admin panel by default.
    #[arg(long, value_name = "PANEL")]
    panel: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let owner = match flags.model_required(Some(&owner)) {
        Ok(owner) => owner,
        Err(error) => return report(console, Err(error)),
    };
    let related: Vec<String> = related_model(&base, &owner, &relation, flags.path.as_deref())
        .into_iter()
        .collect();
    let (tables, mut notes) = read_tables(&base, &related, None).await;
    let panel = PanelModule::of(panel.as_deref());
    let made = make(&base, &panel, &[], &owner, &relation, &flags, Some(&tables)).map(|made| {
        notes.extend(made);
        notes
    });
    report(console, made)
}

/// The relations whose records a manager lists: through a foreign key, a morph's type and key, another
/// model's records, or a join table.
pub(super) const LISTED: [&str; 6] = [
    "has_many",
    "has_many_through",
    "morph_many",
    "belongs_to_many",
    "morph_to_many",
    "morphed_by_many",
];

/// The relations that link their records through a join table, which a manager attaches and detaches.
const JOINED: [&str; 3] = ["belongs_to_many", "morph_to_many", "morphed_by_many"];

/// The model that `model`'s `relation` relates to, whose table sizes and checks the fields.
pub(crate) fn related_model(base: &Path, model: &str, relation: &str, path: Option<&Path>) -> Option<String> {
    let krate = Crate::read(base);
    let found = model::find(base, &krate, &model.studly(), path).ok()?;
    let relation = relation.snake();
    let field = found.model.fields.iter().find(|field| field.name == relation)?;
    field.relation.as_ref()?.related.clone()
}

/// Writes `relation_managers/<relation>.rs` of `panel` for `model`'s `relation` under the project at
/// `base`, and adds it to the model's resource. `tables` holds the related model's table that
/// [`read_tables`] read, which sizes and checks the generated fields. The panel gets a resource of each of `adding` too.
pub(crate) fn make(
    base: &Path,
    panel: &PanelModule,
    adding: &[String],
    model: &str,
    relation: &str,
    flags: &Flags,
    tables: Option<&Tables>,
) -> Result<Vec<Note>, String> {
    let owner = model.studly();
    let relation = relation.snake();
    let project = Project { base };

    let krate = Crate::read(base);
    let owner_found = model::find(base, &krate, &owner, flags.path.as_deref())?;
    let field = owner_found
        .model
        .fields
        .iter()
        .find(|field| field.name == relation)
        .ok_or_else(|| format!("`{owner}` has no field `{relation}`."))?;
    let declared = field
        .relation
        .as_ref()
        .filter(|declared| declared.kind == "has_one" || LISTED.contains(&declared.kind.as_str()))
        .ok_or_else(|| {
            format!(
                "`{owner}::{relation}` isn't a `#[has_many]`, `#[has_one]`, `#[has_many_through]`, `#[morph_many]`, \
                 `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` relation."
            )
        })?;
    let related_name = declared
        .related
        .clone()
        .ok_or_else(|| format!("Can't tell the model that `{owner}::{relation}` relates to."))?;

    if !panel.has_resource(&krate, adding, &related_name) {
        return Err(format!(
            "The panel has no resource of {related_name}, whose query scope and policy bound the manager's records: run \
             `{}` first.",
            panel.command(&format!("halogen-resource {related_name}"))
        ));
    }

    let manager = RelationManager::name(&relation);
    let file = panel.file(&format!("relation_managers/{relation}.rs"));
    project.refuse_existing(&file, flags.force)?;
    let related = model::find(base, &krate, &related_name, None)?;

    let mut notes = Vec::new();
    let relations = project.relations(&krate, panel, adding, &related.model, &mut notes)?;
    let many = JOINED.contains(&declared.kind.as_str());
    // The relation fills in what relates a record to the owner, so the form leaves it out.
    let filled: Vec<String> = match (declared.kind.as_str(), &declared.morph_to) {
        ("morph_many", Some(morph)) => vec![format!("{morph}_type"), format!("{morph}_id")],
        ("has_many" | "has_one", _) => vec![
            declared
                .foreign_key
                .clone()
                .unwrap_or_else(|| format!("{}_id", owner.snake())),
        ],
        _ => Vec::new(),
    };
    let code = RelationManager {
        owner: &owner,
        owner_module: &owner_found.module,
        related_module: &related.module,
        relation: &relation,
        related: &related.model,
        many,
        filled: &filled,
        relations: &relations,
        table: tables.and_then(|tables| tables.get(&related.model.name)),
    }
    .render(&project);
    project.write(&file, &code)?;
    notes.push(Note::Done(format!("Created {file}.")));
    notes.extend(unlisted(panel, &related.model.name, &relations, &filled));
    register(&project, panel, &owner, &relation, &manager, &mut notes)?;
    Ok(notes)
}

/// Exports the manager from `relation_managers/mod.rs` of `panel`, and adds it to the owner's
/// resource's `relation_managers`, or says how to.
fn register(
    project: &Project,
    panel: &PanelModule,
    owner: &str,
    relation: &str,
    manager: &str,
    notes: &mut Vec<Note>,
) -> Result<(), String> {
    project.export(&panel.file("relation_managers/mod.rs"), relation, &[manager], notes)?;
    project.declare(&panel.file("mod.rs"), "relation_managers", notes)?;

    let resource = format!("{owner}Resource");
    let file = panel.file(&format!("resources/{}.rs", owner.plural().snake()));
    match project.edit(&file, |source| add_manager(project, panel, source, &resource, manager))? {
        Edit::Written => notes.push(Note::Done(format!("Added {manager} to {resource} in {file}."))),
        Edit::Unchanged => {}
        Edit::Unplaced => notes.push(Note::Snippet(
            format!("Add the manager to `{resource}`'s `relation_managers` in {file}"),
            relation_managers_method(project, &[manager]),
        )),
    }
    Ok(())
}

/// Adds `manager` to the `fn relation_managers` of `resource`'s hooks, which it writes when they have
/// none, with the imports it needs.
fn add_manager(project: &Project, panel: &PanelModule, source: &str, resource: &str, manager: &str) -> Option<String> {
    let name = "relation_managers";
    let file = edit::parse(source)?;
    let hooks = edit::implementation(&file, RESOURCE_HOOKS, Some(resource))?;
    let edited = if edit::method(hooks, name).is_some() {
        edit::add_to_method(
            source,
            RESOURCE_HOOKS,
            Some(resource),
            name,
            &format!(".add::<{manager}>()"),
        )?
    } else {
        let method = relation_managers_method(project, &[manager]);
        let edited = edit::put_method(source, resource, name, &method)?;
        edit::add_uses(&edited, "halogen::relation_manager", &["RelationManagers"])?
    };
    if edited == source {
        return Some(edited);
    }
    edit::add_uses(&edited, &panel.path("relation_managers"), &[manager])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    /// The demo's layout: users with posts, and posts with tags.
    fn blog() -> Scratch {
        Scratch::new(&[
            ("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n"),
            (
                "src/models/mod.rs",
                "mod post;\nmod tag;\nmod user;\n\npub use post::Post;\npub use tag::Tag;\npub use user::User;\n",
            ),
            (
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n\n    #[has_many]\n    pub posts: \
                 HasMany<Post>,\n}\n",
            ),
            (
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub user_id: i64,\n    pub title: String,\n    \
                 #[default]\n    pub published: bool,\n\n    #[belongs_to_many]\n    pub tags: BelongsToMany<Tag>,\n}\n",
            ),
            (
                "src/models/tag.rs",
                "#[model]\npub struct Tag {\n    pub id: i64,\n    pub name: String,\n}\n",
            ),
            ("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n"),
            (
                "src/admin/resources/mod.rs",
                "mod issues;\nmod posts;\nmod tags;\nmod users;\n",
            ),
            (
                "src/admin/resources/issues.rs",
                "#[halogen::resource(model = Issue)]\nimpl halogen::ResourceHooks for IssueResource {}\n",
            ),
            (
                "src/admin/resources/posts.rs",
                "#[halogen::resource(model = Post)]\nimpl halogen::ResourceHooks for PostResource {}\n",
            ),
            (
                "src/admin/resources/tags.rs",
                "#[halogen::resource(model = Tag)]\nimpl halogen::ResourceHooks for TagResource {}\n",
            ),
            (
                "src/admin/resources/users.rs",
                "use halogen::form::Form;\nuse halogen::table::Table;\n\nuse crate::models::{User, UserPolicy};\n\n\
                 #[halogen::resource(model = User, policy = UserPolicy)]\nimpl halogen::ResourceHooks for UserResource \
                 {\n    fn form(form: Form<User>) -> Form<User> {\n        form\n    }\n\n    fn table(table: Table<User>) \
                 -> Table<User> {\n        table\n    }\n}\n",
            ),
        ])
    }

    #[test]
    fn generates_and_registers_a_manager_of_a_has_many_relation() {
        let project = blog();

        let notes = make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "User",
            "posts",
            &Flags::default(),
            None,
        )
        .unwrap();

        let manager = project.read("src/admin/relation_managers/posts.rs");
        assert!(
            manager.contains(
                "#[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]"
            ),
            "{manager}"
        );
        assert!(manager.contains("impl halogen::RelationManagerHooks for PostsRelationManager {"));
        assert!(manager.contains("TextInput::new(Post::title).required()"));
        assert!(
            !manager.contains("Post::user_id"),
            "the relation fills the owner's key in: {manager}"
        );
        assert!(!manager.contains("AttachAction"));
        assert_eq!(
            project.read("src/admin/relation_managers/mod.rs"),
            "mod posts;\n\npub use posts::PostsRelationManager;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod relation_managers;"));
        let resource = project.read("src/admin/resources/users.rs");
        assert!(
            resource.contains("use halogen::relation_manager::RelationManagers;"),
            "{resource}"
        );
        assert!(resource.contains("use crate::admin::relation_managers::PostsRelationManager;"));
        assert!(resource.contains("managers.add::<PostsRelationManager>()"));
        assert!(notes.contains(&Note::Done(
            "Added PostsRelationManager to UserResource in src/admin/resources/users.rs.".to_owned()
        )));

        // Making it again leaves the resource as it is.
        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "User",
            "posts",
            &Flags::forced(),
            None,
        )
        .unwrap();
        let again = project.read("src/admin/resources/users.rs");
        assert_eq!(again.matches("PostsRelationManager>()").count(), 1);
    }

    #[test]
    fn a_relation_whose_model_has_no_resource_in_the_panel_gets_the_command_that_writes_it() {
        let project = blog();

        let error = make(
            &project.0,
            &PanelModule::of(Some("Write")),
            &[],
            "User",
            "posts",
            &Flags::default(),
            None,
        )
        .unwrap_err();

        assert_eq!(
            error,
            "The panel has no resource of Post, whose query scope and policy bound the manager's records: run `laravel \
             make:halogen-resource Post --panel Write` first."
        );
        assert!(!project.exists("src/write/relation_managers/posts.rs"));
    }

    #[test]
    fn a_resource_that_lists_managers_gets_another_one() {
        let project = blog();
        project.write(
            "src/admin/resources/users.rs",
            "use halogen::relation_manager::RelationManagers;\n\nuse crate::admin::relation_managers::OrdersRelationManager;\n\n\
             impl halogen::ResourceHooks for UserResource {\n    fn relation_managers(managers: RelationManagers<Self>) -> \
             RelationManagers<Self> {\n        managers.add::<OrdersRelationManager>()\n    }\n}\n",
        );

        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "User",
            "posts",
            &Flags::default(),
            None,
        )
        .unwrap();

        let resource = project.read("src/admin/resources/users.rs");
        assert!(resource.contains(".add::<OrdersRelationManager>()"), "{resource}");
        assert!(resource.contains(".add::<PostsRelationManager>()"), "{resource}");
        assert!(resource.contains("use crate::admin::relation_managers::PostsRelationManager;"));
        assert_eq!(resource.matches("fn relation_managers(").count(), 1, "{resource}");
    }

    #[test]
    fn a_resource_whose_managers_the_command_cant_extend_gets_the_method_to_paste() {
        let project = blog();
        let source = "impl halogen::ResourceHooks for UserResource {\n    fn relation_managers(managers: \
                      RelationManagers<Self>) -> RelationManagers<Self> {\n        let managers = \
                      managers.add::<OrdersRelationManager>();\n        managers\n    }\n}\n";
        project.write("src/admin/resources/users.rs", source);

        let notes = make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "User",
            "posts",
            &Flags::default(),
            None,
        )
        .unwrap();

        assert_eq!(project.read("src/admin/resources/users.rs"), source);
        assert!(
            notes.iter().any(|note| matches!(
                note,
                Note::Snippet(title, code)
                    if title == "Add the manager to `UserResource`'s `relation_managers` in src/admin/resources/users.rs"
                        && code.contains("managers.add::<PostsRelationManager>()")
            )),
            "{notes:?}"
        );
    }

    #[test]
    fn a_belongs_to_many_manager_attaches_and_detaches() {
        let project = blog();

        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "Post",
            "tags",
            &Flags::default(),
            None,
        )
        .unwrap();

        let manager = project.read("src/admin/relation_managers/tags.rs");
        assert!(
            manager.contains(
                "#[halogen::relation_manager(relationship = Post::tags, record_title_attribute = Tag::name)]"
            )
        );
        assert!(manager.contains("actions.add::<CreateAction>().add::<AttachAction>()"));
        assert!(manager.contains("actions.add::<EditAction>().add::<DetachAction>()"));
        assert!(manager.contains("use crate::models::{Post, Tag};"));
    }

    /// The blog, whose posts lead issues by a morph, share labels with other records, and whose writers
    /// reach their posts' issues through them.
    fn newsletter() -> Scratch {
        let project = blog();
        project.write(
            "src/models/mod.rs",
            "mod issue;\nmod post;\nmod tag;\nmod user;\n\npub use issue::Issue;\npub use post::Post;\npub use \
             tag::Tag;\npub use user::User;\n",
        );
        project.write(
            "src/models/issue.rs",
            "#[model]\npub struct Issue {\n    pub id: i64,\n    pub subject: String,\n    pub lead_type: \
             Option<MorphType<Leadable>>,\n    pub lead_id: Option<i64>,\n\n    #[morph_to]\n    pub lead: \
             MorphTo<Option<Leadable>>,\n}\n",
        );
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub user_id: i64,\n    pub title: String,\n\n    \
             #[morph_many(Issue::lead)]\n    pub issues: MorphMany<Issue>,\n    \
             #[morph_to_many(Labelling::labelable)]\n    pub labels: MorphToMany<Tag, Labelling>,\n}\n",
        );
        project.write(
            "src/models/user.rs",
            "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n\n    #[has_many]\n    pub posts: \
             HasMany<Post>,\n    #[has_many_through(User::posts, Post::issues)]\n    pub issues: \
             HasManyThrough<Issue>,\n}\n",
        );
        project
    }

    #[test]
    fn a_morph_many_manager_leaves_the_morphs_type_and_key_to_the_relation() {
        let project = newsletter();

        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "Post",
            "issues",
            &Flags::default(),
            None,
        )
        .unwrap();

        let manager = project.read("src/admin/relation_managers/issues.rs");
        assert!(
            manager.contains(
                "#[halogen::relation_manager(relationship = Post::issues, record_title_attribute = Issue::subject)]"
            ),
            "{manager}"
        );
        assert!(
            manager.contains("TextInput::new(Issue::subject).required()"),
            "{manager}"
        );
        assert!(
            !manager.contains("Issue::lead_type") && !manager.contains("Issue::lead_id"),
            "the relation fills the morph in: {manager}"
        );
        assert!(!manager.contains("AttachAction"), "{manager}");
    }

    #[test]
    fn a_has_many_through_manager_keeps_the_header_that_creates_nothing() {
        let project = newsletter();

        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "User",
            "issues",
            &Flags::default(),
            None,
        )
        .unwrap();

        let manager = project.read("src/admin/relation_managers/issues.rs");
        assert!(manager.contains("relationship = User::issues"), "{manager}");
        assert!(!manager.contains("fn header_actions"), "{manager}");
    }

    #[test]
    fn a_morph_to_many_manager_attaches_and_detaches() {
        let project = newsletter();

        make(
            &project.0,
            &PanelModule::of(None),
            &[],
            "Post",
            "labels",
            &Flags::default(),
            None,
        )
        .unwrap();

        let manager = project.read("src/admin/relation_managers/labels.rs");
        assert!(
            manager.contains("relationship = Post::labels, record_title_attribute = Tag::name"),
            "{manager}"
        );
        assert!(
            manager.contains("actions.add::<CreateAction>().add::<AttachAction>()"),
            "{manager}"
        );
        assert!(
            manager.contains("actions.add::<EditAction>().add::<DetachAction>()"),
            "{manager}"
        );
    }

    #[test]
    fn a_field_that_isnt_a_managed_relation_is_an_error() {
        let project = blog();
        assert_eq!(
            make(
                &project.0,
                &PanelModule::of(None),
                &[],
                "User",
                "name",
                &Flags::default(),
                None
            )
            .unwrap_err(),
            "`User::name` isn't a `#[has_many]`, `#[has_one]`, `#[has_many_through]`, `#[morph_many]`, \
             `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` relation."
        );
        assert_eq!(
            make(
                &project.0,
                &PanelModule::of(None),
                &[],
                "User",
                "comments",
                &Flags::default(),
                None
            )
            .unwrap_err(),
            "`User` has no field `comments`."
        );
        project.write("src/admin/relation_managers/posts.rs", "// mine\n");
        assert_eq!(
            make(
                &project.0,
                &PanelModule::of(None),
                &[],
                "User",
                "posts",
                &Flags::default(),
                None
            )
            .unwrap_err(),
            "src/admin/relation_managers/posts.rs already exists. Pass --force to overwrite it."
        );
    }
}
