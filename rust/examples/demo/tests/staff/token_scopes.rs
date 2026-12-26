//! The scopes that a new token is offered to a user who may change records and create none, which no role of The Forge
//! is. A corrections panel of this test's own lets a writer correct and retract their own posts, and create none.

use app::models::{AccessToken, Post, Publication, Role, User};
use halogen::action::Actions;
use halogen::api::{Api, ApiAccess};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Panel, PanelId, any_user};
use halogen_react::React;
use laravel::auth::Access;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, draft, forge, staff};

pub struct CorrectionPolicy;

impl CorrectionPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(user: &User, post: &Post) -> bool {
        post.user_id == user.id
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        false
    }
}

/// Takes a post off the website while its writer corrects it.
#[derive(Action)]
pub struct Retract;

impl Action for Retract {
    type Model = Post;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition.label("Retract")
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(Access::from(post.user_id == user.id && post.published))
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().published(false).await?;
        Ok(ActionResult::success("Retracted."))
    }
}

#[halogen::resource(
    model = Post,
    policy = CorrectionPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    user = User,
    slug = "corrections",
    without_version_check
)]
impl halogen::ResourceHooks for CorrectionResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Retract>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().update().action::<Retract>()
    }
}

pub struct Corrections;

impl PanelId for Corrections {
    const ID: &'static str = "corrections";
}

fn with_corrections() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Corrections>()
                    .path("/corrections")
                    .renderer::<React>()
                    .tenant::<Publication>()
                    .resource::<CorrectionResource>()
                    .access_tokens::<AccessToken>()
                    .api(Api::new()),
            );
        })
        .create()
}

async fn ask(app: &Application, user: &User, scopes: &[&str]) -> TestResponse {
    app.post("/corrections/forge/access-tokens")
        .acting_as(user)
        .with_password_confirmed(user)
        .json(json!({ "name": "Script", "scopes": scopes, "resources": [], "expiresInDays": 30 }))
        .await
}

#[track_caller]
fn assert_refused(response: &TestResponse) {
    response.assert_status(422);
    assert!(response.json()["errors"]["scopes"].is_array(), "{}", response.text());
}

#[laravel::test(app = with_corrections)]
async fn a_writer_who_creates_nothing_is_offered_what_the_policy_allows_on_a_record(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, colleague) = (staff(Role::Author).await?, staff(Role::Author).await?);
    let theirs = draft(&colleague, "A colleague's post").await?;

    assert_refused(&ask(&app, &writer, &["read", "write"]).await);
    ask(&app, &writer, &["read"]).await.assert_ok();

    let own = draft(&writer, "Ownership in practice").await?;
    // The policy lets nobody delete, and `authorize` refuses to retract a draft.
    assert_refused(&ask(&app, &writer, &["read", "write", "delete"]).await);
    assert_refused(&ask(&app, &writer, &["read", "write", "actions"]).await);
    let created = ask(&app, &writer, &["read", "write"]).await;
    created.assert_ok();
    let token = created.json()["plainText"].as_str().expect("the token").to_owned();

    let api = app
        .halogen()
        .panel::<Corrections>()
        .tenant(&forge)
        .api(&writer)
        .token(token);
    let title = || json!({ "title": "Corrected" });
    api.patch::<CorrectionResource>(own.id, title()).await.assert_ok();
    assert_eq!(Post::find_or_fail(own.id).await?.title, "Corrected");
    api.patch::<CorrectionResource>(theirs.id, title())
        .await
        .assert_status(403);
    assert_eq!(Post::find_or_fail(theirs.id).await?.title, "A colleague's post");
    api.post::<CorrectionResource>(title()).await.assert_status(403);

    let mut own = Post::find_or_fail(own.id).await?;
    own.update().published(true).await?;
    ask(&app, &writer, &["read", "write", "actions"]).await.assert_ok();
    Ok(())
}

#[laravel::test(app = with_corrections)]
async fn a_record_of_any_title_that_the_writer_works_for_offers_the_scope(app: Application) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let writer = staff(Role::Author).await?;
    create!(Post::factory() { user: &writer, title: "From The Anvil" })
        .recycle(&anvil)
        .await?;

    // Another title's record offers nothing to someone who doesn't work for it.
    assert_refused(&ask(&app, &writer, &["read", "write"]).await);

    anvil.users().attach(&writer).await?;
    ask(&app, &writer, &["read", "write"]).await.assert_ok();
    Ok(())
}
