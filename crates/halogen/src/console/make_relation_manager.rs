use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_resource::{Note, Project, rustfmt};
use super::model::Model;
use super::stub::RelationManager;

/// Create a relation manager of a model's relation, under its resource's edit page.
#[command("make:halogen-relation-manager")]
pub async fn make_relation_manager(
    /// The model that owns the relation, such as `User`.
    model: String,
    /// The relation, such as `posts`.
    relation: String,
    /// Choose the form fields and table columns from the related model's fields.
    #[arg(long)]
    generate: bool,
    /// Overwrite the relation manager if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    match make(&base, &model, &relation, generate, force) {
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

/// The relations a manager manages: through a foreign key on the related records, or a join table.
const MANAGED: [&str; 3] = ["has_many", "has_one", "belongs_to_many"];

/// Writes `src/admin/relation_managers/<relation>.rs` for `model`'s `relation` under the project at
/// `base`, and adds it to the model's resource.
pub(crate) fn make(base: &Path, model: &str, relation: &str, generate: bool, force: bool) -> Result<Vec<Note>, String> {
    let owner = model.studly();
    let relation = relation.snake();
    let project = Project { base };

    let owner_file = format!("src/models/{}.rs", owner.snake());
    let owner_model =
        Model::parse(&project.read(&owner_file)?, &owner).map_err(|error| format!("{owner_file}: {error}"))?;
    let field = owner_model
        .fields
        .iter()
        .find(|field| field.name == relation)
        .ok_or_else(|| format!("`{owner}` has no field `{relation}`."))?;
    let declared = field
        .relation
        .as_ref()
        .filter(|declared| MANAGED.contains(&declared.kind.as_str()))
        .ok_or_else(|| {
            format!("`{owner}::{relation}` isn't a `#[has_many]`, `#[has_one]` or `#[belongs_to_many]` relation.")
        })?;
    let related_name = declared
        .related
        .clone()
        .ok_or_else(|| format!("Can't tell the model that `{owner}::{relation}` relates to."))?;

    let manager = RelationManager::name(&relation);
    let file = format!("src/admin/relation_managers/{relation}.rs");
    if project.path(&file).exists() && !force {
        return Err(format!("{file} already exists. Pass --force to overwrite it."));
    }
    let related_file = format!("src/models/{}.rs", related_name.snake());
    let related_source = project.read(&related_file)?;
    let related = Model::parse(&related_source, &related_name).map_err(|error| format!("{related_file}: {error}"))?;

    let mut notes = Vec::new();
    project.ensure_columns(&related_file, &related_source, &related, &mut notes)?;
    let relations = match generate {
        true => project.relations(&related, &mut notes)?,
        false => Vec::new(),
    };
    let many = declared.kind == "belongs_to_many";
    // The relation fills the foreign key in, so the form leaves it out.
    let foreign_key = (!many).then(|| {
        declared
            .foreign_key
            .clone()
            .unwrap_or_else(|| format!("{}_id", owner.snake()))
    });
    let code = RelationManager {
        owner: &owner,
        relation: &relation,
        related: &related,
        many,
        foreign_key: foreign_key.as_deref(),
        generate,
        relations: &relations,
    }
    .render();
    project.write(&file, &code)?;
    rustfmt(&project.path(&file));
    notes.push(Note::Done(format!("Created {file}.")));
    register(&project, &owner, &relation, &manager, &mut notes)?;
    Ok(notes)
}

/// Exports the manager from `src/admin/relation_managers/mod.rs`, and adds it to the owner's
/// resource's `relation_managers`, or says how to.
fn register(
    project: &Project,
    owner: &str,
    relation: &str,
    manager: &str,
    notes: &mut Vec<Note>,
) -> Result<(), String> {
    let managers = "src/admin/relation_managers/mod.rs";
    let source = project.read(managers).unwrap_or_default();
    project.write(managers, &edit::add_module(&source, relation, manager))?;
    if let Ok(source) = project.read("src/admin/mod.rs") {
        let declared = edit::add_public_module(&source, "relation_managers");
        if declared != source {
            project.write("src/admin/mod.rs", &declared)?;
        }
    }

    let resource = format!("{owner}Resource");
    let file = format!("src/admin/resources/{}.rs", owner.plural().snake());
    let call = format!(".add::<{manager}>()");
    let snippet = |notes: &mut Vec<Note>| {
        notes.push(Note::Snippet(
            format!("Add the manager to `{resource}`'s `relation_managers` in {file}"),
            format!(
                "fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {{\n    managers{call}\n}}"
            ),
        ));
    };
    let Ok(source) = project.read(&file) else {
        snippet(notes);
        return Ok(());
    };
    if source.contains(&call) {
        return Ok(());
    }
    match add_manager(&source, &resource, manager) {
        Some(edited) => {
            project.write(&file, &edited)?;
            rustfmt(&project.path(&file));
            notes.push(Note::Done(format!("Added {manager} to {resource} in {file}.")));
        }
        None => snippet(notes),
    }
    Ok(())
}

/// Adds `fn relation_managers` with `manager` to the `impl` of `resource`, with the `use` lines it
/// needs. None when the resource lists its managers already, or its `impl` isn't found.
fn add_manager(source: &str, resource: &str, manager: &str) -> Option<String> {
    if source.contains("fn relation_managers(") {
        return None;
    }
    let start = source.find(&format!("impl {resource} {{"))?;
    let open = start + source[start..].find('{')?;
    let close = edit::closing_brace(source, open)?;
    let function = format!(
        "\n    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {{\n        \
         managers.add::<{manager}>()\n    }}\n"
    );
    let body = source[..close].trim_end_matches(['\n', ' ']);
    let edited = format!("{body}\n{function}{}", &source[close..]);

    let mut lines: Vec<String> = edited.lines().map(str::to_owned).collect();
    let last_use = lines.iter().rposition(|line| line.starts_with("use "))?;
    lines.insert(last_use + 1, format!("use crate::admin::relation_managers::{manager};"));
    lines.insert(
        last_use + 1,
        "use halogen::relation_manager::RelationManagers;".to_owned(),
    );
    Some(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A scratch project with the demo's layout: users with posts, and posts with tags.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-relation-manager-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n    pub name: String,\n\n    #[has_many]\n    pub posts: \
                 HasMany<Post>,\n}\n\nhalogen::columns!(User);\n",
            );
            scratch.write(
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub user_id: i64,\n    pub title: String,\n    \
                 #[default]\n    pub published: bool,\n\n    #[belongs_to_many]\n    pub tags: BelongsToMany<Tag>,\n}\n",
            );
            scratch.write(
                "src/models/tag.rs",
                "#[model]\npub struct Tag {\n    pub id: i64,\n    pub name: String,\n}\n",
            );
            scratch.write("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n");
            scratch.write(
                "src/admin/resources/users.rs",
                "use halogen::form::Form;\nuse halogen::table::Table;\n\nuse crate::models::{User, UserPolicy};\n\n\
                 #[halogen::resource(model = User, policy = UserPolicy)]\nimpl UserResource {\n    fn form(form: \
                 Form<User>) -> Form<User> {\n        form\n    }\n\n    fn table(table: Table<User>) -> Table<User> \
                 {\n        table\n    }\n}\n",
            );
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

    #[test]
    fn generates_and_registers_a_manager_of_a_has_many_relation() {
        let project = Scratch::new("has-many");

        let notes = make(&project.0, "User", "posts", true, false).unwrap();

        let manager = project.read("src/admin/relation_managers/posts.rs");
        assert!(
            manager.contains(
                "#[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]"
            ),
            "{manager}"
        );
        assert!(manager.contains("impl PostsRelationManager {"));
        assert!(manager.contains("TextInput::new(Post::title).required()"));
        assert!(
            !manager.contains("Post::user_id"),
            "the relation fills the owner's key in: {manager}"
        );
        assert!(!manager.contains("AttachAction"));
        assert!(project.read("src/models/post.rs").contains("halogen::columns!(Post);"));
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
        make(&project.0, "User", "posts", true, true).unwrap();
        let again = project.read("src/admin/resources/users.rs");
        assert_eq!(again.matches("PostsRelationManager>()").count(), 1);
    }

    #[test]
    fn a_belongs_to_many_manager_attaches_and_detaches() {
        let project = Scratch::new("belongs-to-many");

        make(&project.0, "Post", "tags", true, false).unwrap();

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

    #[test]
    fn a_field_that_isnt_a_managed_relation_is_an_error() {
        let project = Scratch::new("errors");
        assert_eq!(
            make(&project.0, "User", "name", false, false).unwrap_err(),
            "`User::name` isn't a `#[has_many]`, `#[has_one]` or `#[belongs_to_many]` relation."
        );
        assert_eq!(
            make(&project.0, "User", "comments", false, false).unwrap_err(),
            "`User` has no field `comments`."
        );
        project.write("src/admin/relation_managers/posts.rs", "// mine\n");
        assert_eq!(
            make(&project.0, "User", "posts", false, false).unwrap_err(),
            "src/admin/relation_managers/posts.rs already exists. Pass --force to overwrite it."
        );
    }
}
