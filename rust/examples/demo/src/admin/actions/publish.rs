use halogen::form::DateTimePicker;
use halogen::{
    Action, ActionDefinition, ActionResult, Color, Icon, Input, Key, KeyBinding, Notification, NotificationAction,
    ResourcePage, Status,
};
use laravel::auth::Access;
use laravel::lang;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::SchedulePost;
use crate::admin::relation_managers::PostsRelationManager;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes a post, at once or at the time its modal sets, from the posts list and from a writer's
/// posts on their staff record. When an editor publishes a contributor's post, its author finds it in
/// their notifications, and sees it as a toast in the panel if they have it open. On the posts list, its modal offers to schedule the post instead
/// ([`SchedulePost`]), which plans it into the editorial calendar without publishing it.
///
/// An editor publishes the post they reviewed: the run carries the version of the post as the page
/// showed it, and a post that its writer changed since is refused with "The post changed since you
/// opened it", publishing nothing.
#[derive(Action)]
pub struct Publish;

#[derive(Input, Serialize, Deserialize)]
pub struct PublishInput {
    /// When readers see the post: now, unless set.
    pub published_at: Option<Timestamp>,
}

impl Publish {
    /// The modal and the posts that it shows on, wherever a post's row offers it.
    fn shown(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        definition
            .label("Publish")
            .past_label("Published")
            .color(Color::Primary)
            .requires_confirmation()
            .modal_description_with(|post| lang::get!("Readers see “:title” on the website.", title = post.title))
            .schema((DateTimePicker::new(PublishInput::published_at)
                .label("Publish at")
                .min_date(PostResource::FOUNDED_ON)
                .helper_text("The date readers see, now if empty. To publish later, choose Schedule instead."),))
            .visible_with(|post| !post.published)
            .requires_version()
    }

    async fn publish(post: &mut Post, user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        let published_at = input.published_at.unwrap_or_else(Timestamp::now);
        // A publish counts as a save, so an edit form opened before it is stale.
        let lock_version = post.lock_version + 1;
        post.update()
            .stage(Stage::Ready)
            .published(true)
            .published_at(published_at)
            .lock_version(lock_version)
            .await?;
        // Stored in the action's transaction, so a publish that rolls back notifies nobody, and shown at once
        // as a toast in each page of the panel that the author has open.
        if post.user_id != user.id {
            let author = User::find_or_fail(post.user_id).await?;
            let published = PostResource::open_the_post(Notification::new("Published"), post, [])?
                .status(Status::Success)
                .icon(Icon::Send);
            published.clone().send_to_database(&author).await?;
            published.broadcast(&author).await?;
        }
        // The toast stays until the user closes it or follows its link.
        let url = PostResource::url(ResourcePage::View(&post.id))?;
        Ok(ActionResult::success(
            Notification::new(lang::get!("Published."))
                .body(post.title.clone())
                .persistent()
                .actions([NotificationAction::new(lang::get!("View post")).url(url)]),
        ))
    }
}

impl Action<PostResource> for Publish {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        Self::shown(definition)
            .extra_footer_action::<SchedulePost>()
            .key_bindings([KeyBinding::new(Key::P).alt().shift()])
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        Self::publish(post, user, input).await
    }
}

impl Action<PostsRelationManager> for Publish {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        Self::shown(definition)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        Self::publish(post, user, input).await
    }
}
