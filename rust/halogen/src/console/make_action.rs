use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::model::{self, Crate, Declared};
use super::project::{Flags, Note, Project, report};
use super::stubs::render;

/// Create an action of a resource's rows, of its table's selection, or of a page's header, with its
/// test.
#[command("make:halogen-action")]
pub(super) async fn make_action(
    /// The action, such as `Publish`.
    name: String,
    /// The resource whose rows, or with `--bulk`, whose selected records the action runs on, such as
    /// `PostResource`.
    #[arg(long, conflicts_with = "page")]
    resource: Option<String>,
    /// Run the action on the records selected in the resource's table.
    #[arg(long, requires = "resource")]
    bulk: bool,
    /// The page whose header runs the action, a schema page or a custom page, such as `SettingsPage`.
    #[arg(long)]
    page: Option<String>,
    /// Give the action an input, which its modal asks for before it runs.
    #[arg(long)]
    input: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let target = match (resource, page) {
        (Some(resource), _) if bulk => Ok(Target::Bulk(resource)),
        (Some(resource), _) => Ok(Target::Record(resource)),
        (None, Some(page)) => Ok(Target::Page(page)),
        (None, None) => Err("Name what runs the action: --resource, or --page for a page's header.".to_owned()),
    };
    let made = target.and_then(|target| make(&base, &name, &target, input, &flags));
    report(console, made)
}

/// What runs an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// A row of the resource that this names.
    Record(String),
    /// The records selected in the table of the resource that this names.
    Bulk(String),
    /// The header of the page that this names.
    Page(String),
}

/// A type of the application, and the module that exports it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Named {
    name: String,
    module: String,
}

impl Named {
    fn new(krate: &Crate, name: &str, otherwise: &str) -> Self {
        let module = krate.find(name).map_or(otherwise, |declared| declared.module.as_str());
        Self {
            name: name.to_owned(),
            module: module.to_owned(),
        }
    }
}

/// What the action's code names.
struct Names {
    /// The resource or the page.
    owner: Named,
    /// The model, for a resource's action.
    model: Option<Named>,
    /// The policy whose method authorizes the action, which a custom page's action leaves to the page.
    policy: Option<Named>,
    /// The policy's method that authorizes the action, such as `PostPolicy::update`.
    ability: String,
    user: Named,
}

