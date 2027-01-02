use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::model::{self, Crate, Declared};
use super::project::{Flags, Note, PANEL, PanelModule, Project, report};
use super::stub::Uses;

/// Create an action of a resource's rows, of its table's selection, or of a page's header, with its
/// test.
#[command("make:halogen-action")]
pub(super) async fn make_action(
    /// The action, such as `Publish`.
    name: String,
    /// The resource whose records the action runs on, such as `PostResource`, where the model has several.
    #[arg(long, conflicts_with = "page")]
    resource: Option<String>,
    /// Run the action on the records selected in the resource's table.
    #[arg(long, conflicts_with = "page")]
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
    let target = match page {
        Some(page) => Target::Page(page),
        None if bulk => Target::Bulk(resource),
        None => Target::Record(resource),
    };
    report(console, make(&base, &name, &target, input, &flags))
}

/// What runs an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// A row of the resource of `--model`, or of the one that this names, where the model has several.
    Record(Option<String>),
    /// The records selected in the table of the same resource.
    Bulk(Option<String>),
    /// The header of the page that this names.
    Page(String),
}

/// A type of the application, and the module that exports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Named {
    pub(super) name: String,
    pub(super) module: String,
}

impl Named {
    pub(super) fn new(krate: &Crate, name: &str, otherwise: &str) -> Self {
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

/// Writes `src/admin/actions/<name>.rs` and `tests/admin/<name>_action.rs` under the project at `base`, and
/// exports the action from the `actions` module of the panel.
pub(crate) fn make(base: &Path, name: &str, target: &Target, input: bool, flags: &Flags) -> Result<Vec<Note>, String> {
    let action = name.studly();
    let snake = action.snake();
    let project = Project { base };
    let file = format!("src/admin/actions/{snake}.rs");
    let test = project.test_file(&PanelModule::of(None), &format!("{snake}_action"));
    project.refuse_existing(&file, flags.force)?;
    project.refuse_existing(&test, flags.force)?;

    let krate = Crate::read(base);
    let names = match target {
        Target::Record(resource) | Target::Bulk(resource) => resource_names(base, &krate, resource.as_deref(), flags)?,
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

    let mut uses = Uses::default();
    // A page's action names its page, and a record's only the model.
    let page_owner = matches!(target, Target::Page(_)).then_some(owner);
    for named in [page_owner, model.as_ref(), policy.as_ref(), Some(user)]
        .into_iter()
        .flatten()
    {
        uses.add(&named.module, &named.name);
    }
    uses.add("halogen", "Action");
    if input || page_owner.is_some() {
        uses.add("halogen", "ActionDefinition");
    }
    uses.add("laravel::auth", "Access");
    match target {
        Target::Record(_) => uses.add("halogen", "ActionResult"),
        Target::Bulk(_) => uses.add("halogen", "BulkAction"),
        Target::Page(_) => {
            uses.add("halogen", "ActionResult");
            uses.add("halogen::action", "PageAction");
        }
    }
    match policy {
        Some(_) => uses.add("laravel::auth", "Ability"),
        None => uses.add("halogen::custom", "CustomPage"),
    }

    let subject = model.as_ref().map_or("()", |model| model.name.as_str());
    let mut input_type = "()".to_owned();
    let mut definition = format!("ActionDefinition<{subject}>");
    let mut test_input = "()".to_owned();
    let (mut input_struct, mut schema) = (String::new(), String::new());
    let mut exported = vec![action.as_str()];
    if input {
        input_type = format!("{action}Input");
        definition = format!("ActionDefinition<{subject}, {input_type}>");
        test_input = format!("{input_type} {{ note: None }}");
        input_struct = project.render("action.input.rs.stub", &[("input_type", &input_type)]) + "\n";
        schema = format!(".schema([Textarea::new({input_type}::note)])");
        exported.push(&input_type);
        uses.add("halogen", "Input");
        uses.add("halogen::form", "Textarea");
        uses.add("serde", "Deserialize");
        uses.add("serde", "Serialize");
    }

    let definition_method = if input {
        format!(
            "    fn definition(definition: {definition}) -> {definition} {{\n        definition{schema}\n    }}\n\n"
        )
    } else {
        String::new()
    };

    let record = model.as_ref().map(|model| model.name.snake()).unwrap_or_default();
    let words = record.replace('_', " ");
    let plural = words.plural();
    let page = match target {
        Target::Page(_) => owner.name.as_str(),
        _ => "",
    };
    let mut test_uses = Uses::default();
    for named in [Some(owner), model.as_ref(), Some(user)].into_iter().flatten() {
        test_uses.add(&named.module.replacen("crate::", "app::", 1), &named.name);
    }
    for item in &exported {
        test_uses.add("app::admin::actions", item);
    }
    if !matches!(target, Target::Bulk(_)) {
        test_uses.add("halogen", "Status");
    }
    test_uses.add("halogen::testing::prelude", "*");
    test_uses.add("laravel::testing::prelude", "*");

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
        ("definition_method", &definition_method),
        ("schema", &schema),
        ("test_input", &test_input),
    ];
    let (stub, test_stub) = match target {
        Target::Record(_) => ("action.rs.stub", "action.test.rs.stub"),
        Target::Bulk(_) => ("action.bulk.rs.stub", "action.bulk.test.rs.stub"),
        Target::Page(_) => ("action.page.rs.stub", "action.page.test.rs.stub"),
    };
    let code = project.render(stub, &[&values[..], &[("uses", &uses.lines())]].concat());
    project.write(&file, &code)?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];
    project.export("src/admin/actions/mod.rs", &snake, &exported, &mut notes)?;
    project.declare(PANEL, "actions", &mut notes)?;

    let code = project.render(test_stub, &[&values[..], &[("uses", &test_uses.lines())]].concat());
    project.write(&test, &code)?;
    notes.push(Note::Done(format!("Created {test}.")));
    project.declare_test(&test, &mut notes)?;
    let records = std::iter::once(user).chain(model).map(|named| named.name.as_str());
    project.check_factories(&krate, &test, records.collect(), &mut notes);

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

/// The names of an action of the records of `--model`, and the policy of their resource, which `resource` names where
/// the model has several.
fn resource_names(base: &Path, krate: &Crate, resource: Option<&str>, flags: &Flags) -> Result<Names, String> {
    let model = flags
        .model
        .as_deref()
        .ok_or("Name what the action runs on: --model, such as `Post`, or --page for a page's header.")?
        .studly();
    let (resource, declared) = PanelModule::of(None).resource_of(krate, &model, resource)?;
    let found = model::find(base, krate, &model, flags.path.as_deref())?;
    let policy = declared
        .argument("policy")
        .map_or_else(|| format!("{model}Policy"), str::to_owned);
    let policy = Named::new(krate, &policy, "crate::policies");
    Ok(Names {
        owner: Named {
            name: resource.to_owned(),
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
pub(super) fn user(krate: &Crate, declared: &Declared) -> Named {
    Named::new(krate, declared.argument("user").unwrap_or("User"), "crate::models")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    /// Posts with a resource and a policy, and a settings page.
    fn blog() -> Scratch {
        Scratch::new(&[
            ("rustfmt.toml", "max_width = 120\n"),
            ("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n"),
            ("src/admin/mod.rs", "pub mod pages;\npub mod resources;\n"),
            (
                "src/admin/resources/mod.rs",
                "mod posts;\n\npub use posts::PostResource;\n",
            ),
            (
                "src/admin/resources/posts.rs",
                "#[halogen::resource(model = Post, policy = PostPolicy)]\nimpl halogen::ResourceHooks for PostResource {}\n",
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
                "src/models/mod.rs",
                "mod post;\nmod user;\n\npub use post::Post;\npub use user::{User, UserFactory};\n",
            ),
            (
                "src/models/post.rs",
                "#[model]\npub struct Post {\n    pub id: i64,\n    pub title: String,\n}\n",
            ),
            (
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n}\n\n#[factory(User)]\npub struct UserFactory;\n",
            ),
            (
                "src/policies/mod.rs",
                "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n",
            ),
            ("src/policies/admin.rs", "pub struct AdminPolicy;\n"),
            ("src/policies/post.rs", "pub struct PostPolicy;\n"),
        ])
    }

    fn of(model: &str) -> Flags {
        Flags {
            model: Some(model.to_owned()),
            ..Flags::default()
        }
    }

    #[test]
    fn a_record_action_is_authorized_by_the_resources_policy_and_tested() {
        let project = blog();

        let notes = make(&project.0, "publish", &Target::Record(None), false, &of("Post")).unwrap();

        let action = project.read("src/admin/actions/publish.rs");
        assert!(
            action.starts_with(
                "use halogen::{Action, ActionResult};\nuse laravel::auth::{Ability, Access};\n\nuse crate::models::{Post, User};\nuse crate::policies::PostPolicy;\n"
            ),
            "{action}"
        );
        assert!(
            action.contains(
                "impl Action for Publish {\n    type Model = Post;\n    type User = User;\n    type Input = ();\n\n    \
                 async fn authorize("
            ),
            "{action}"
        );
        assert!(
            action.contains("Ability::check(PostPolicy::update, Some(user), post).await"),
            "{action}"
        );
        assert_eq!(
            project.read("src/admin/actions/mod.rs"),
            "mod publish;\n\npub use publish::Publish;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod actions;"));

        let test = project.read("tests/admin/publish_action.rs");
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
                "tests/admin/publish_action.rs creates its Post records with `Post::factory()`: give Post a factory before you run it."
                    .into()
            ))
        );
        assert!(notes.iter().any(
            |note| matches!(note, Note::Snippet(title, code) if title.contains("record_actions") && code.contains("actions.add::<Publish>()"))
        ));

        assert_eq!(
            make(&project.0, "Publish", &Target::Record(None), false, &of("Post")).unwrap_err(),
            "src/admin/actions/publish.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_bulk_action_with_an_input_asks_for_it() {
        let project = blog();

        make(&project.0, "PublishSelected", &Target::Bulk(None), true, &of("post")).unwrap();

        let action = project.read("src/admin/actions/publish_selected.rs");
        assert!(action.contains("use serde::{Deserialize, Serialize};"), "{action}");
        assert!(action.contains("use halogen::form::Textarea;"), "{action}");
        assert!(action.contains("#[derive(Input, Serialize, Deserialize)]\npub struct PublishSelectedInput {"));
        assert!(action.contains("impl BulkAction for PublishSelected {\n    type Model = Post;\n"));
        assert!(!action.contains("PostResource"), "{action}");
        assert!(
            action.contains(".schema([Textarea::new(PublishSelectedInput::note)])"),
            "{action}"
        );
        assert!(action.contains("_input: &PublishSelectedInput"), "{action}");
        assert_eq!(
            project.read("src/admin/actions/mod.rs"),
            "mod publish_selected;\n\npub use publish_selected::{PublishSelected, PublishSelectedInput};\n"
        );
        let test = project.read("tests/admin/publish_selected_action.rs");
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
        let project = blog();

        make(
            &project.0,
            "PurgeCache",
            &Target::Page("Settings".into()),
            false,
            &Flags::default(),
        )
        .unwrap();

        let action = project.read("src/admin/actions/purge_cache.rs");
        assert!(action.contains("use halogen::action::PageAction;"), "{action}");
        assert!(action.contains("use crate::admin::pages::SettingsPage;"), "{action}");
        assert!(action.contains("use crate::policies::AdminPolicy;"), "{action}");
        assert!(action.contains("impl PageAction<SettingsPage> for PurgeCache {"));
        assert!(action.contains("fn definition(definition: ActionDefinition<()>) -> ActionDefinition<()> {"));
        assert!(action.contains("Ability::check(AdminPolicy::view_settings, Some(user), ()).await"));
        let test = project.read("tests/admin/purge_cache_action.rs");
        assert!(
            test.contains(".call_page_action::<SettingsPage, PurgeCache>(())"),
            "{test}"
        );
        assert!(!test.contains("Policy"), "{test}");
    }

    #[test]
    fn a_custom_page_action_is_authorized_by_the_pages_own_authorize() {
        let project = blog();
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
            &Flags::default(),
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
        let test = project.read("tests/admin/share_calendar_action.rs");
        assert!(
            test.contains(".call_page_action::<CalendarPage, ShareCalendar>(ShareCalendarInput { note: None })"),
            "{test}"
        );
        assert!(test.contains(".page_url::<CalendarPage>()"), "{test}");

        assert_eq!(
            make(
                &project.0,
                "Nowhere",
                &Target::Page("Missing".into()),
                false,
                &Flags::default()
            )
            .unwrap_err(),
            "There's no `#[halogen::page] impl MissingPage` or `impl CustomPage for MissingPage` in the modules of \
             src/lib.rs."
        );
    }

    #[test]
    fn the_flags_are_checked() {
        let project = blog();
        let record = |resource: Option<&str>| Target::Record(resource.map(str::to_owned));
        let refused = |target: &Target, flags: &Flags| make(&project.0, "Archive", target, false, flags).unwrap_err();

        assert_eq!(
            refused(&record(Some("PostResource")), &of("Tag")),
            "PostResource is the resource of `Post`, not `Tag`."
        );
        assert_eq!(
            refused(&record(Some("PostArchive")), &of("Post")),
            "There's no `#[halogen::resource] impl PostArchiveResource` in the modules of src/lib.rs."
        );
        assert_eq!(
            refused(&Target::Page("Settings".into()), &of("Tag")),
            "`make:halogen-action --page` reads no model, so it takes no --model."
        );
        assert_eq!(
            refused(&record(None), &of("Tag")),
            "The panel has no resource of `Tag`: create it first, with `laravel make:halogen-resource Tag`, or name \
             another panel's with --resource."
        );
        assert_eq!(
            refused(&record(Some("PostResource")), &Flags::default()),
            "Name what the action runs on: --model, such as `Post`, or --page for a page's header."
        );
    }

    #[test]
    fn a_model_with_two_resources_needs_one_of_them() {
        let project = blog();
        project.write(
            "src/admin/resources/mod.rs",
            "mod drafts;\nmod posts;\n\npub use drafts::DraftResource;\npub use posts::PostResource;\n",
        );
        project.write(
            "src/admin/resources/drafts.rs",
            "#[halogen::resource(model = Post, policy = DraftPolicy)]\nimpl halogen::ResourceHooks for DraftResource {}\n",
        );

        assert_eq!(
            make(&project.0, "Publish", &Target::Record(None), false, &of("Post")).unwrap_err(),
            "`Post` has several resources: name one with --resource, DraftResource or PostResource."
        );
        make(
            &project.0,
            "Publish",
            &Target::Record(Some("draft".into())),
            false,
            &of("Post"),
        )
        .unwrap();

        let action = project.read("src/admin/actions/publish.rs");
        assert!(
            action.contains("Ability::check(DraftPolicy::update, Some(user), post).await"),
            "{action}"
        );
        let test = project.read("tests/admin/publish_action.rs");
        assert!(
            test.contains(".call_action::<DraftResource, Publish>(post.id, ())"),
            "{test}"
        );
    }
}
