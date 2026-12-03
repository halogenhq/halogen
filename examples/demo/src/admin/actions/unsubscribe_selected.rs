use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// Stops sending the newsletter to the selected readers, such as those who asked support to.
#[derive(Action)]
pub struct UnsubscribeSelected;

impl BulkAction<SubscriberResource> for UnsubscribeSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Subscriber>) -> ActionDefinition<Subscriber> {
        definition
            .label("Unsubscribe")
            .icon(Icon::MailX)
            .requires_confirmation()
            .visible(|subscriber| subscriber.status != SubscriberStatus::Unsubscribed)
    }

    async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::update(user, subscriber))
    }

    async fn handle(subscriber: &mut Subscriber, _user: &User, _input: &()) -> laravel::Result<()> {
        subscriber.update().status(SubscriberStatus::Unsubscribed).await
    }
}
