use laravel::auth::Authenticatable;
use laravel::broadcast::{BroadcastFake, Broadcasted};
use serde::Serialize;

use crate::Resource;
use crate::broadcast::{
    NOTIFICATION_EVENT, RecordsChanged, key_text, record_channel, resource_channel, user_channel_of,
};
use crate::panel::type_names;

/// Assertions on what a panel that [broadcasts](crate::Panel::broadcasting) sent, as the framework's
/// broadcast fake recorded it:
///
/// ```ignore
/// use halogen::testing::AssertsHalogenBroadcasts;
/// use laravel::broadcast;
///
/// let broadcasts = broadcast::fake();
/// app.halogen().update::<PostResource>(post.id, json!({ "title": "New" })).acting_as(&ann).await;
/// broadcasts.assert_record_broadcast::<PostResource, User>(post.id);
/// ```
pub trait AssertsHalogenBroadcasts {
    /// Assert that the panel broadcast a [`RecordsChanged`] that names the record of `R` whose key is `key`
    /// on the record's channel, `private-halogen.{panel}.{resource}.{key}`, under the write's tenant in a
    /// panel with tenants, which its open edit forms follow, as well as on `R`'s.
    ///
    /// # Panics
    ///
    /// Panics when none was, listing those that were.
    fn assert_record_broadcast<R: Resource<U> + Default, U>(&self, key: impl Serialize) -> &Self;

    /// Assert that a notification titled `title` was broadcast to `user`, with
    /// [`Notification::broadcast`](crate::Notification::broadcast).
    ///
    /// # Panics
    ///
    /// Panics when none was, listing those that were broadcast to the user.
    fn assert_notification_broadcast<N: Authenticatable>(&self, user: &N, title: &str) -> &Self;
}

pub(super) fn names(changed: &Broadcasted, key: &str) -> bool {
    let mut keys = changed.payload["keys"].as_array().into_iter().flatten();
    keys.any(|changed| key_text(changed) == key)
}

impl AssertsHalogenBroadcasts for BroadcastFake {
    #[track_caller]
    fn assert_record_broadcast<R: Resource<U> + Default, U>(&self, key: impl Serialize) -> &Self {
        let (resource, key) = (
            R::default(),
            serde_json::to_value(key).expect("the key serializes to JSON"),
        );
        let is_record = |broadcast: &Broadcasted| {
            let panel = broadcast.payload["panel"].as_str().unwrap_or_default();
            let tenant = broadcast.payload["tenant"].as_str();
            // A record without a channel of its own is told on its resource's alone.
            let channel = record_channel(panel, tenant, resource.identity().slug(), &key)
                .unwrap_or_else(|| resource_channel(panel, tenant, resource.identity().slug()));
            let channel = format!("private-{channel}");
            broadcast.payload["resource"] == resource.identity().slug()
                && names(broadcast, &key_text(&key))
                && broadcast.channels.contains(&channel)
        };
        let recorded = self.broadcasted::<RecordsChanged>();
        assert!(
            recorded.iter().any(is_record),
            "expected a `RecordsChanged` of the `{}` record {key}; recorded: {:#?}",
            resource.identity().slug(),
            recorded.iter().map(|broadcast| &broadcast.payload).collect::<Vec<_>>(),
        );
        self
    }

    #[track_caller]
    fn assert_notification_broadcast<N: Authenticatable>(&self, user: &N, title: &str) -> &Self {
        let key = serde_json::to_value(user.auth_id()).expect("the user's key serializes to JSON");
        let (name, whole) = type_names(std::any::type_name::<N>());
        let names = [None, Some(&*name), Some(&*whole)].map(|name| format!("private-{}", user_channel_of(name, &key)));
        let recorded: Vec<Broadcasted> = self
            .broadcast_named(NOTIFICATION_EVENT)
            .into_iter()
            .filter(|broadcast| names.iter().any(|name| broadcast.channels.contains(name)))
            .collect();
        assert!(
            recorded.iter().any(|broadcast| broadcast.payload["title"] == title),
            "expected a notification titled {title:?} on `{}`; recorded: {:#?}",
            names[0],
            recorded.iter().map(|broadcast| &broadcast.payload).collect::<Vec<_>>(),
        );
        self
    }
}
