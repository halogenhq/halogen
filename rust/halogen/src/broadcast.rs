//! Realtime (D28): a panel that [broadcasts](crate::Panel::broadcasting) its writes tells every
//! other browser that has one of the resource's lists or the record open, and those refresh what
//! they show through a partial reload, so that each user's query scope and projection still run on
//! the server.
//!
//! The panel's own listeners hear its write events, [`RecordCreated`], [`RecordUpdated`],
//! [`RecordDeleted`], [`ActionRan`] and [`BulkActionRan`], once the write commits, and broadcast a
//! [`RecordsChanged`], which carries the IDs of the record and of its writer alone, to the browsers
//! of everyone but the tab that wrote it. The channels are private, and the panel authorizes them at
//! `POST {panel}/broadcasting/auth`, under its own middleware, and in a panel with tenants at
//! `POST {panel}/{tenant}/broadcasting/auth`, under the tenant that the endpoint identifies:
//!
//! | Channel | Who may subscribe |
//! |---|---|
//! | `halogen.{panel}.{resource}` | A user whom the resource's policy lets `view_any` |
//! | `halogen.{panel}.{resource}.{key}` | A user who may open the record's View page or edit it |
//! | `halogen-user.{key}` | The user whose key it is, for their notifications |
//! | A channel of the host's that a list follows ([`LiveEvent`]) | A user whom the policy of a resource whose list follows it lets `view_any` |
//!
//! The record's channel is also a presence channel, `presence-halogen.{panel}.{resource}.{key}`,
//! which the same users join from the record's edit page, as the [`PresenceMember`] that the others
//! see, and on which each form tells the others the field its user is in
//! ([`FieldFocus`](crate::schema::props::FieldFocus)). `{panel}` is the panel's path without its
//! slashes, as `admin`, after its domain when it has one, as `write.example.com;admin`, so that two
//! panels on two hosts that share a path broadcast apart, followed in a panel with tenants by the
//! segment of the tenant that the write was under, its slug in the panel's URLs, as `admin.forge`, so that a tenant's browsers hear their
//! own tenant's writes alone, and a user subscribes under a tenant that they belong to alone.
//! `{resource}` is the resource's slug, a cluster's `/` written `;`, and a record's `{key}` its
//! primary key, which stays the same when a save changes its route key. A record whose key holds a
//! dot, which would split it across the name's segments, or a character that a channel's name can't
//! hold, has no channel of its own.

use std::sync::Arc;

use laravel::broadcast::{self, Broadcast, Channel, Channels, Member};
use laravel::config::Config;
use laravel::container::Registrar;
use laravel::event::Event;
use laravel::inertia::{self, LiveChannel, LiveListener, Prop};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::{ActionRan, BulkActionRan, RecordCreated, RecordDeleted, RecordUpdated};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::RecordPage;
use crate::schema::props::PresenceMember;
use crate::tenancy::Segments;
use crate::{Panel, PanelId, Resource, schema};

/// The name that a database notification broadcast to its user arrives under, on their
/// [user channel](user_channel).
pub(crate) const NOTIFICATION_EVENT: &str = "halogen.notification";

/// How long a list gathers the changes that arrive before it refreshes or counts them, at most once
/// per interval, so that a bulk action's burst refreshes it once.
const RECORDS_THROTTLE: std::time::Duration = std::time::Duration::from_secs(2);

/// A panel wrote a record of one of its resources: it created, updated, deleted or ran an action on
/// it. It carries IDs alone, the record's and its writer's, never its values, since everyone on the
/// channel receives it, and each browser that shows the record reloads it under its user's policy.
///
/// It broadcasts on the resource's channel, `halogen.{panel}.{resource}`, and on the record's,
/// `halogen.{panel}.{resource}.{key}`, unless the record has no channel of its own, each under the
/// write's tenant in a panel with tenants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, laravel::event::Event)]
#[event(broadcast)]
pub struct RecordsChanged {
    /// The path of the panel, such as `/admin`, after its domain when it has one, as
    /// `write.example.com/admin`, which names its channels.
    pub panel: String,
    /// The segment of the tenant that the write was under, its slug in the panel's URLs, such as
    /// `forge`, in a panel with tenants.
    pub tenant: Option<String>,
    /// The resource's slug, such as `posts`.
    pub resource: String,
    /// The record's key, such as `42`.
    pub key: Value,
    /// The key of the user who wrote it, by whom a form that has the record open names them among
    /// those on the record's presence channel.
    pub actor: Value,
    /// Whether the write deleted the record, which a form that edits it can no longer save.
    pub deleted: bool,
}

