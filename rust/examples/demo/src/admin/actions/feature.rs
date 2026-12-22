use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;
use laravel::lang;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Pins a published post to the top of the home page, or takes it down: one action whose trigger
/// reads "Feature" or "Unfeature" by the post. Writers see it too, and learn who features posts
/// when they click it.
#[derive(Action)]
pub struct Feature;

impl Action<PostResource> for Feature {
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label("Feature")
            .label_with(|post| if post.featured { "Unfeature" } else { "Feature" })
            .icon_with(|post| if post.featured { Icon::PinOff } else { Icon::Pin })
            .color_with(|post| if post.featured { Color::Gray } else { Color::Primary })
            .authorization_notification()
            .authorization_message("An editor features posts on the home page.")
            .visible_with(|post| post.published || post.featured)
    }

    async fn authorize(user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::feature(user).into())
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let featured = !post.featured;
        post.update().featured(featured).await?;
        let done = if featured {
            "Featured on the home page."
        } else {
            "Taken off the home page."
        };
        Ok(ActionResult::success(lang::get!(done)))
    }
}
