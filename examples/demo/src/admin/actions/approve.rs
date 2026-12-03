use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Color, Icon, Notification, Status};
use laravel::auth::Access;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

/// Shows a comment on the website.
#[derive(Action)]
pub struct Approve;

impl Action<CommentResource> for Approve {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .icon(Icon::Check)
            .color(Color::Success)
            .icon_button()
            .tooltip("Show on the website")
            .visible(|comment| comment.status != CommentStatus::Approved)
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        comment.update().status(CommentStatus::Approved).await?;
        Ok(ActionResult {
            notification: Some(Notification::new("Comment approved.").status(Status::Success)),
            ..ActionResult::default()
        })
    }
}

/// Shows the selected comments on the website.
#[derive(Action)]
pub struct ApproveSelected;

impl BulkAction<CommentResource> for ApproveSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment>) -> ActionDefinition<Comment> {
        definition
            .label("Approve")
            .icon(Icon::Check)
            .visible(|comment| comment.status != CommentStatus::Approved)
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: &()) -> laravel::Result<()> {
        comment.update().status(CommentStatus::Approved).await
    }
}
