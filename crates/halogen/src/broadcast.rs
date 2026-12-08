//! Realtime (D28): a panel that [broadcasts](crate::Panel::broadcasting) its writes tells every
//! other browser that has one of the resource's lists or the record open, and those refresh what
//! they show through a partial reload, so that each user's query scope and projection still run on
//! the server.
//!
//! The panel's own listeners hear its write events, [`RecordCreated`], [`RecordUpdated`],
//! [`RecordDeleted`], [`ActionRan`] and [`BulkActionRan`], once the write commits, and broadcast a
//! [`RecordsChanged`], which carries the record's IDs alone, to the browsers of everyone but the tab
//! that wrote it. The channels are private, and the panel authorizes them at
//! `POST {panel}/broadcasting/auth`, under its own middleware:
//!
//! | Channel | Who may subscribe |
//! |---|---|
//! | `halogen.{panel}.{resource}` | A user whom the resource's policy lets `view_any` |
//! | `halogen.{panel}.{resource}.{key}` | A user who may open the record's View page or edit it |
//! | `halogen-user.{key}` | The user whose key it is, for their notifications |
//!
//! `{panel}` is the panel's path without its slashes, as `admin`, and `{resource}` the resource's
//! slug, a cluster's `/` written `;`.

use std::sync::Arc;

use laravel::broadcast::{self, Broadcast, Channel, Channels};
use laravel::config::Config;
use laravel::container::Registrar;
use laravel::event::Event;
use laravel::inertia::{self, LiveChannel, LiveListener, Prop};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::{ActionRan, BulkActionRan, RecordCreated, RecordDeleted, RecordUpdated};
use crate::http::PanelUser;
use crate::resource::RecordPage;
use crate::{Panel, Resource, schema};

/// The name that a database notification broadcast to its user arrives under, on their
/// [user channel](user_channel).
pub(crate) const NOTIFICATION_EVENT: &str = "halogen.notification";

/// How long a list gathers the changes that arrive before it refreshes or counts them, at most once
/// per interval, so that a bulk action's burst refreshes it once.
const RECORDS_THROTTLE: std::time::Duration = std::time::Duration::from_secs(2);

