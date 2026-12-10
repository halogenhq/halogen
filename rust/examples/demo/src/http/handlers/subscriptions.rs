use laravel::time::Timestamp;

use crate::models::{Subscriber, SubscriberStatus};

/// The link of the double opt-in mail, whose signature shows that the mail sent it: a pending reader
/// who opens it is subscribed. A reader who has since unsubscribed or bounced keeps their status.
pub async fn confirm(mut subscriber: Subscriber) -> laravel::Result<&'static str> {
    if subscriber.status == SubscriberStatus::Pending {
        subscriber
            .update()
            .status(SubscriberStatus::Subscribed)
            .confirmed_at(Timestamp::now())
            .await?;
    }
    Ok("Thanks: your subscription to The Forge is confirmed.")
}