/// Writes `src/admin/actions/<name>.rs` and `tests/<name>_action.rs` under the project at `base`, and
/// exports the action from the `actions` module of the panel.
pub(crate) fn make(base: &Path, name: &str, target: &Target, input: bool, flags: &Flags) -> Result<Vec<Note>, String> {
    if flags.generate {
        return Err(
            "An action's modal asks for its input, not a model's columns: `make:halogen-action` takes \
                    no --generate."
                .to_owned(),
        );
    }
    let action = name.studly();
    let snake = action.snake();
    let project = Project { base };
    let file = format!("src/admin/actions/{snake}.rs");
    let test = format!("tests/{snake}_action.rs");
    project.refuse_existing(&file, flags.force)?;
    project.refuse_existing(&test, flags.force)?;

    let krate = Crate::read(base);
    let names = match target {
        Target::Record(resource) | Target::Bulk(resource) => resource_names(base, &krate, resource, flags)?,
        Target::Page(page) => {
            flags.without_model("make:halogen-action --page")?;
            page_names(&krate, page)?
        }
    };
    let Names {
        owner,
        model,
        policy,
        ability,
        user,
    } = &names;
    // A schema page's action checks the page's policy method, and a custom page's the page's `authorize`.
    let authorize = match policy {
        Some(_) => format!("Ability::check({ability}, Some(user), ()).await"),
        None => format!("{}::authorize(user).await", owner.name),
    };

    let input_type = match input {
        true => format!("{action}Input"),
        false => "()".to_owned(),
    };
    let subject = model.as_ref().map_or("()", |model| model.name.as_str());
    let definition = match input {
        true => format!("ActionDefinition<{subject}, {input_type}>"),
        false => format!("ActionDefinition<{subject}>"),
    };
    let (input_struct, schema) = match input {
        true => (
            format!(
                "#[derive(Input, Serialize, Deserialize)]\npub struct {input_type} {{\n    /// What the action's modal \
                 asks for.\n    pub note: Option<String>,\n}}\n\n"
            ),
            format!(".schema((Textarea::new({input_type}::note),))"),
        ),
        false => (String::new(), String::new()),
    };

    let mut uses = BTreeMap::new();
    for named in [Some(owner), model.as_ref(), policy.as_ref(), Some(user)]
        .into_iter()
        .flatten()
    {
        add(&mut uses, &named.module, &named.name);
    }
    let mut halogen = vec!["Action", "ActionDefinition"];
    match target {
        Target::Record(_) => halogen.push("ActionResult"),
        Target::Bulk(_) => halogen.push("BulkAction"),
        Target::Page(_) => {
            halogen.push("ActionResult");
            add(&mut uses, "halogen::action", "PageAction");
        }
    }
    if input {
        halogen.push("Input");
        add(&mut uses, "halogen::form", "Textarea");
        add(&mut uses, "serde", "Deserialize");
        add(&mut uses, "serde", "Serialize");
    }
    for item in halogen {
        add(&mut uses, "halogen", item);
    }
    match policy {
        Some(_) => add(&mut uses, "laravel::auth", "Ability"),
        None => add(&mut uses, "halogen::custom", "CustomPage"),
    }
    add(&mut uses, "laravel::auth", "Access");

    let record = model.as_ref().map(|model| model.name.snake()).unwrap_or_default();
    let words = record.replace('_', " ");
    let plural = words.plural();
    let page = match target {
        Target::Page(_) => owner.name.as_str(),
        _ => "",
    };
    let test_input = match input {
        true => format!("{input_type} {{ note: None }}"),
        false => "()".to_owned(),
    };
    let exported: Vec<&str> = std::iter::once(action.as_str())
        .chain(input.then_some(input_type.as_str()))
        .collect();
    let mut test_uses = BTreeMap::new();
    for named in [Some(owner), model.as_ref(), Some(user)].into_iter().flatten() {
        add(
            &mut test_uses,
            &named.module.replacen("crate::", "app::", 1),
            &named.name,
        );
    }
    for item in &exported {
        add(&mut test_uses, "app::admin::actions", item);
    }
    if !matches!(target, Target::Bulk(_)) {
        add(&mut test_uses, "halogen", "Status");
    }
    add(&mut test_uses, "halogen::testing::prelude", "*");
    add(&mut test_uses, "laravel::testing::prelude", "*");

    let values = [
        ("action", action.as_str()),
        ("resource", &owner.name),
        ("page", page),
        ("model", subject),
        ("user", &user.name),
        ("ability", ability),
        ("authorize", &authorize),
        ("record", &record),
        ("records", &record.plural()),
        ("words", &words),
        ("plural", &plural),
        ("snake", &snake),
        ("input", &input_struct),
        ("input_type", &input_type),
        ("definition", &definition),
        ("schema", &schema),
        ("test_input", &test_input),
    ];
    let (stub, test_stub) = match target {
        Target::Record(_) => ("action.rs.stub", "action.test.rs.stub"),
        Target::Bulk(_) => ("action.bulk.rs.stub", "action.bulk.test.rs.stub"),
        Target::Page(_) => ("action.page.rs.stub", "action.page.test.rs.stub"),
    };
    let (uses, test_uses) = (uses_lines(&uses), uses_lines(&test_uses));
    let code = render(&project.stub(stub), &[&values[..], &[("uses", &uses)]].concat());
    project.write(&file, &code)?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];

    let actions = "src/admin/actions/mod.rs";
    let source = project.read(actions).unwrap_or_default();
    let items = match exported.as_slice() {
        [one] => (*one).to_owned(),
        many => format!("{{{}}}", many.join(", ")),
    };
    project.write(actions, &edit::add_module(&source, &snake, &items))?;
    let admin = "src/admin/mod.rs";
    if let Ok(source) = project.read(admin) {
        let declared = edit::add_public_module(&source, "actions");
        if declared != source {
            project.write(admin, &declared)?;
        }
    }

    let test_code = render(
        &project.stub(test_stub),
        &[&values[..], &[("uses", &test_uses)]].concat(),
    );
    project.write(&test, &test_code)?;
    notes.push(Note::Done(format!("Created {test}.")));
    for factory in [Some(user), model.as_ref()]
        .into_iter()
        .flatten()
        .map(|named| named.name.as_str())
    {
        if krate.find(&format!("{factory}Factory")).is_none() {
            notes.push(Note::Warn(format!(
                "{test} creates its {factory} records with `{factory}::factory()`: give {factory} a factory before you run it."
            )));
        }
    }

    let (method, list) = match target {
        Target::Record(_) => ("record_actions", "Actions"),
        Target::Bulk(_) => ("toolbar_actions", "BulkActions"),
        Target::Page(_) => ("header_actions", "PageActions"),
    };
    notes.push(Note::Snippet(
        format!(
            "Add it to `fn {method}` of {}, with `crate::admin::actions::{action}` in scope",
            owner.name
        ),
        format!("fn {method}(actions: {list}<Self>) -> {list}<Self> {{\n    actions.add::<{action}>()\n}}"),
    ));
    Ok(notes)
}

