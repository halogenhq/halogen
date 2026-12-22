use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, ModelResource, Notification};
use laravel::auth::Access;

use crate::admin::newsroom::Newsroom;
use crate::models::{Post, PostPolicy, Records, Stage, User};

/// Hands a draft to the editors: its stage moves from Draft to In review, where an editor picks it up. One action of
/// every resource of the posts, written once: writers run it from a draft's row on Posts in `/admin`, and from the
/// primary button of a draft's edit page in the portal. Its rule, its confirmation and its toast are the same wherever
/// it runs.
#[derive(Action)]
pub struct SubmitForReview;

impl SubmitForReview {
    /// Whether `user` may send `post` to review: a draft that they may edit, and nothing that the editors already
    /// have.
    pub(in crate::admin) fn access(user: &User, post: &Post) -> Access {
        match post.stage {
            Stage::Draft => PostPolicy::update(user, post),
            Stage::InReview => Access::deny(Records::AlreadyInReview.message()),
            Stage::Pitch => Access::deny(Records::PitchCommissioned.message()),
            Stage::Ready => Access::deny(Records::AlreadyReviewed.message()),
        }
    }
}

impl<R: ModelResource<Model = Post, User = User>> Action<R> for SubmitForReview {
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label(Newsroom::SubmitForReview)
            .requires_confirmation()
            .modal_description_with(|post| Newsroom::SubmitForReviewDescription.message_with(&[("title", &post.title)]))
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(Self::access(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().stage(Stage::InReview).await?;
        Ok(ActionResult::success(
            Notification::new(Newsroom::SentForReview.message()).body(post.title.clone()),
        ))
    }
}
