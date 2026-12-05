use halogen::{Action, ActionDefinition, BulkAction, Icon, Skip};
use laravel::auth::Access;
use laravel::time::Timestamp;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes the selected posts at once, at most ten times a minute. A post that is already
/// published, or that the user may not publish, is skipped, and so is one that its review hasn't
/// made ready, which the toast counts: "3 skipped: not ready".
#[derive(Action)]
pub struct PublishSelected;

impl BulkAction<PostResource> for PublishSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
            .icon(Icon::Send)
            .requires_confirmation()
            .modal_description("Readers see the selected posts that are ready at once.")
            .deselect_records_after_completion()
            .rate_limit(10)
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        if post.stage != Stage::Ready {
            return Err(Skip("not ready".into()).into());
        }
        post.update().published(true).published_at(Timestamp::now()).await
    }
}