impl Broadcast for RecordsChanged {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        let tenant = self.tenant.as_deref();
        let mut channels = vec![Channel::private(resource_channel(&self.panel, tenant, &self.resource))?];
        if let Some(record) = record_channel(&self.panel, tenant, &self.resource, &self.key) {
            channels.push(Channel::private(record)?);
        }
        Ok(channels)
    }
}

/// The name of the resource `slug`'s channel in the panel at `path`, under the tenant whose segment
/// is `tenant`, without its `private-` prefix.
pub(crate) fn resource_channel(path: &str, tenant: Option<&str>, slug: &str) -> String {
    format!("halogen.{}.{}", panel_segment(path, tenant), segment(slug))
}

/// The name of the channel of the record whose key is `key`, or `None` for a key that holds a dot,
/// which the channel's authorization would read as two segments, or a character that a channel's
/// name can't hold, such as a space.
pub(crate) fn record_channel(path: &str, tenant: Option<&str>, slug: &str, key: &Value) -> Option<String> {
    let key = key_text(key);
    let name = format!("{}.{key}", resource_channel(path, tenant, slug));
    (!key.contains('.') && Channel::private(name.clone()).is_ok()).then_some(name)
}

/// The name of the channel of the notifications of the user whose key is `key`, which every panel
/// they have open subscribes to.
pub(crate) fn user_channel(key: &Value) -> String {
    format!("halogen-user.{}", key_text(key))
}

/// The panel's part of its channels' names: its path without its slashes, `admin` for `/admin`, and
/// `root` for a panel at `/`, then under a tenant the tenant's segment, `admin.forge`.
pub(crate) fn panel_segment(path: &str, tenant: Option<&str>) -> String {
    let panel = match segment(path) {
        segment if segment.is_empty() => "root".to_owned(),
        segment => segment,
    };
    match tenant {
        Some(tenant) => format!("{panel}.{tenant}"),
        None => panel,
    }
}

/// `text` as one segment of a channel's name, which dots separate: without its outer slashes, and
/// with each inner one written `;`, which no slug holds.
pub(crate) fn segment(text: &str) -> String {
    text.trim_matches('/').replace('/', ";")
}

/// A key as its text, `42` rather than JSON's `"42"` for a key that is a string.
pub(crate) fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

/// The segment of a [`LiveEvent`]'s channel that holds the segment of the list's tenant.
const TENANT: &str = "{tenant}";

/// A broadcast event of the host's that refreshes a resource's list beside the panel's own writes, as
/// [`Table::live_on_channel`](crate::table::Table::live_on_channel) declares it: the event, under the
/// name that `#[derive(Event)]` gives it, and the private channel that the host broadcasts it on, whose
/// `{tenant}` segment is the segment of the list's tenant in a panel with tenants.
#[derive(Debug, Clone, Copy)]
pub struct LiveEvent {
    channel: &'static str,
    listen: fn(Channel) -> Vec<LiveListener>,
}

impl LiveEvent {
    pub(crate) fn new<E: Broadcast>(channel: &'static str) -> Self {
        Self {
            channel,
            listen: inertia::on_channel::<E>,
        }
    }

    /// The channel's name as the table declares it, such as `comments.{tenant}`.
    pub fn channel(&self) -> &'static str {
        self.channel
    }

    /// The listener of the event on its channel under the tenant whose segment is `tenant`.
    fn listeners(&self, tenant: Option<&str>) -> laravel::Result<Vec<LiveListener>> {
        let name = match tenant {
            Some(tenant) => self.channel.replace(TENANT, tenant),
            None => self.channel.to_owned(),
        };
        Ok((self.listen)(Channel::private(name)?))
    }
}

