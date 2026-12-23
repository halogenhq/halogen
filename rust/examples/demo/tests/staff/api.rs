//! A script that takes a staff member off the drafts that they review, or off a beat. The Forge opens none of its staff's
//! managers to its API, so the resource is this test's.

use app::admin::relation_managers::{BeatsRelationManager, ReviewsRelationManager};
use app::models::{Category, Post, Role, User, UserPolicy};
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
use serde_json::{Value, json};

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
        managers.add::<ReviewsRelationManager>().add::<BeatsRelationManager>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .relation_manager::<ReviewsRelationManager>()
            .relation_manager::<BeatsRelationManager>()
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

#[laravel::test(app = with_reviewers)]
async fn a_script_releases_a_draft_by_the_key_as_it_is_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let reviewer = staff(Role::Author).await?;
    let mut post = draft(&editor, "Rust 1.92 lands").await?;
    post.update().reviewer_id(Some(reviewer.id)).await?;

    let answer = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Write])
        .request(
            Method::DELETE,
            &format!("/reviewers/{}/relationships/reviewed_posts", reviewer.id),
        )
        .json(json!({ "keys": [format!("+{}", post.id), post.id.to_string()] }))
        .await;
    answer.assert_ok();

    let records = answer.json()["records"].clone();
    assert_eq!(records[0]["outcome"], "rejected", "{records}");
    assert_eq!(records[1]["outcome"], "succeeded", "{records}");
    Ok(())
}

/// The sections' own resource may keep their titles from the API.
#[laravel::test(app = with_reviewers)]
async fn a_script_that_takes_beats_away_reads_no_title_of_theirs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let correspondent = staff(Role::Author).await?;
    let section = Category::factory().recycle(&forge).create().await?;
    correspondent.categories().attach(&section).await?;

    let answer = app
        .halogen()
        .tenant(&forge)
        .api(&admin)
        .scopes([Scope::Read, Scope::Write])
        .request(
            Method::DELETE,
            &format!("/reviewers/{}/relationships/categories", correspondent.id),
        )
        .json(json!({ "keys": [section.slug] }))
        .await;
    answer.assert_ok();

    let records = answer.json()["records"].clone();
    assert_eq!(records[0]["outcome"], "succeeded", "{records}");
    assert_eq!(records[0]["title"], Value::Null, "{records}");
    Ok(())
}
