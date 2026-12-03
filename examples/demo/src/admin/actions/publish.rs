use halogen::form::DateTimePicker;
use halogen::{
    Action, ActionDefinition, ActionResult, Icon, Input, Notification, NotificationAction, ResourcePage, Status,
};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes a post, at once or at the time its modal sets, and tells its author in their
/// notifications.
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
        post.update()
            .stage(Stage::Ready)
            .published(true)
            .published_at(published_at)
            .await?;
        let url = ResourcePage::View(&post.id).url::<User>("posts")?;
        // Stored in the action's transaction, so a publish that rolls back notifies nobody.
        let author = User::find_or_fail(post.user_id).await?;
        Notification::new("Published")
            .body(post.title.clone())
            .status(Status::Success)
            .icon(Icon::Send)
            .actions([NotificationAction::new("View post").url(&url).mark_as_read()])
            .send_to_database(&author)
            .await?;
        // The toast stays until the user closes it or follows its link.
        Ok(ActionResult {
            notification: Some(
                Notification::new("Published.")
                    .status(Status::Success)
                    .persistent()
                    .actions([NotificationAction::new("View post").url(url)]),
            ),
            ..ActionResult::default()
        })
    }
}
