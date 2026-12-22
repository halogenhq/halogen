use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Color, Icon, ModelResource, RowPatch};
use laravel::auth::Access;
use laravel::lang;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

/// Hides a comment from the website as spam, from the comment queue or a post's Comments page, which
/// its row shows at once. Staff who may not moderate see it disabled, with the reason.
#[derive(Action)]
pub struct MarkAsSpam;

impl<R: ModelResource<Model = Comment, User = User>> Action<R> for MarkAsSpam {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .label("Mark as spam")
            .past_label("Marked as spam")
            .icon(Icon::ShieldX)
            .color(Color::Warning)
            .icon_button()
            .tooltip("Hide from the website as spam")
            .authorization_tooltip()
            .visible_with(|comment| comment.status != CommentStatus::Spam)
            .optimistic(RowPatch::new().set(Comment::status, CommentStatus::Spam))
            .requires_version()
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let lock_version = comment.lock_version + 1;
        comment
            .update()
            .status(CommentStatus::Spam)
            .lock_version(lock_version)
            .await?;
        Ok(ActionResult::success(lang::get!("Comment marked as spam.")))
    }
}

/// Hides the selected comments from the website as spam, which their rows show at once.
#[derive(Action)]
pub struct MarkSelectedAsSpam;

impl BulkAction<CommentResource> for MarkSelectedAsSpam {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment>) -> ActionDefinition<Comment> {
        definition
            .past_label("Marked as spam")
            .label("Mark as spam")
            .visible_with(|comment| comment.status != CommentStatus::Spam)
            .optimistic(RowPatch::new().set(Comment::status, CommentStatus::Spam))
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: &()) -> laravel::Result<()> {
        let lock_version = comment.lock_version + 1;
        comment
            .update()
            .status(CommentStatus::Spam)
            .lock_version(lock_version)
            .await
    }
}
