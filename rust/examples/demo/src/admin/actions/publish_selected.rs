use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, BulkAction, Skip};
use laravel::auth::Access;
use laravel::rate_limit::Limit;
use laravel::time::Timestamp;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes the selected posts at once, at most ten times a minute, as the editor saw them in the
/// list: the toast names the posts that it published, rejected and failed on. A post that is
/// already published, or that the user may not publish, is rejected, and so is one that its review
/// hasn't made ready ("Draft skipped: not ready.") and one that its writer changed since the editor
/// selected it ("changed since you selected it"). Each row carries its version, so the action runs
/// on the rows that the editor chose, never on every post that the search matches.
#[derive(Action)]
pub struct PublishSelected;

impl BulkAction<PostResource> for PublishSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
            .label(Newsroom::PublishSelected)
            .requires_confirmation()
            .modal_description(Newsroom::PublishSelectedDescription)
            .deselect_records_after_completion()
            .rate_limit(Limit::per_minute(10))
            .visible_with(|post| !post.published)
            .requires_version()
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        if post.stage != Stage::Ready {
            return Err(Skip(Newsroom::NotReady.message()).into());
        }
        let lock_version = post.lock_version + 1;
        post.update()
            .published(true)
            .published_at(Timestamp::now())
            .lock_version(lock_version)
            .await
    }
}
