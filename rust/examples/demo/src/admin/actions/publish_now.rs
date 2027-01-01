use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy, User};

/// Turns a post's Published switch on and dates it now, from the header of its "Publishing"
/// section, so that a writer done with a post needn't set both fields by hand. The save publishes
/// it.
#[derive(Action)]
pub struct PublishNow;

impl FormAction<Post> for PublishNow {
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Publish now").past_label("Published")
    }

    async fn authorize(user: &User, _post: Option<&Post>) -> laravel::Result<Access> {
        Ok(PostPolicy::publish_posts(user))
    }

    async fn handle(state: &mut FormState<Post>, _user: &User, _: ()) -> laravel::Result<ActionResult> {
        state.set(Post::published, true);
        state.set(Post::published_at, Some(Timestamp::now()));
        Ok(ActionResult::none())
    }
}
