use halogen::{Action, ActionDefinition, ActionResult, ModelResource, Notification};
use laravel::auth::Access;
use laravel::lang;

use crate::models::{Post, PostPolicy, Stage, User};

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
            Stage::InReview => Access::deny(lang::get!("The post is already in review.")),
            Stage::Pitch => Access::deny(lang::get!("An editor commissions a pitch before it's written.")),
            Stage::Ready => Access::deny(lang::get!("The post is already reviewed.")),
        }
    }
}

impl<R: ModelResource<Model = Post, User = User>> Action<R> for SubmitForReview {
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label("Submit for review")
            .past_label("Submitted it for review")
            .requires_confirmation()
            .modal_description_with(|post| {
                lang::get!("The editors review “:title” before it's published.", title = post.title)
            })
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(Self::access(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().stage(Stage::InReview).await?;
        Ok(ActionResult::success(
            Notification::new(lang::get!("Sent for review.")).body(post.title.clone()),
        ))
    }
}
