use halogen::action::ModalWidth;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Hands a post over to another writer, chosen among the staff that the post form's author select
/// offers, at most five times a minute for each post. The new author finds it in their
/// notifications.
#[derive(Action)]
pub struct ChangeAuthor;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeAuthorInput {
    pub user_id: i64,
}

impl Action<PostResource> for ChangeAuthor {
    type Input = ChangeAuthorInput;

    fn definition(definition: ActionDefinition<Post, ChangeAuthorInput>) -> ActionDefinition<Post, ChangeAuthorInput> {
        definition
            .icon(Icon::UserPen)
            .schema((Select::relationship(ChangeAuthorInput::user_id, User::name)
                .label("New author")
                .required(),))
            .modal_heading("Hand the post over")
            .modal_description("The new author can edit, publish and delete it.")
            .modal_submit_action_label("Change author")
            .modal_icon(Icon::UserPen)
            .modal_width(ModalWidth::Medium)
            .rate_limit(5)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::change_author(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: ChangeAuthorInput) -> laravel::Result<ActionResult> {
        let handed = post.user_id != input.user_id;
        post.update().user_id(input.user_id).await?;
        // Stored in the action's transaction, so a change that rolls back notifies nobody.
        if handed && input.user_id != user.id {
            let author = User::find_or_fail(input.user_id).await?;
            PostResource::open_the_post(Notification::new("A post is yours"), post)?
                .icon(Icon::UserPen)
                .send_to_database(&author)
                .await?;
        }
        Ok(ActionResult {
            notification: Some(Notification::new("Author changed.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
