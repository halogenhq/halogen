use halogen::action::FooterAction;
use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use super::PublishInput;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Plans a post into the editorial calendar at a time to come, ready to go out, without publishing
/// it yet: "Schedule instead" in Publish's modal, which opens on the time that Publish's modal holds.
#[derive(Action)]
pub struct SchedulePost;

#[derive(Input, Serialize, Deserialize)]
pub struct SchedulePostInput {
    /// When the post goes out, which is to come.
    pub publish_on: Option<Timestamp>,
}

impl Action<PostResource> for SchedulePost {
    type Input = SchedulePostInput;

    fn definition(definition: ActionDefinition<Post, SchedulePostInput>) -> ActionDefinition<Post, SchedulePostInput> {
        definition
            .label("Schedule instead")
            .icon(Icon::CalendarClock)
            .schema((DateTimePicker::new(SchedulePostInput::publish_on)
                .label("Publish on")
                .required()
                .helper_text("The post waits in the editorial calendar until then."),))
            .modal_heading("Schedule the post")
            .modal_submit_action_label("Schedule")
            .modal_icon(Icon::CalendarClock)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: SchedulePostInput) -> laravel::Result<ActionResult> {
        let publish_on = input.publish_on.filter(|at| *at > Timestamp::now()).ok_or_else(|| {
            let mut errors = InvalidInput::new();
            errors.add("publish_on", "The post can only be scheduled for a time to come.");
            laravel::Error::from(errors)
        })?;
        post.update().stage(Stage::Ready).published_at(publish_on).await?;
        Ok(ActionResult::success("Scheduled."))
    }
}

impl FooterAction<PublishInput> for SchedulePost {
    type Resource = PostResource;

    fn fill(_post: &Post, _user: &User, publish: PublishInput) -> SchedulePostInput {
        SchedulePostInput {
            publish_on: publish.published_at,
        }
    }
}
