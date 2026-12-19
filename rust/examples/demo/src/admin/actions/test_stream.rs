use halogen::action::FormAction;
use halogen::form::FormState;
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Notification, Status};
use laravel::auth::Access;
use laravel::http::client;
use laravel::rate_limit::Limit;
use laravel::time::ToSpan;

use crate::admin::newsroom::Newsroom;
use crate::models::{Meetup, MeetupPolicy, User};

/// Checks that an online meetup's stream answers at its address before the organiser shares it,
/// from the notice about the recording, and says whether it does. It changes nothing.
#[derive(Action)]
pub struct TestStream;

impl FormAction<Meetup> for TestStream {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label(Newsroom::MeetupsTestStream)
            .rate_limit(Limit::per_minute(10))
    }

    async fn authorize(user: &User, meetup: Option<&Meetup>) -> laravel::Result<Access> {
        Ok(match meetup {
            Some(meetup) => MeetupPolicy::update(user, meetup),
            None => MeetupPolicy::create(user),
        })
    }

    async fn handle(state: &mut FormState<Meetup>, _user: &User) -> laravel::Result<ActionResult> {
        let Some(url) = state
            .get(Meetup::stream_url)
            .flatten()
            .filter(|url| url.starts_with("https://"))
        else {
            return Err(laravel::abort_with(422, Newsroom::MeetupsStreamAddressFirst.message()));
        };
        let answers = client::head(url)
            .timeout(5.seconds())
            .send()
            .await
            .is_ok_and(|response| response.successful());
        let notification = if answers {
            Notification::new(Newsroom::MeetupsStreamAnswers.message()).status(Status::Success)
        } else {
            Notification::new(Newsroom::MeetupsStreamSilent.message()).status(Status::Warning)
        };
        Ok(ActionResult::notify(notification))
    }
}
