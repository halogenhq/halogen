use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Publishes a draft, at once or at the time its modal sets.
#[derive(Action)]
pub struct Publish;

#[derive(Input, Serialize, Deserialize)]
pub struct PublishInput {
    /// When readers see the post: now, unless set.
    pub published_at: Option<Timestamp>,
}

impl Action<PostResource> for Publish {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        definition
            .icon(Icon::Send)
            .requires_confirmation()
            .schema((DateTimePicker::new(PublishInput::published_at)
                .label("Publish at")
                .helper_text("Leave it empty to publish now."),))
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        let published_at = input.published_at.unwrap_or_else(Timestamp::now);
        post.update().published(true).published_at(published_at).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("Published.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
