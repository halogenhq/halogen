//! Actions that race another write (P8): a run reads its record again, locked, inside its
//! transaction, and checks it again there, so that a change of author that commits between the
//! run's first check and its write leaves the post to its new author.
//!
//! A test runs on one connection, so the actions below stand in for the other writer: each check
//! hands the post over to the other user before it decides on the post as the run read it.

use app::models::{Post, PostPolicy, User};
use halogen::action::{Actions, BulkAction, BulkActions};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Resource};
use laravel::auth::Access;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Map;

#[halogen::resource(model = Post, policy = PostPolicy, user = User, slug = "contested-posts")]
impl ContestedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<PublishContested>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<PublishContestedSelected>()
    }
}

/// Hands `post` over to the other user when `user` still has it, as a concurrent "Change author"
/// would, then decides whether `user` may publish the post as the run read it.
async fn hand_over_and_authorize(user: &User, post: &Post) -> laravel::Result<Access> {
    let (user_id, post_id) = (user.id, post.id);
    db::query!(
        "UPDATE posts SET user_id = (SELECT id FROM users WHERE id <> {user_id} ORDER BY id LIMIT 1)
         WHERE id = {post_id} AND user_id = {user_id}"
    )
    .update()
    .await?;
    Ok(PostPolicy::publish(user, post))
}

#[derive(halogen::Action)]
pub struct PublishContested;

impl Action<ContestedPostResource> for PublishContested {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        hand_over_and_authorize(user, post).await
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().published(true).await?;
        Ok(ActionResult::default())
    }
}

#[derive(halogen::Action)]
pub struct PublishContestedSelected;

impl BulkAction<ContestedPostResource> for PublishContestedSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        hand_over_and_authorize(user, post).await
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update().published(true).await
    }
}

#[laravel::test]
async fn a_record_action_checks_the_record_again_once_it_holds_its_lock(_app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;

    let ran = ContestedPostResource::new()
        .run_action(&ann, &post.id.to_string(), "publish-contested", Map::new(), &[], true)
        .await;
    assert_eq!(ran.err().map(|error| error.status().as_u16()), Some(403));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.user_id, post.published), (bob.id, false));
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_skips_a_record_that_no_longer_allows_it_once_locked(_app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;

    let outcome = ContestedPostResource::new()
        .run_bulk_action(
            &ann,
            "publish-contested-selected",
            &[post.id.to_string()],
            Map::new(),
            &[],
            true,
        )
        .await?;
    assert_eq!((outcome.total, outcome.succeeded, outcome.failed), (1, 0, 0));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.user_id, post.published), (bob.id, false));
    Ok(())
}