/// What keeps the panel from listening on `channel`, a [`LiveEvent`]'s, in a panel with tenants when
/// `has_tenants`, or `None`.
pub(crate) fn live_channel_problem(channel: &str, has_tenants: bool) -> Option<String> {
    if channel.starts_with("halogen.") || channel.starts_with("halogen-") {
        return Some(
            "which is a name of the panel's own channels: give the event a channel outside `halogen.` and \
             `halogen-`"
                .to_owned(),
        );
    }
    let mut has_tenant = false;
    for segment in channel.split('.') {
        match segment.strip_prefix('{').and_then(|name| name.strip_suffix('}')) {
            Some("tenant") if has_tenant => {
                return Some(format!("which holds `{TENANT}` twice: keep one"));
            }
            Some("tenant") => has_tenant = true,
            Some(name) => {
                return Some(format!(
                    "whose `{{{name}}}` the list can't fill: name it with fixed segments and `{TENANT}`"
                ));
            }
            None if Channel::public(segment).is_err() => {
                return Some(
                    "which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, \
                     joined by dots"
                        .to_owned(),
                );
            }
            None => {}
        }
    }
    match (has_tenants, has_tenant) {
        (true, false) => Some(format!(
            "which every tenant's lists would share: add the tenant's segment, as `{channel}.{TENANT}`"
        )),
        (false, true) => Some(format!("whose `{TENANT}` a panel without tenants has none of: drop it")),
        _ => None,
    }
}

/// The listeners of a list's live props for the panel at `path`: the resource's channel under the
/// tenant whose segment is `tenant`, on which each write of its records arrives.
fn records_listeners(path: &str, tenant: Option<&str>, slug: &str) -> laravel::Result<Vec<LiveListener>> {
    Ok(inertia::on_channel::<RecordsChanged>(Channel::private(
        resource_channel(path, tenant, slug),
    )?))
}

