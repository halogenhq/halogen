use halogen::form::{TextInput, Textarea};
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Input};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, SubscriberPolicy, User};

/// Writes to the selected readers in one email, such as those a support thread is about: the editor
/// receives it, and the readers are blind copies, so that no reader sees another's address. It runs on
/// the queue, over every selected reader whom the policy still lets the editor write to, and the email
/// waits in the queue in turn.
#[derive(Action)]
pub struct EmailSelectedSubscribers;

#[derive(Input, Serialize, Deserialize)]
pub struct EmailSubscribersInput {
    pub subject: String,
    pub message: String,
}

impl BulkCollectionAction<SubscriberResource> for EmailSelectedSubscribers {
    type Input = EmailSubscribersInput;

    fn definition(
        definition: ActionDefinition<Subscriber, EmailSubscribersInput>,
    ) -> ActionDefinition<Subscriber, EmailSubscribersInput> {
        definition
            .label(Newsroom::SubscribersEmailSelected)
            .schema((
                TextInput::new(EmailSubscribersInput::subject)
                    .required()
                    .max_length(150),
                Textarea::new(EmailSubscribersInput::message).required().rows(6),
            ))
            .modal_submit_action_label(Newsroom::SubscribersSend)
            .queued()
    }

    async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::update(user, subscriber))
    }

    async fn handle(
        subscribers: &mut [Subscriber],
        user: &User,
        input: &EmailSubscribersInput,
    ) -> laravel::Result<ActionResult> {
        let readers: Vec<&str> = subscribers.iter().map(|subscriber| subscriber.email.as_str()).collect();
        let message = Message::new()
            .subject(input.subject.clone())
            .text(input.message.clone());
        mail::to(user).bcc(readers).queue(message).await?;
        Ok(ActionResult::success(
            Newsroom::SubscribersEmailed.message_count(subscribers.len() as u64, &[]),
        ))
    }
}
