use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Files the posts that an editor selected under the category and subcategory of the post whose row
/// runs it, as the desk does when a series moves to another section. It runs from a post the user
/// may edit, and writes each selected post only when the user may edit it too; the others are
/// counted as skipped.
#[derive(Action)]
pub struct CopyCategoryToSelected;

#[derive(Input, Serialize, Deserialize)]
pub struct CopyCategoryInput {
    /// The selected posts, within the posts list's scope.
    pub posts: Vec<i64>,
}

impl Action<PostResource> for CopyCategoryToSelected {
    type Input = CopyCategoryInput;

    fn definition(definition: ActionDefinition<Post, CopyCategoryInput>) -> ActionDefinition<Post, CopyCategoryInput> {
        definition
            .label(Newsroom::CopyCategory)
            .icon(Icon::FolderInput)
            .requires_confirmation()
            .modal_description(Newsroom::CopyCategoryDescription)
            .modal_submit_action_label(Newsroom::CopyCategorySubmit)
            .access_selected_records(CopyCategoryInput::posts)
            .visible_with(|post| post.category_id.is_some())
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::update(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: CopyCategoryInput) -> laravel::Result<ActionResult> {
        let selected = Post::query()
            .filter(Post::publication_id.eq(post.publication_id))
            .filter(Post::id.is_in(input.posts))
            .get()
            .await?;
        let (mut copied, mut skipped) = (0, 0);
        for mut other in selected.into_iter().filter(|other| other.id != post.id) {
            if !PostPolicy::update(user, &other).allowed() {
                skipped += 1;
                continue;
            }
            other
                .update()
                .category_id(post.category_id)
                .subcategory_id(post.subcategory_id)
                .await?;
            copied += 1;
        }
        Ok(ActionResult::success(match skipped {
            0 => Newsroom::CategoryCopied.message_with(&[("copied", &copied)]),
            _ => Newsroom::CategoryCopiedSkipping.message_with(&[("copied", &copied), ("skipped", &skipped)]),
        }))
    }
}
