use halogen::action::PanelAction;
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;
use laravel::db;

use crate::models::{Post, PostPolicy, Publication, Records, User};

/// Deletes the writer's own drafts of the current title at once, after they confirm, as when they start their
/// pitches over. Their published posts stay.
#[derive(Action)]
pub struct ClearMyDrafts;

impl PanelAction<User> for ClearMyDrafts {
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
        Ok(if user.role.is_writer() {
            Access::allow()
        } else {
            Access::deny(Records::WritersKeepDrafts.message())
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        // Each draft is locked as it's read, so that one an editor publishes or hands to another
        // writer meanwhile is read as it is then, or waits for the delete. SQLite locks no rows, but
        // its transaction fails, and runs again, when another write overtakes it.
        let publication = halogen::tenancy::key::<Publication>()?;
        let count = db::transaction_with_attempts(3, async |_| {
            let drafts = Post::query()
                .filter(Post::publication_id.eq(publication))
                .filter(Post::user_id.eq(user.id) & Post::published.eq(false))
                .lock_for_update()
                .get()
                .await?;
            let count = drafts.len();
            for draft in drafts {
                PostPolicy::delete(user, &draft).authorize()?;
                draft.delete().await?;
            }
            Ok(count)
        })
        .await?;
        let message = match count {
            1 => "Deleted 1 draft.".to_owned(),
            count => format!("Deleted {count} drafts."),
        };
        Ok(ActionResult::success(message))
    }
}