/// The names of an action of `resource`: its model and policy, from its `#[halogen::resource(..)]`.
fn resource_names(base: &Path, krate: &Crate, resource: &str, flags: &Flags) -> Result<Names, String> {
    let resource = match resource.studly() {
        studly if studly.ends_with("Resource") => studly,
        studly => format!("{}Resource", studly.singular()),
    };
    let declared = krate
        .find(&resource)
        .filter(|declared| declared.arguments.contains_key("model"));
    let declared = declared
        .ok_or_else(|| format!("There's no `#[halogen::resource] impl {resource}` in the modules of src/lib.rs."))?;
    let model = declared.argument("model").unwrap_or_default().to_owned();
    if let Some(named) = flags.model_or(None)?
        && named.studly() != model
    {
        return Err(format!("{resource} is the resource of `{model}`, not `{named}`."));
    }
    let found = model::find(base, krate, &model, flags.path.as_deref())?;
    let policy = declared
        .argument("policy")
        .map_or_else(|| format!("{model}Policy"), str::to_owned);
    let policy = Named::new(krate, &policy, "crate::policies");
    Ok(Names {
        owner: Named {
            name: resource,
            module: declared.module.clone(),
        },
        model: Some(Named {
            name: model,
            module: found.module,
        }),
        ability: format!("{}::update", policy.name),
        policy: Some(policy),
        user: user(krate, declared),
    })
}

/// The names of an action in the header of `page`: the policy method of its `#[halogen::page(..)]`,
/// or a custom page's own `authorize`.
fn page_names(krate: &Crate, page: &str) -> Result<Names, String> {
    let page = match page.studly() {
        studly if studly.ends_with("Page") => studly,
        studly => format!("{studly}Page"),
    };
    let declared = krate
        .find(&page)
        .filter(|declared| declared.arguments.contains_key("policy") || declared.argument("impl") == Some("CustomPage"))
        .ok_or_else(|| {
            format!("There's no `#[halogen::page] impl {page}` or `impl CustomPage for {page}` in the modules of src/lib.rs.")
        })?;
    let owner = Named {
        name: page.clone(),
        module: declared.module.clone(),
    };
    if !declared.arguments.contains_key("policy") {
        return Ok(Names {
            owner,
            model: None,
            policy: None,
            ability: String::new(),
            user: user(krate, declared),
        });
    }
    // `AdminPolicy::view_panel`, or a longer path to the policy's type.
    let path: Vec<&str> = declared.arguments["policy"].split("::").collect();
    let [.., policy, method] = path.as_slice() else {
        return Err(format!(
            "{page}'s policy isn't a policy's method, such as `AdminPolicy::view_panel`."
        ));
    };
    Ok(Names {
        owner,
        model: None,
        ability: format!("{policy}::{method}"),
        policy: Some(Named::new(krate, policy, "crate::policies")),
        user: user(krate, declared),
    })
}

/// The panel's user, which the resource's or page's `user` argument names, or else `crate::models::User`.
fn user(krate: &Crate, declared: &Declared) -> Named {
    Named::new(krate, declared.argument("user").unwrap_or("User"), "crate::models")
}

fn add(uses: &mut BTreeMap<String, BTreeSet<String>>, module: &str, item: &str) {
    uses.entry(module.to_owned()).or_default().insert(item.to_owned());
}

