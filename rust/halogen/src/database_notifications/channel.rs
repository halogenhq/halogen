use laravel::notification::{self, Receives, ToChannel};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::store;
use crate::{Notification, schema};

/// The channel that stores a [`Notification`] in a user's notifications, through the store that the
/// panel registered with `Panel::database_notifications`.
///
/// A [`Notification`] is a `laravel::notification::Notification` of this channel alone, for every
/// user that receives it:
///
/// ```ignore
/// Notification::new("Export ready").send_to_database(&user).await?;
/// notification::to(&users).queue(Notification::new("Export ready")).await?;
/// ```
///
/// A notification of the host's adds the panel to its other channels with a `#[via]` method:
///
/// ```ignore
/// #[notification]
/// impl InvoicePaid {
///     fn mail(&self, user: &User) -> impl Mailable { .. }
///
///     #[via(halogen::Database)]
///     fn database(&self, _user: &User) -> halogen::Notification {
///         halogen::Notification::new("Invoice paid").status(Status::Success)
///     }
/// }
/// ```
///
/// `#[halogen::database_notification(user = User)]` makes `User` receive it. A notification whose
/// action opens a URL outside the allowed schemes fails to send, and nothing is stored.
#[derive(Debug, Clone, Copy)]
pub struct Database;

#[notification::channel(name = "halogen.database")]
impl Database {
    async fn send(user: NotifiableKey, notification: schema::Notification) -> laravel::Result<()> {
        store::store(user, notification).await
    }

    fn check(notification: &schema::Notification) -> laravel::Result<()> {
        crate::notification::check(notification)
    }
}

/// Where a user receives [`Database`] notifications: their key, which the queue stores as JSON with
/// the notification, and the store decodes into the type of its `user_id` column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NotifiableKey(Value);

impl NotifiableKey {
    /// The key `key`, as JSON.
    pub fn new(key: impl Serialize) -> Self {
        Self(serde_json::to_value(key).unwrap_or_default())
    }

    /// The key as the type `K`, such as `i64`.
    ///
    /// # Errors
    ///
    /// Fails when the key isn't a `K`.
    pub fn decode<K: DeserializeOwned>(&self) -> laravel::Result<K> {
        serde_json::from_value(self.0.clone()).map_err(|error| {
            laravel::Error::msg(format!(
                "the notifiable's key {} isn't the store's user key: {error}",
                self.0
            ))
        })
    }
}

impl<N: Receives<Database>> notification::Notification<N> for Notification {
    type Channels = Database;
}

impl<N> ToChannel<Database, N> for Notification {
    fn message(&self, _user: &N) -> laravel::Result<impl Into<schema::Notification>> {
        Ok(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::NotificationAction;

    #[test]
    fn a_key_round_trips_through_json() {
        let key = NotifiableKey::new(42_i64);
        assert_eq!(serde_json::to_value(&key).unwrap(), json!(42));
        assert_eq!(key.decode::<i64>().unwrap(), 42);
        let error = NotifiableKey::new("ann").decode::<i64>().unwrap_err().to_string();
        assert!(
            error.contains("the notifiable's key \"ann\" isn't the store's user key"),
            "{error}"
        );
    }

    #[test]
    fn the_channel_checks_the_action_urls() {
        let safe = Notification::new("Ready").actions([NotificationAction::new("Open").url("/admin")]);
        assert!(<Database as notification::Channel>::check(&safe.into()).is_ok());
        let script = Notification::new("Ready").actions([NotificationAction::new("Open").url("javascript:x")]);
        assert!(<Database as notification::Channel>::check(&script.into()).is_err());
    }
}
