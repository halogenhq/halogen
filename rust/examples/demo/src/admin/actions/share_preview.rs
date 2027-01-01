use halogen::{Action, ActionDefinition, ActionResult, Icon, RevealedValues};
use laravel::auth::Access;
use laravel::time::ToSpan;

use crate::http::handlers::posts;
use crate::models::{Post, PostPolicy, User};

/// Makes a signed link to an unpublished post that works for a week, which its writer sends to
/// whoever they interviewed to check their quotes. The link shows once, in a dialog that copies it,
/// and no log keeps it: whoever holds it reads the post.
#[derive(Action)]
pub struct SharePreview;

impl Action for SharePreview {
    type Model = Post;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label("Share preview")
            .past_label("Shared a preview")
            .icon(Icon::Link)
            .visible_with(|post| !post.published)
            .reveals()
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::update(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let link = laravel::url::temporary_signed_route(posts::preview, 7.days(), post.id)?;
        Ok(ActionResult::reveal(
            RevealedValues::new("Preview link")
                .description("Anyone with the link can read the post for a week")
                .value("Link", link),
        ))
    }
}
