//! A script that takes a staff member off the drafts that they review. The Forge opens none of its staff's managers to
//! its API, so the resource is this test's.

use app::admin::relation_managers::ReviewsRelationManager;
use app::models::{Post, Role, User, UserPolicy};
use halogen::ai::Scope;
use halogen::api::ApiAccess;
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::broadcast;
use laravel::foundation::Providers;
use laravel::http::Method;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{draft, forge, staff};

#[halogen::resource(model = User, policy = UserPolicy, without_tenant_scope, user = User, slug = "reviewers")]
impl halogen::ResourceHooks for ReviewerResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ReviewsRelationManager>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().relation_manager::<ReviewsRelationManager>()
    }
}

fn with_reviewers() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<ReviewerResource>());
            providers.add(app::write::panel());
        })
        .create()
}

/// The reviews' rows release one draft at a time, and the API releases each of its keys as a row does.
#[laravel::test(app = with_reviewers)]
async fn the_drafts_that_a_script_releases_are_told_in_one_event(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let reviewer = staff(Role::Author).await?;
    let mut reviewed = Vec::new();
    for title in ["Rust 1.92 lands", "Go 1.27 lands"] {
        let mut post = draft(&editor, title).await?;
        post.update().reviewer_id(Some(reviewer.id)).await?;
        reviewed.push(post.id);
    }
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Write])
        .request(
            Method::DELETE,
            &format!("/reviewers/{}/relationships/reviewed_posts", reviewer.id),
        )
        .json(json!({ "keys": reviewed }))
        .await
        .assert_ok();

    for &draft in &reviewed {
        assert_eq!(Post::find_or_fail(draft).await?.reviewer_id, None);
    }
    let told = broadcasts.broadcast_named("RecordsChanged");
    let keys: Vec<_> = told.iter().map(|sent| sent.payload["keys"].clone()).collect();
    assert_eq!(keys, [json!(reviewed)]);
    Ok(())
}
