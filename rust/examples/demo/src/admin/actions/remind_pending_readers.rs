use halogen::action::ResourceAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail;

use crate::admin::resources::{SubscriberResource, confirmation_email};
use crate::models::{Publication, Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// Mails the link that confirms their address again to every reader of the title who hasn't opened the first. A list
/// of a big title takes longer than a request, so it runs on the mail queue's worker, and one reminder at a time, so
/// that no reader gets the link twice.
#[derive(Action)]
pub struct RemindPendingReaders;

impl ResourceAction<SubscriberResource> for RemindPendingReaders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Remind pending readers")
            .past_label("Reminded pending readers")
            .icon(Icon::MailCheck)
            .requires_confirmation()
            .modal_description("Each reader who hasn't confirmed their address gets the link again.")
            .queue("mail")
            .without_overlapping()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::create(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let pending = Subscriber::query()
            .filter(Subscriber::publication_id.eq(halogen::tenancy::key::<Publication>()?))
            .filter(Subscriber::status.eq(SubscriberStatus::Pending))
            .get()
            .await?;
        for reader in &pending {
            mail::to(&reader.email).queue(confirmation_email(reader)?).await?;
        }
        Ok(ActionResult::success(lang::choice!(
            pending.len(),
            "One pending reader was reminded.",
            ":count pending readers were reminded."
        )))
    }
}
