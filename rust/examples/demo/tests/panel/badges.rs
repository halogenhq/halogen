//! The counts that load after a page: one that fails is reported and left out, and the page and the others show. The
//! Forge's own counts don't fail, so the resources are this test's.

use std::io;

use app::models::{Category, CategoryPolicy, Post, User};
use halogen::action::{Actions, ResourceUrlAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Tab, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Badge, ResourceHooks};
use laravel::db::QueryError;
use laravel::foundation::Providers;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::boot_check::{Dispatch, DispatchPolicy};
use crate::support::{Masthead, forge};

fn counting(name: &'static str) -> ResourceUrlAction<CountedSectionResource> {
    ResourceUrlAction::new(name).url_with(|_: &User| Ok("/admin".to_owned()))
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "counted-sections")]
impl ResourceHooks for CountedSectionResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions
            .add_resource_url(
                counting("Down")
                    .count_badge_with(|_: User| async { Err(io::Error::other("the count is down").into()) }),
            )
            .add_resource_url(counting("Up").count_badge_with(|_: User| async { Ok(Some(Badge::new(3))) }))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<CountedPostsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Category::posts, user = User)]
impl halogen::RelationManagerHooks for CountedPostsRelationManager {
    async fn badge(_owner: &Category) -> laravel::Result<Option<Badge>> {
        Err(io::Error::other("the count is down").into())
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

// The posts have no column for the correspondent, so a tab that asks for it can't count.
#[halogen::resource(model = Dispatch, policy = DispatchPolicy, without_tenant_scope, user = User, slug = "counted-dispatches")]
impl ResourceHooks for CountedDispatchResource {
    fn form(form: Form<Dispatch>) -> Form<Dispatch> {
        form.components((TextInput::new(Dispatch::title).required(),))
    }

    fn table(table: Table<Dispatch>) -> Table<Dispatch> {
        table.columns((TextColumn::new(Dispatch::title),)).tabs([
            Tab::new("all").badge_count(),
            Tab::new("ours").filter(Dispatch::correspondent_id, 1).badge_count(),
        ])
    }
}

fn with_counts() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<CountedSectionResource>()
                    .resource::<CountedDispatchResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

async fn load(app: &Application, user: &User, (url, component, prop): (&str, &str, &str)) -> (TestResponse, Value) {
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(user).await;
    let loaded = app
        .get(url)
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &dashboard.assert_halogen().page().version)
        .header("X-Inertia-Partial-Component", component)
        .header("X-Inertia-Partial-Data", prop)
        .acting_as_past_challenge(user)
        .await;
    let value = loaded.assert_ok().assert_halogen_partial_reload().prop(prop).cloned();
    (loaded, value.expect("the prop loads"))
}

#[laravel::test(app = with_counts)]
async fn a_count_that_fails_is_reported_and_left_out(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let section = Category::factory().recycle(&forge().await?).create().await?;

    let list = (
        "/admin/forge/counted-sections",
        "Halogen/Resources/Index",
        "actionBadges",
    );
    let (response, badges) = load(&app, &masthead.admin, list).await;
    response.assert_reported::<io::Error>();
    assert_eq!(badges, json!({ "up": { "label": "3" } }));

    let edit = format!("/admin/forge/counted-sections/{}/edit", section.slug);
    let page = (edit.as_str(), "Halogen/Resources/Edit", "relationManagerBadges");
    let (response, badges) = load(&app, &masthead.admin, page).await;
    response.assert_reported::<io::Error>();
    assert_eq!(badges, json!({}));

    let list = (
        "/admin/forge/counted-dispatches",
        "Halogen/Resources/Index",
        "tabCounts",
    );
    let (response, counts) = load(&app, &masthead.admin, list).await;
    response.assert_reported::<QueryError>();
    assert_eq!(counts, Value::Null);
    Ok(())
}