/// The listeners of the props that follow `resource`'s records for the panel at `path`, under the
/// tenant whose segment is `tenant`: the resource's channel, on which the panel's writes of its records
/// arrive, and the channels of the host's events that its list follows.
pub(crate) fn resource_listeners<U>(
    path: &str,
    tenant: Option<&str>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<LiveListener>> {
    let mut listeners = records_listeners(path, tenant, resource.identity().slug())?;
    for event in resource.schema().live_events() {
        listeners.extend(event.listeners(tenant)?);
    }
    Ok(listeners)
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

/// The edit page's `record` prop, live on the channel of the record whose primary key is `key` in a
/// panel that broadcasts, and the name of the record's presence channel, which the page's `presence`
/// prop carries, under the request's tenant. The channel is named by the primary key that the write
/// events carry, rather than by the route key of the page's URL, which a save may change. The form
/// reloads the record itself on each write that another browser makes, so the prop has no throttle.
pub(crate) fn edit_record<U>(panel: &AnyPanel<U>, slug: &str, key: &Value, record: Value) -> (Prop, Option<String>) {
    let prop = Prop::value(record);
    // A record without a channel of its own, which no broadcast reaches either, isn't live.
    let tenant = crate::tenancy::current_segment();
    match record_channel(&panel.channel_path(), tenant.as_deref(), slug, key)
        .map(|name| (Channel::private(name.clone()), name))
    {
        Some((Ok(channel), name)) if is_connected(panel) => {
            (prop.live(inertia::on_channel::<RecordsChanged>(channel)), Some(name))
        }
        _ => (prop, None),
    }
}

/// Registers the listeners of `panel`, which broadcast a [`RecordsChanged`] for each of its writes once
/// it commits, under the tenant of the request that wrote it: the writes of the panel's path that the
/// panel itself made, which the context of the request or the job that wrote them names, rather than
/// another panel at the same path on another host.
pub(crate) fn listen<U>(app: &mut Registrar, panel: &AnyPanel<U>) {
    let panel: Arc<(String, String, String)> = Arc::new((panel.path.to_string(), panel.name(), panel.channel_path()));
    macro_rules! announce {
        ($($event:ty => $deleted:literal),*) => {
            $({
                let panel = Arc::clone(&panel);
                app.events().listen(move |event: Event<$event>| {
                    let (path, name, channel_path) = &*panel;
                    let is_own = event.panel == *path
                        && crate::panel::current_name().is_some_and(|current| current == *name);
                    let changed = is_own.then(|| RecordsChanged {
                        panel: channel_path.clone(),
                        tenant: crate::tenancy::current_segment(),
                        resource: event.resource.clone(),
                        key: event.key.clone(),
                        actor: event.actor.clone(),
                        deleted: $deleted,
                    });
                    announce(changed)
                });
            })*
        };
    }
    announce!(
        RecordCreated => false,
        RecordUpdated => false,
        RecordDeleted => true,
        ActionRan => false,
        BulkActionRan => false
    );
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
/// channels, and in a panel with tenants of `POST {panel}/{tenant}/broadcasting/auth` too, which
/// authorizes the channels of the tenant that it identified.
pub(crate) fn channels<U: PanelUser, I: PanelId>(panel: &Panel<U, I>) -> Channels {
    let mut channels = Channels::default();
    let tenant = panel.tenancy.is_enabled().then_some("{tenant}");
    let prefix = format!("halogen.{}", panel_segment(&panel.channel_path(), tenant));
    channels.private(&format!("{prefix}.{{resource}}"), resource_channel_access::<U, I>);
    channels.private(&format!("{prefix}.{{resource}}.{{key}}"), record_channel_access::<U, I>);
    channels.presence(&format!("{prefix}.{{resource}}.{{key}}"), record_presence::<U, I>);
    channels.private("halogen-user.{user}", user_channel_access::<U>);
    channels.private(
        &crate::collaboration::sync::channel(&panel.channel_path(), tenant, "{resource}", "{key}", "{field}"),
        crate::collaboration::sync::channel_access::<U, I>,
    );
    let mut followed: Vec<&'static str> = panel
        .resources
        .iter()
        .flat_map(|resource| resource.schema().live_events().iter().map(LiveEvent::channel))
        .collect();
    followed.sort_unstable();
    followed.dedup();
    for channel in followed {
        channels.private(
            channel,
            move |panel: Inject<Panel<U, I>>, user: Authenticated<U>, tenant: Params<ChannelTenant>| {
                live_channel_access(panel, user, tenant, channel)
            },
        );
    }
    channels
}

/// The tenant whose segment a channel's name holds, `{tenant}`, in a panel with tenants.
#[derive(Debug, Deserialize)]
pub(crate) struct ChannelTenant {
    #[serde(default)]
    tenant: Option<String>,
}

impl ChannelTenant {
    /// Whether the channel is under the tenant that the endpoint's `{panel}/{tenant}` identified, which
    /// the user belongs to, or under none in a panel without tenants. The panel's own endpoint
    /// identifies no tenant, so it authorizes no tenant's channel.
    pub(crate) fn is_current(&self) -> bool {
        self.tenant == crate::tenancy::current_segment()
    }
}

/// Whether the user may subscribe to the channel of the resource whose segment is `resource`: when
/// its policy lets them list its records. A page with a discussion has a channel of the same form,
/// which the users who may open the page subscribe to.
async fn resource_channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments(resource)): Params<Segments<String>>,
) -> laravel::Result<bool> {
    if !tenant.is_current() {
        return Ok(false);
    }
    if let Some(resource) = find(&panel, &resource) {
        return resource.authorization().can_view_any(Some(&user)).await;
    }
    match panel.pages.iter().find(|page| segment(page.slug()) == resource) {
        Some(page) if page.has_discussions() => page.can_access(&user).await,
        _ => Ok(false),
    }
}

/// Whether the user may subscribe to `channel`, a channel of the host's that lists follow: when the
/// policy of a resource whose list follows it lets them list its records.
async fn live_channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    channel: &'static str,
) -> laravel::Result<bool> {
    if !tenant.is_current() {
        return Ok(false);
    }
    for resource in &panel.resources {
        if resource
            .schema()
            .live_events()
            .iter()
            .any(|event| event.channel == channel)
            && resource.authorization().can_view_any(Some(&user)).await?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the user may subscribe to the channel of a record, which its primary key names: when they
/// may open its View page, or else its edit page, within their query scope.
async fn record_channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments((resource, key))): Params<Segments<(String, String)>>,
) -> laravel::Result<bool> {
    Ok(tenant.is_current() && may_open(&panel, &user, &resource, &key).await?)
}

/// The user as the others on a record's presence channel see them, when they may subscribe to the
/// record's channel: their key, name and avatar as the panel shows them.
async fn record_presence<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments((resource, key))): Params<Segments<(String, String)>>,
) -> laravel::Result<Option<Member>> {
    if !tenant.is_current() || !may_open(&panel, &user, &resource, &key).await? {
        return Ok(None);
    }
    let shown = crate::http::middleware::panel_user(&panel, &user, &serde_json::to_value(&user)?)?;
    let member = PresenceMember {
        id: shown.id,
        name: shown.name,
        avatar_url: shown.avatar_url,
    };
    Ok(Some(Member::new(key_text(&member.id), member)?))
}