/// A panel wrote a record of one of its resources: it created, updated, deleted or ran an action on
/// it. It carries the record's IDs alone, never its values, since everyone on the channel receives
/// it, and each browser that shows the record reloads it under its user's policy.
///
/// It broadcasts on the resource's channel, `halogen.{panel}.{resource}`, and on the record's,
/// `halogen.{panel}.{resource}.{key}`, unless the key holds a character that a channel can't.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, laravel::event::Event)]
#[event(broadcast)]
pub struct RecordsChanged {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`.
    pub resource: String,
    /// The record's key, such as `42`.
    pub key: Value,
}

impl Broadcast for RecordsChanged {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        let mut channels = vec![Channel::private(resource_channel(&self.panel, &self.resource))?];
        if let Ok(record) = Channel::private(record_channel(&self.panel, &self.resource, &self.key)) {
            channels.push(record);
        }
        Ok(channels)
    }
}

/// The name of the resource `slug`'s channel in the panel at `path`, without its `private-` prefix.
pub(crate) fn resource_channel(path: &str, slug: &str) -> String {
    format!("halogen.{}.{}", panel_segment(path), segment(slug))
}

/// The name of the channel of the record whose key is `key`.
pub(crate) fn record_channel(path: &str, slug: &str, key: &Value) -> String {
    format!("{}.{}", resource_channel(path, slug), key_text(key))
}

/// The name of the channel of the notifications of the user whose key is `key`, which every panel
/// they have open subscribes to.
pub(crate) fn user_channel(key: &Value) -> String {
    format!("halogen-user.{}", key_text(key))
}

/// The panel's segment of its channels: its path without its slashes, `admin` for `/admin`, and
/// `root` for a panel at `/`.
fn panel_segment(path: &str) -> String {
    match segment(path) {
        segment if segment.is_empty() => "root".to_owned(),
        segment => segment,
    }
}

/// `text` as one segment of a channel's name, which dots separate: without its outer slashes, and
/// with each inner one written `;`, which no slug holds.
fn segment(text: &str) -> String {
    text.trim_matches('/').replace('/', ";")
}

/// A key as its text, `42` rather than JSON's `"42"` for a key that is a string.
pub(crate) fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

/// The listeners of a list's live props for the panel at `path`: the resource's channel, on which
/// each write of its records arrives.
pub(crate) fn records_listeners(path: &str, slug: &str) -> laravel::Result<Vec<LiveListener>> {
    Ok(inertia::on_channel::<RecordsChanged>(Channel::private(
        resource_channel(path, slug),
    )?))
}

/// `prop`, a prop of the list's records, made live on `listeners`, throttled: a change of one of the
/// records reloads it.
pub(crate) fn live(prop: Prop, listeners: &[LiveListener]) -> Prop {
    prop.live(listeners.iter().cloned()).throttle(RECORDS_THROTTLE)
}

/// The listener of the user's unread count, which a notification broadcast to the user reloads.
pub(crate) fn notifications_listener(user: &Value) -> LiveListener {
    LiveListener::new(LiveChannel::private(user_channel(user)), [NOTIFICATION_EVENT])
}

/// Registers the panel's listeners, which broadcast a [`RecordsChanged`] for each write of the
/// panel at `path` once it commits.
pub(crate) fn listen(app: &mut Registrar, path: &str) {
    let path: Arc<str> = path.into();
    macro_rules! announce {
        ($($event:ty),*) => {
            $({
                let path = Arc::clone(&path);
                app.events().listen(move |event: Event<$event>| {
                    let changed = (event.panel == *path).then(|| RecordsChanged {
                        panel: event.panel.clone(),
                        resource: event.resource.clone(),
                        key: event.key.clone(),
                    });
                    announce(changed)
                });
            })*
        };
    }
    announce!(RecordCreated, RecordUpdated, RecordDeleted, ActionRan, BulkActionRan);
}

/// Broadcasts `changed` to every browser but the tab whose request wrote the record. A broadcast
/// that fails is reported, and the write, which committed, stands.
async fn announce(changed: Option<RecordsChanged>) {
    let Some(changed) = changed else {
        return;
    };
    if let Err(error) = broadcast::event(changed).to_others().await {
        laravel::report(error);
    }
}

/// The handler of the panel's `POST {panel}/broadcasting/auth`, which authorizes the panel's
/// channels.
pub(crate) fn channels<U: PanelUser>(panel: &Panel<U>) -> Channels {
    let mut channels = Channels::default();
    let prefix = format!("halogen.{}", panel_segment(&panel.path));
    channels.private(&format!("{prefix}.{{resource}}"), resource_channel_access::<U>);
    channels.private(&format!("{prefix}.{{resource}}.{{key}}"), record_channel_access::<U>);
    channels.private("halogen-user.{user}", user_channel_access::<U>);
    channels
}

/// Whether the user may subscribe to the channel of the resource whose segment is `resource`: when
/// its policy lets them list its records.
async fn resource_channel_access<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(resource): Params<String>,
) -> laravel::Result<bool> {
    match find(&panel, &resource) {
        Some(resource) => resource.can_view_any(&user).await,
        None => Ok(false),
    }
}

/// Whether the user may subscribe to the channel of a record: when they may open its View page, or
/// else its edit page, within their query scope.
async fn record_channel_access<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((resource, key)): Params<(String, String)>,
) -> laravel::Result<bool> {
    let Some(resource) = find(&panel, &resource) else {
        return Ok(false);
    };
    for page in [RecordPage::View, RecordPage::Edit] {
        if resource.owner(&user, &key, page).await.is_ok() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the user may subscribe to the channel of the notifications of the user whose key is
/// `user`: only to their own.
async fn user_channel_access<U: PanelUser>(
    Authenticated(user): Authenticated<U>,
    Params(key): Params<String>,
) -> laravel::Result<bool> {
    Ok(key_text(&serde_json::to_value(user.auth_id())?) == key)
}

/// The resource of the panel whose channel segment is `segment`.
fn find<'a, U>(panel: &'a Panel<U>, segment_of: &str) -> Option<&'a Arc<dyn Resource<U>>> {
    panel
        .resources
        .iter()
        .find(|resource| segment(resource.slug()) == segment_of)
}

/// How the browser connects to the panel's Reverb server, from the application's default broadcast
/// connection: none when it isn't Reverb's, or has no key, as in local development with `log`.
pub(crate) fn connection(config: &Config, path: &str) -> Option<schema::props::Broadcasting> {
    let broadcasting = &config.broadcasting;
    let laravel::config::broadcasting::ConnectionConfig::Reverb(reverb) =
        broadcasting.connections.get(&broadcasting.default)?
    else {
        return None;
    };
    if reverb.key.is_empty() {
        return None;
    }
    let (scheme, rest) = reverb.endpoint.split_once("://")?;
    let authority = rest.split('/').next().unwrap_or_default();
    let force_tls = scheme == "https";
    let default_port = if force_tls { 443 } else { 80 };
    // An IPv6 host is bracketed, as `[::1]:8080`.
    let (host, port) = match authority.strip_prefix('[') {
        Some(bracketed) => {
            let (host, after) = bracketed.split_once(']')?;
            (host, after.strip_prefix(':'))
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        },
    };
    let port = match port {
        Some(port) => port.parse().ok()?,
        None => default_port,
    };
    Some(schema::props::Broadcasting {
        key: reverb.key.clone(),
        ws_host: host.to_owned(),
        ws_port: port,
        force_tls,
        auth_endpoint: format!("{}/broadcasting/auth", path.trim_end_matches('/')),
    })
}

/// Whether `panel` broadcasts its writes to browsers that a Reverb connection reaches, whose lists
/// then refresh on its broadcasts rather than poll.
pub(crate) fn is_connected<U>(panel: &Panel<U>) -> bool {
    panel.broadcasting && connection(&laravel::config(), &panel.path).is_some()
}

/// The websocket origin of the panel's Reverb server, which its Content Security Policy allows the
/// page to connect to.
pub(crate) fn websocket_origin(connection: &schema::props::Broadcasting) -> String {
    let scheme = if connection.force_tls { "wss" } else { "ws" };
    let host = match connection.ws_host.contains(':') {
        true => format!("[{}]", connection.ws_host),
        false => connection.ws_host.clone(),
    };
    format!("{scheme}://{host}:{}", connection.ws_port)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn channels_name_the_panel_the_resource_and_the_record() {
        assert_eq!(resource_channel("/admin", "posts"), "halogen.admin.posts");
        assert_eq!(
            record_channel("/admin", "website/redirects", &json!(7)),
            "halogen.admin.website;redirects.7"
        );
        assert_eq!(record_channel("/", "posts", &json!("a1b2")), "halogen.root.posts.a1b2");
        assert_eq!(user_channel(&json!(42)), "halogen-user.42");
    }

    #[test]
    fn a_change_broadcasts_on_the_resource_and_on_the_record() {
        let changed = RecordsChanged {
            panel: "/admin".into(),
            resource: "posts".into(),
            key: json!(42),
        };
        let names: Vec<String> = changed
            .broadcast_on()
            .unwrap()
            .iter()
            .map(|channel| channel.name().to_owned())
            .collect();
        assert_eq!(names, ["halogen.admin.posts", "halogen.admin.posts.42"]);
        let spaced = RecordsChanged {
            key: json!("not a channel"),
            ..changed
        };
        assert_eq!(spaced.broadcast_on().unwrap().len(), 1, "a key a channel can't hold");
    }

    #[test]
    fn the_websocket_origin_follows_the_endpoint() {
        let connection = |tls, host: &str, port| schema::props::Broadcasting {
            key: "key".into(),
            ws_host: host.into(),
            ws_port: port,
            force_tls: tls,
            auth_endpoint: String::new(),
        };
        assert_eq!(
            websocket_origin(&connection(false, "localhost", 8080)),
            "ws://localhost:8080"
        );
        assert_eq!(
            websocket_origin(&connection(true, "ws.example.com", 443)),
            "wss://ws.example.com:443"
        );
        assert_eq!(websocket_origin(&connection(false, "::1", 8080)), "ws://[::1]:8080");
    }
}
