use halogen::entries::{Infolist, TextEntry};
use halogen::i18n::Catalog;
use halogen::{
    Action, ActionDefinition, ActionResult, BulkAction, Color, Icon, Key, KeyBinding, ModelResource, RowPatch,
};
use laravel::auth::Access;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

/// Shows a comment on the website, from the comment queue or a post's Comments page, once the
/// moderator has read it whole in the modal, which the row cuts short. The row shows the comment
/// approved at once, so a moderator works down the list without waiting. In the queue, its toast offers
/// to undo it, for a comment approved by mistake.
#[derive(Action)]
pub struct Approve;

impl<R: ModelResource<Model = Comment, User = User>> Action<R> for Approve {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .label(Newsroom::Approve)
            .icon(Icon::Check)
            .color(Color::Success)
            .icon_button()
            .tooltip(Newsroom::ApproveTooltip)
            .modal_heading_with(|comment| Newsroom::ApproveHeading.message_with(&[("author", &comment.author_name)]))
            .content(Infolist::new().components((
                TextEntry::new(Comment::body).hidden_label(),
                TextEntry::new(Comment::created_at).label(Newsroom::Posted).since(),
            )))
            .modal_submit_action_label(Newsroom::Approve)
            .modal_icon(Icon::Check)
            .modal_icon_color(Color::Success)
            .visible_with(|comment| comment.status != CommentStatus::Approved)
            .key_bindings([KeyBinding::new(Key::A)])
            .optimistic(RowPatch::new().set(Comment::status, CommentStatus::Approved))
            // A comment that a colleague moderated since the queue loaded keeps their decision.
            .requires_version()
            .undoable()
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let lock_version = comment.lock_version + 1;
        comment
            .update()
            .status(CommentStatus::Approved)
            .lock_version(lock_version)
            .await?;
        Ok(ActionResult::success(Newsroom::Approved.message()))
    }
}

/// Shows the selected comments on the website, which their rows show approved at once, so a
/// moderator clears a page of the queue without waiting. Its toast offers to undo it, which puts back
/// each comment's status but those that changed since.
#[derive(Action)]
pub struct ApproveSelected;

impl BulkAction<CommentResource> for ApproveSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment>) -> ActionDefinition<Comment> {
        definition
            .label(Newsroom::Approve)
            .visible_with(|comment| comment.status != CommentStatus::Approved)
            .optimistic(RowPatch::new().set(Comment::status, CommentStatus::Approved))
            .undoable()
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: &()) -> laravel::Result<()> {
        let lock_version = comment.lock_version + 1;
        comment
            .update()
            .status(CommentStatus::Approved)
            .lock_version(lock_version)
            .await
    }
}