/// Whether `user` may open the record whose primary key is `key` of the resource whose segment is
/// `resource`: its View page, or else its edit page, within their query scope.
async fn may_open<U: PanelUser>(panel: &AnyPanel<U>, user: &U, resource: &str, key: &str) -> laravel::Result<bool> {
    let Some(resource) = find(panel, resource) else {
        return Ok(false);
    };
    let Some(route_key) = resource.identity().route_key_of(user, key).await? else {
        return Ok(false);
    };
    for page in [RecordPage::View, RecordPage::Edit] {
        if resource.authorization().owner(user, &route_key, page).await.is_ok() {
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
fn find<'a, U>(panel: &'a AnyPanel<U>, segment_of: &str) -> Option<&'a Arc<dyn Resource<U>>> {
    panel
        .resources
        .iter()
        .find(|resource| segment(resource.identity().slug()) == segment_of)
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
pub(crate) fn is_connected<U>(panel: &AnyPanel<U>) -> bool {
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
    fn channels_name_the_panel_the_tenant_the_resource_and_the_record() {
        assert_eq!(resource_channel("/admin", None, "posts"), "halogen.admin.posts");
        assert_eq!(
            record_channel("/admin", None, "website/redirects", &json!(7)).as_deref(),
            Some("halogen.admin.website;redirects.7")
        );
        assert_eq!(
            record_channel("/", None, "posts", &json!("a1b2")).as_deref(),
            Some("halogen.root.posts.a1b2")
        );
        assert_eq!(
            record_channel("/admin", Some("forge"), "posts", &json!(42)).as_deref(),
            Some("halogen.admin.forge.posts.42")
        );
        assert_eq!(
            record_channel("/admin", None, "media", &json!("crowd.jpg")),
            None,
            "a dot splits the key"
        );
        assert_eq!(
            record_channel("/admin", None, "media", &json!("a crowd")),
            None,
            "a channel holds no space"
        );
        assert_eq!(user_channel(&json!(42)), "halogen-user.42");
        assert_eq!(
            record_channel("write.example.com/admin", None, "posts", &json!(7)).as_deref(),
            Some("halogen.write.example.com;admin.posts.7"),
            "a panel on a host of its own"
        );
        assert_eq!(
            resource_channel("write.example.com", None, "posts"),
            "halogen.write.example.com.posts"
        );
    }

    #[test]
    fn a_change_broadcasts_on_the_resource_and_on_the_record() {
        let changed = RecordsChanged {
            panel: "/admin".into(),
            tenant: None,
            resource: "posts".into(),
            key: json!(42),
            actor: json!(7),
            deleted: false,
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
            ..changed.clone()
        };
        assert_eq!(spaced.broadcast_on().unwrap().len(), 1, "a key a channel can't hold");
        let under = RecordsChanged {
            tenant: Some("forge".into()),
            ..spaced
        };
        assert_eq!(under.broadcast_on().unwrap()[0].name(), "halogen.admin.forge.posts");
        let dotted = RecordsChanged {
            key: json!("crowd.jpg"),
            ..changed
        };
        assert_eq!(dotted.broadcast_on().unwrap().len(), 1, "a key that a dot splits");
    }

    #[test]
    fn a_followed_event_listens_on_its_channel_under_the_tenant() {
        let event = LiveEvent::new::<RecordsChanged>("comments.{tenant}");
        let listeners = event.listeners(Some("forge")).unwrap();
        assert_eq!(listeners.len(), 1);
        assert_eq!(listeners[0].channel, LiveChannel::private("comments.forge"));
        assert_eq!(listeners[0].events, ["RecordsChanged"]);
        let fixed = LiveEvent::new::<RecordsChanged>("storefront.orders")
            .listeners(None)
            .unwrap();
        assert_eq!(fixed[0].channel, LiveChannel::private("storefront.orders"));
    }

    #[test]
    fn a_followed_channel_is_the_hosts_and_names_the_tenant_alone() {
        assert_eq!(live_channel_problem("comments.{tenant}", true), None);
        assert_eq!(live_channel_problem("storefront.orders", false), None);
        let problem = |channel, has_tenants| live_channel_problem(channel, has_tenants).unwrap();
        assert!(problem("halogen.admin.posts", false).contains("the panel's own channels"));
        assert!(problem("halogen-user.{tenant}", true).contains("the panel's own channels"));
        assert!(problem("comments", true).contains("add the tenant's segment, as `comments.{tenant}`"));
        assert!(problem("comments.{tenant}", false).contains("a panel without tenants has none of"));
        assert!(problem("posts.{post}.comments", false).contains("whose `{post}` the list can't fill"));
        assert!(problem("comments.{tenant}.{tenant}", true).contains("twice"));
        assert!(problem("comments..new", false).contains("isn't a channel's name"));
        assert!(problem("comments/new", false).contains("isn't a channel's name"));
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
