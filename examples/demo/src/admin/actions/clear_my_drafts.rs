use halogen::action::UserMenuAction;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, Notification, Status};
use laravel::auth::Access;

use crate::models::{Post, PostPolicy, User};

/// Deletes the writer's own drafts at once, after they confirm, as when they start their pitches over.
/// Their published posts stay.
#[derive(Action)]
pub struct ClearMyDrafts;

impl UserMenuAction<User> for ClearMyDrafts {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Clear my drafts")
            .icon(Icon::Trash)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("Your unpublished posts are deleted. Your published posts stay.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.role.is_writer() {
            true => Access::allow(),
            false => Access::deny("Only writers keep drafts here."),
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id) & Post::published.eq(false))
            .get()
            .await?;
        let count = drafts.len();
        for draft in drafts {
            PostPolicy::delete(user, &draft).authorize()?;
            draft.delete().await?;
        }
        let message = match count {
            1 => "Deleted 1 draft.".to_owned(),
            count => format!("Deleted {count} drafts."),
        };
        Ok(ActionResult {
            notification: Some(Notification::new(message).status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
