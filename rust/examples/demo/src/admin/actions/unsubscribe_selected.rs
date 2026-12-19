use halogen::{Action, ActionDefinition, BulkAction};
use laravel::auth::Access;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// Stops sending the newsletter to the selected readers, such as those who asked support to, or every
/// reader of a list that a partner closed. It runs on the queue, a chunk of readers at a time, each of
/// which the policy checks again, so the editor can select the whole list and cancel it as it goes.
#[derive(Action)]
pub struct UnsubscribeSelected;

impl BulkAction<SubscriberResource> for UnsubscribeSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Subscriber>) -> ActionDefinition<Subscriber> {
        definition
            .label(Newsroom::SubscribersUnsubscribe)
            .requires_confirmation()
            .visible_with(|subscriber| subscriber.status != SubscriberStatus::Unsubscribed)
            .queued()
    }

    async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::update(user, subscriber))
    }

    async fn handle(subscriber: &mut Subscriber, _user: &User, _input: &()) -> laravel::Result<()> {
        subscriber.update().status(SubscriberStatus::Unsubscribed).await
    }
}