/// The `use` lines of `uses`: other crates' first, then the application's.
fn uses_lines(uses: &BTreeMap<String, BTreeSet<String>>) -> String {
    let line = |(module, items): (&String, &BTreeSet<String>)| {
        let items: Vec<&str> = items.iter().map(String::as_str).collect();
        match items.as_slice() {
            [one] => format!("use {module}::{one};\n"),
            many => format!("use {module}::{{{}}};\n", many.join(", ")),
        }
    };
    let (own, others): (Vec<_>, Vec<_>) = uses.iter().partition(|(module, _)| module.starts_with("crate::"));
    let others: String = others.into_iter().map(line).collect();
    let own: String = own.into_iter().map(line).collect();
    format!("{others}\n{own}").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-action-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write("rustfmt.toml", "max_width = 120\n");
            scratch.write("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n");
            scratch.write("src/admin/mod.rs", "pub mod pages;\npub mod resources;\n");
            scratch.write(
                "src/admin/resources/mod.rs",
                "mod posts;\n\npub use posts::PostResource;\n",
            );
            scratch.write(
                "src/admin/resources/posts.rs",
                "#[halogen::resource(model = Post, policy = PostPolicy)]\nimpl halogen::ResourceHooks for PostResource {}\n",
            );
            scratch.write(
                "src/admin/pages/mod.rs",
                "mod settings;\n\npub use settings::SettingsPage;\n",
            );
            scratch.write(
                "src/admin/pages/settings.rs",
                "#[halogen::page(policy = AdminPolicy::view_settings)]\nimpl halogen::Page for SettingsPage {}\n",
            );
            scratch.write(
                "src/models/mod.rs",
                "mod post;\nmod user;\n\npub use post::Post;\npub use user::{User, UserFactory};\n",
            );
            scratch.write(
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub title: String,\n}\n",
            );
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n}\n\n#[factory(User)]\npub struct UserFactory;\n",
            );
            scratch.write(
                "src/policies/mod.rs",
                "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n",
            );
            scratch.write("src/policies/admin.rs", "pub struct AdminPolicy;\n");
            scratch.write("src/policies/post.rs", "pub struct PostPolicy;\n");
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

    fn flags() -> Flags {
        Flags::default()
    }

    #[test]
    fn a_record_action_is_authorized_by_the_resources_policy_and_tested() {
        let project = Scratch::new("record");

        let notes = make(
            &project.0,
            "publish",
            &Target::Record("PostResource".into()),
            false,
            &flags(),
        )
        .unwrap();

        let action = project.read("src/admin/actions/publish.rs");
        assert!(
            action.starts_with(
                "use halogen::{Action, ActionDefinition, ActionResult};\nuse \
                 laravel::auth::{Ability, Access};\n\nuse crate::admin::resources::PostResource;\nuse \
                 crate::models::{Post, User};\nuse crate::policies::PostPolicy;\n"
            ),
            "{action}"
        );
        assert!(action.contains("impl Action<PostResource> for Publish {"), "{action}");
        assert!(action.contains("fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {"));
        assert!(
            action.contains("Ability::check(PostPolicy::update, Some(user), post).await"),
            "{action}"
        );
        assert_eq!(
            project.read("src/admin/actions/mod.rs"),
            "mod publish;\n\npub use publish::Publish;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod actions;"));

        let test = project.read("tests/publish_action.rs");
        assert!(
            test.contains(
                "use app::admin::actions::Publish;\nuse app::admin::resources::PostResource;\nuse \
                 app::models::{Post, User};\nuse halogen::Status;\nuse halogen::testing::prelude::*;\nuse \
                 laravel::testing::prelude::*;\n"
            ),
            "{test}"
        );
        assert!(
            test.contains(".call_action::<PostResource, Publish>(post.id, ())"),
            "{test}"
        );
        assert!(
            notes.contains(&Note::Warn(
                "tests/publish_action.rs creates its Post records with `Post::factory()`: give Post a factory before you run it."
                    .into()
            ))
        );
        assert!(notes.iter().any(
            |note| matches!(note, Note::Snippet(title, code) if title.contains("record_actions") && code.contains("actions.add::<Publish>()"))
        ));

        assert_eq!(
            make(
                &project.0,
                "Publish",
                &Target::Record("PostResource".into()),
                false,
                &flags()
            )
            .unwrap_err(),
            "src/admin/actions/publish.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_bulk_action_with_an_input_asks_for_it() {
        let project = Scratch::new("bulk");

        make(
            &project.0,
            "PublishSelected",
            &Target::Bulk("post".into()),
            true,
            &flags(),
        )
        .unwrap();

        let action = project.read("src/admin/actions/publish_selected.rs");
        assert!(action.contains("use serde::{Deserialize, Serialize};"), "{action}");
        assert!(action.contains("use halogen::form::Textarea;"), "{action}");
        assert!(action.contains("#[derive(Input, Serialize, Deserialize)]\npub struct PublishSelectedInput {"));
        assert!(action.contains("impl BulkAction<PostResource> for PublishSelected {"));
        assert!(
            action.contains(".schema((Textarea::new(PublishSelectedInput::note),))"),
            "{action}"
        );
        assert!(action.contains("_input: &PublishSelectedInput"), "{action}");
        assert_eq!(
            project.read("src/admin/actions/mod.rs"),
            "mod publish_selected;\n\npub use publish_selected::{PublishSelected, PublishSelectedInput};\n"
        );
        let test = project.read("tests/publish_selected_action.rs");
        assert!(
            test.contains("use app::admin::actions::{PublishSelected, PublishSelectedInput};"),
            "{test}"
        );
        assert!(test.contains("PublishSelectedInput { note: None }"), "{test}");
        assert!(test.contains(".assert_redirect_back();"), "{test}");
        assert!(!test.contains("Status"), "{test}");
    }

    #[test]
    fn a_page_action_is_authorized_by_the_pages_policy() {
        let project = Scratch::new("page");

        make(
            &project.0,
            "PurgeCache",
            &Target::Page("Settings".into()),
            false,
            &flags(),
        )
        .unwrap();

        let action = project.read("src/admin/actions/purge_cache.rs");
        assert!(action.contains("use halogen::action::PageAction;"), "{action}");
        assert!(action.contains("use crate::admin::pages::SettingsPage;"), "{action}");
        assert!(action.contains("use crate::policies::AdminPolicy;"), "{action}");
        assert!(action.contains("impl PageAction<SettingsPage> for PurgeCache {"));
        assert!(action.contains("fn definition(definition: ActionDefinition<()>) -> ActionDefinition<()> {"));
        assert!(action.contains("Ability::check(AdminPolicy::view_settings, Some(user), ()).await"));
        let test = project.read("tests/purge_cache_action.rs");
        assert!(
            test.contains(".call_page_action::<SettingsPage, PurgeCache>(())"),
            "{test}"
        );
        assert!(!test.contains("Policy"), "{test}");
    }

    #[test]
    fn a_custom_page_action_is_authorized_by_the_pages_own_authorize() {
        let project = Scratch::new("custom-page");
        project.write(
            "src/admin/pages/mod.rs",
            "mod calendar;\nmod settings;\n\npub use calendar::CalendarPage;\npub use settings::SettingsPage;\n",
        );
        project.write(
            "src/admin/pages/calendar.rs",
            "pub struct CalendarPage;\n\nimpl PanelPage for CalendarPage {\n    type User = crate::models::User;\n}\n\n\
             impl CustomPage for CalendarPage {}\n",
        );

        make(
            &project.0,
            "ShareCalendar",
            &Target::Page("CalendarPage".into()),
            true,
            &flags(),
        )
        .unwrap();

        let action = project.read("src/admin/actions/share_calendar.rs");
        assert!(
            action.starts_with(
                "use halogen::action::PageAction;\nuse halogen::custom::CustomPage;\nuse halogen::form::Textarea;\n\
                 use halogen::{Action, ActionDefinition, ActionResult, Input};\nuse laravel::auth::Access;\n"
            ),
            "{action}"
        );
        assert!(action.contains("use crate::admin::pages::CalendarPage;"), "{action}");
        assert!(
            action.contains("impl PageAction<CalendarPage> for ShareCalendar {"),
            "{action}"
        );
        assert!(
            action.contains("        CalendarPage::authorize(user).await\n"),
            "{action}"
        );
        assert!(!action.contains("Policy"), "{action}");
        let test = project.read("tests/share_calendar_action.rs");
        assert!(
            test.contains(".call_page_action::<CalendarPage, ShareCalendar>(ShareCalendarInput { note: None })"),
            "{test}"
        );
        assert!(test.contains(".page_url::<CalendarPage>()"), "{test}");

        assert_eq!(
            make(&project.0, "Nowhere", &Target::Page("Missing".into()), false, &flags()).unwrap_err(),
            "There's no `#[halogen::page] impl MissingPage` or `impl CustomPage for MissingPage` in the modules of \
             src/lib.rs."
        );
    }

    #[test]
    fn the_flags_are_checked() {
        let project = Scratch::new("flags");
        let record = Target::Record("PostResource".into());

        let error = make(&project.0, "Publish", &record, false, &Flags::with(true, false)).unwrap_err();
        assert!(error.contains("takes no --generate"), "{error}");
        let tag = Flags {
            model: Some("Tag".into()),
            ..Flags::default()
        };
        assert_eq!(
            make(&project.0, "Publish", &record, false, &tag).unwrap_err(),
            "PostResource is the resource of `Post`, not `Tag`."
        );
        assert_eq!(
            make(&project.0, "Purge", &Target::Page("Settings".into()), false, &tag).unwrap_err(),
            "`make:halogen-action --page` reads no model, so it takes no --model."
        );
        assert_eq!(
            make(&project.0, "Archive", &Target::Record("Tag".into()), false, &flags()).unwrap_err(),
            "There's no `#[halogen::resource] impl TagResource` in the modules of src/lib.rs."
        );
    }
}
