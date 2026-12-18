use halogen::action::FooterAction;
use halogen::form::{Date, DateTimePicker};
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::PublishInput;
use crate::admin::newsroom::Newsroom;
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
            .label(Newsroom::ScheduleInstead)
            .schema((DateTimePicker::new(SchedulePostInput::publish_on)
                .label(Newsroom::PublishOn)
                .required()
                .after_date(Date::Now)
                .helper_text(Newsroom::PublishOnHelp),))
            .modal_heading(Newsroom::ScheduleHeading)
            .modal_submit_action_label(Newsroom::Schedule)
            .modal_icon(Icon::CalendarClock)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: SchedulePostInput) -> laravel::Result<ActionResult> {
        let lock_version = post.lock_version + 1;
        post.update()
            .stage(Stage::Ready)
            .published_at(input.publish_on)
            .lock_version(lock_version)
            .await?;
        Ok(ActionResult::success(Newsroom::Scheduled.message()))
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
