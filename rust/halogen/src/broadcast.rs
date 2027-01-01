//! Realtime (D28): a panel that [broadcasts](crate::Panel::broadcasting) its writes tells every
//! other browser that has one of the resource's lists or the record open, and those refresh what
//! they show through a partial reload, so that each user's query scope and projection still run on
//! the server.
//!
//! The panel's own listeners hear its write events, [`RecordCreated`], [`RecordUpdated`],
//! [`RecordDeleted`], [`ActionRan`] and [`BulkActionRan`], once the write commits, and broadcast a
//! [`RecordsChanged`], which carries the IDs of the record and of its writer alone, to the browsers
//! of everyone but the tab that wrote it. A run on many records, a chunk of an import and a reorder
//! broadcast one for each hundred records. The channels are private, and the panel authorizes them at
//! `POST {panel}/broadcasting/auth`, under its own middleware, and in a panel with tenants at
//! `POST {panel}/{tenant}/broadcasting/auth`, under the tenant that the endpoint identifies:
//!
//! | Channel | Who may subscribe |
//! |---|---|
//! | `halogen.{panel}.{resource}` | A user whom the resource's policy lets `view_any` |
//! | `halogen.{panel}.{resource}.{key}` | A user who may open the record's View page or edit it |
//! | `halogen-user.{key}`, or `halogen-user.{type}.{key}` when the application's panels have two user types | The user whose key it is, for their notifications |
//! | `halogen-navigation.{panel}` | Anyone whom the panel admits, whose browser reloads its badges on `halogen.navigation-badges` |
//! | A channel of the host's that a list follows ([`LiveEvent`]) | A user whom the policy of a resource whose list follows it lets `view_any` |
//!
//! The record's channel is also a presence channel, `presence-halogen.{panel}.{resource}.{key}`,
//! which the same users join from the record's edit page, as the [`PresenceMember`] that the others
//! see, and on which each form tells the others the field its user is in
//! ([`FieldFocus`](crate::schema::props::FieldFocus)). A write of a resource that has a navigation
//! badge also tells the panel's navigation channel, with nothing in it, so that each browser reloads
//! its badges under its own user's checks however many badges it shows, and one authorization
//! serves them all. `{panel}` is the panel's path without its
//! slashes, as `admin`, after its domain when it has one, as `write.example.com;admin`, so that two
//! panels on two hosts that share a path broadcast apart, followed in a panel with tenants by the
//! segment of the tenant that the write was under, its slug in the panel's URLs, as `admin.forge`,
//! so that a tenant's browsers hear their own tenant's writes alone, and a user subscribes under a
//! tenant that they belong to alone.
//! `{resource}` is the resource's slug, a cluster's `/` written `;`, and a record's `{key}` its
//! primary key, which stays the same when a save changes its route key. A record whose key holds a
//! dot, which would split it across the name's segments, or a character that a channel's name can't
//! hold, has no channel of its own.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use laravel::broadcast::{self, Broadcast, Channel, Channels, Member};
use laravel::config::Config;
use laravel::container::Registrar;
use laravel::context::Context;
use laravel::event::Event;
use laravel::inertia::{self, LiveChannel, LiveListener, Prop};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::events::{ActionRan, BulkActionRan, RecordCreated, RecordDeleted, RecordUpdated};
use crate::macro_support::enqueue;
use crate::panel::AnyPanel;
use crate::schema::props::PresenceMember;
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser, Resource, schema};

pub(crate) const NOTIFICATION_EVENT: &str = "halogen.notification";

const NAVIGATION_EVENT: &str = "halogen.navigation-badges";

// A bulk action's burst refreshes the list once.
const RECORDS_THROTTLE: std::time::Duration = std::time::Duration::from_secs(2);

const EVENT_RECORDS: usize = 100;

// Reverb refuses a request over 10,000 bytes, which holds each record's channel and its key.
const EVENT_BYTES: usize = 9_000;

/// A panel wrote records of one of its resources: it created, updated, deleted or ran an action on
/// them. It carries IDs alone, the records' and their writer's, never their values, since everyone on
/// the channel receives it, and each browser that shows one reloads it under its user's policy.
///
/// A single write broadcasts its record at once. A bulk action's run, a chunk of an import and a
/// reorder broadcast their records together, up to a hundred in each event, each record once.
///
/// It broadcasts on the resource's channel, `halogen.{panel}.{resource}`, and on that of each record,
/// `halogen.{panel}.{resource}.{key}`, unless the record has no channel of its own, each under the
/// writes' tenant in a panel with tenants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, laravel::event::Event)]
#[event(broadcast)]
#[non_exhaustive]
pub struct RecordsChanged {
    /// The path of the panel, such as `/admin`, after its domain when it has one, as
    /// `write.example.com/admin`, which names its channels.
    pub panel: String,
    /// The segment of the tenant that the writes were under, its slug in the panel's URLs, such as
    /// `forge`, in a panel with tenants.
    pub tenant: Option<String>,
    /// The resource's slug, such as `posts`.
    pub resource: String,
    /// The records' primary keys, such as `42`.
    pub keys: Vec<Value>,
    /// The key of the user who wrote them, by whom a form that has a record open names them among
    /// those on the record's presence channel.
    pub actor: Value,
    /// Whether the writes deleted the records, which a form that edits one can no longer save.
    pub deleted: bool,
}

impl Broadcast for RecordsChanged {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        let mut channels = vec![Channel::private(resource_channel(
            &self.panel,
            self.tenant.as_deref(),
            &self.resource,
        ))?];
        for record in self.keys.iter().filter_map(|key| self.record_channel(key)) {
            channels.push(Channel::private(record)?);
        }
        Ok(channels)
    }
}

impl RecordsChanged {
    fn record_channel(&self, key: &Value) -> Option<String> {
        record_channel(&self.panel, self.tenant.as_deref(), &self.resource, key)
    }

    // The record's part of Reverb's request, which holds the payload as text and so quotes its key twice.
    fn size_of(&self, key: &Value) -> usize {
        let channel = self
            .record_channel(key)
            .map_or(0, |channel| channel.len() + r#""private-","#.len());
        key_text(key).len() + r#"\"\","#.len() + channel
    }
}

// What a run wrote: the records, and the panel and tenant whose navigation it tells when one had a badge.
#[derive(Default)]
struct Written {
    changes: Vec<RecordsChanged>,
    badges: Option<Navigation>,
}

#[derive(Clone)]
struct Navigation {
    panel: String,
    tenant: Option<String>,
}

// The listeners of a write run in a task of their own once it commits, under the context of the request or the job.
type Gathering = Arc<Mutex<Option<Written>>>;

#[laravel::once]
async fn gathering() -> Gathering {
    Gathering::default()
}

fn written_of(gathering: &Gathering) -> MutexGuard<'_, Option<Written>> {
    gathering.lock().unwrap_or_else(PoisonError::into_inner)
}

struct OpenGathering(Gathering);

impl OpenGathering {
    fn end(&self) -> Written {
        let written = written_of(&self.0).take().unwrap_or_default();
        Written {
            changes: events_of(written.changes),
            badges: written.badges,
        }
    }
}

// A browser that leaves drops the run halfway, whose writes until then are told too.
impl Drop for OpenGathering {
    fn drop(&mut self) {
        let written = self.end();
        if written.changes.is_empty() || Context::current().is_none() {
            return;
        }
        if let Err(error) = laravel::task::background(async move {
            send(written).await;
            Ok(())
        }) {
            laravel::report(error);
        }
    }
}

/// Runs `run`, whose writes the other browsers hear of together once it ends, even when it fails halfway.
pub(crate) async fn gathered<T>(run: impl Future<Output = T>) -> T {
    let gathering = gathering().await;
    if written_of(&gathering).is_some() {
        return run.await;
    }
    *written_of(&gathering) = Some(Written::default());
    let gathering = OpenGathering(gathering);
    let ran = run.await;
    // In a task, which goes on when the browser leaves meanwhile.
    if let Err(error) = laravel::task::spawn(send(gathering.end())).await {
        laravel::report(error);
    }
    ran
}

// A run is one user's, under one panel and tenant.
fn gather(changes: &mut Vec<RecordsChanged>, changed: RecordsChanged) {
    let beside = changes
        .iter_mut()
        .find(|change| change.resource == changed.resource && change.deleted == changed.deleted);
    match beside {
        Some(change) => change.keys.extend(changed.keys),
        None => changes.push(changed),
    }
}

// Each record is in one event: in a delete's, rather than that of the action that deleted it.
fn events_of(changes: Vec<RecordsChanged>) -> Vec<RecordsChanged> {
    let (deleted, changed): (Vec<_>, Vec<_>) = changes.into_iter().partition(|change| change.deleted);
    let mut told = HashSet::new();
    let mut events = Vec::new();
    for mut event in deleted.into_iter().chain(changed) {
        let mut size = 0;
        for key in std::mem::take(&mut event.keys) {
            if !told.insert((event.resource.clone(), key_text(&key))) {
                continue;
            }
            let key_size = event.size_of(&key);
            if event.keys.len() == EVENT_RECORDS || size + key_size > EVENT_BYTES {
                events.push(event.clone());
                event.keys.clear();
                size = 0;
            }
            size += key_size;
            event.keys.push(key);
        }
        if !event.keys.is_empty() {
            events.push(event);
        }
    }
    events
}

// A broadcast that fails is reported, and the writes, which committed, stand.
async fn send(written: Written) {
    for event in written.changes {
        if let Err(error) = enqueue(broadcast::event(event).to_others()).await {
            laravel::report(error);
        }
    }
    if let Some(Navigation { panel, tenant }) = written.badges {
        let told = broadcast::private(navigation_channel(&panel, tenant.as_deref()))
            .send(NAVIGATION_EVENT, json!({}))
            .to_others();
        if let Err(error) = enqueue(told).await {
            laravel::report(error);
        }
    }
}

pub(crate) fn resource_channel(path: &str, tenant: Option<&str>, slug: &str) -> String {
    format!("halogen.{}.{}", panel_segment(path, tenant), segment(slug))
}

// A channel's authorization would read a dot as two segments, and its name can't hold a space.
pub(crate) fn record_channel(path: &str, tenant: Option<&str>, slug: &str, key: &Value) -> Option<String> {
    let key = key_text(key);
    let name = format!("{}.{key}", resource_channel(path, tenant, slug));
    (!key.contains('.') && Channel::private(name.clone()).is_ok()).then_some(name)
}

pub(crate) async fn user_channel<U: 'static>(key: &Value) -> String {
    user_channel_of(crate::panel::user_type::<U>().await.as_deref(), key)
}

// Two user types may each have a user of one key.
pub(crate) fn user_channel_of(user_type: Option<&str>, key: &Value) -> String {
    let key = key_text(key);
    match user_type {
        Some(user_type) => format!("halogen-user.{user_type}.{key}"),
        None => format!("halogen-user.{key}"),
    }
}

pub(crate) fn navigation_channel(path: &str, tenant: Option<&str>) -> String {
    format!("halogen-navigation.{}", panel_segment(path, tenant))
}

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

pub(crate) fn segment(text: &str) -> String {
    text.trim_matches('/').replace('/', ";")
}

pub(crate) fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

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

    fn listeners(&self, tenant: Option<&str>) -> laravel::Result<Vec<LiveListener>> {
        let name = match tenant {
            Some(tenant) => self.channel.replace(TENANT, tenant),
            None => self.channel.to_owned(),
        };
        Ok((self.listen)(Channel::private(name)?))
    }
}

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

fn records_listeners(path: &str, tenant: Option<&str>, slug: &str) -> laravel::Result<Vec<LiveListener>> {
    Ok(inertia::on_channel::<RecordsChanged>(Channel::private(
        resource_channel(path, tenant, slug),
    )?))
}

pub(crate) fn resource_listeners<U>(
    path: &str,
    tenant: Option<&str>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<LiveListener>> {
    let mut listeners = records_listeners(path, tenant, resource.identity().slug())?;
    listeners.extend(host_listeners(tenant, resource)?);
    Ok(listeners)
}

// The host's events that the resource's list follows, on the host's channels.
pub(crate) fn host_listeners<U>(
    tenant: Option<&str>,
    resource: &dyn Resource<U>,
) -> laravel::Result<Vec<LiveListener>> {
    let mut listeners = Vec::new();
    for event in resource.schema().live_events() {
        listeners.extend(event.listeners(tenant)?);
    }
    Ok(listeners)
}

pub(crate) fn navigation_listener(path: &str, tenant: Option<&str>) -> LiveListener {
    LiveListener::new(
        LiveChannel::private(navigation_channel(path, tenant)),
        [NAVIGATION_EVENT],
    )
}

pub(crate) fn live(prop: Prop, listeners: &[LiveListener]) -> Prop {
    prop.live(listeners.iter().cloned()).throttle(RECORDS_THROTTLE)
}

pub(crate) async fn notifications_listener<U: 'static>(user: &Value) -> LiveListener {
    LiveListener::new(
        LiveChannel::private(user_channel::<U>(user).await),
        [NOTIFICATION_EVENT],
    )
}

// By the primary key that the write events carry: a save may change the route key in the page's URL.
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

// The writes that the panel itself made, not those of another panel at the same path on another host.
pub(crate) fn listen<U>(app: &mut Registrar, panel: &AnyPanel<U>) {
    // The resources whose writes the navigation's badges count, as the badges' own listeners find them.
    let badged: HashSet<String> = panel
        .resources
        .iter()
        .filter(|resource| {
            resource.navigation().should_register_navigation() && resource.navigation().has_navigation_badge()
        })
        .map(|resource| resource.identity().slug().to_owned())
        .collect();
    let panel: Arc<(String, String, String, HashSet<String>)> =
        Arc::new((panel.path.to_string(), panel.name(), panel.channel_path(), badged));
    macro_rules! announce {
        ($($event:ty => $deleted:literal),*) => {
            $({
                let panel = Arc::clone(&panel);
                app.events().listen(move |event: Event<$event>| {
                    let (path, name, channel_path, badged) = &*panel;
                    let is_own = event.panel == *path
                        && crate::panel::current_name().is_some_and(|current| current == *name);
                    let changed = is_own.then(|| RecordsChanged {
                        panel: channel_path.clone(),
                        tenant: crate::tenancy::current_segment(),
                        resource: event.resource.clone(),
                        keys: vec![event.key.clone()],
                        actor: event.actor.clone(),
                        deleted: $deleted,
                    });
                    let badges = badged.contains(&event.resource);
                    announce(changed, badges)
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

async fn announce(changed: Option<RecordsChanged>, badges: bool) {
    let Some(changed) = changed else {
        return;
    };
    let badges = badges.then(|| Navigation {
        panel: changed.panel.clone(),
        tenant: changed.tenant.clone(),
    });
    let gathering = gathering().await;
    if let Some(written) = &mut *written_of(&gathering) {
        gather(&mut written.changes, changed);
        written.badges = written.badges.take().or(badges);
        return;
    }
    send(Written {
        changes: vec![changed],
        badges,
    })
    .await;
}

pub(crate) fn channels<U: PanelUser, I: PanelId>(panel: &Panel<U, I>) -> Channels {
    let mut channels = Channels::default();
    let tenant = panel.tenancy.is_enabled().then_some("{tenant}");
    let prefix = format!("halogen.{}", panel_segment(&panel.channel_path(), tenant));
    channels.private(&format!("{prefix}.{{resource}}"), resource_channel_access::<U, I>);
    channels.private(&format!("{prefix}.{{resource}}.{{key}}"), record_channel_access::<U, I>);
    channels.presence(&format!("{prefix}.{{resource}}.{{key}}"), record_presence::<U, I>);
    // Which of the two the application's user types take is known once every panel booted.
    channels.private("halogen-user.{user}", user_channel_access::<U>);
    channels.private("halogen-user.{type}.{user}", typed_user_channel_access::<U>);
    channels.private(
        &navigation_channel(&panel.channel_path(), tenant),
        navigation_channel_access::<U>,
    );
    channels.private(
        &crate::collaboration::sync::channel(&panel.channel_path(), tenant, "{resource}", "{key}", "{field}"),
        crate::collaboration::sync::channel_access::<U, I>,
    );
    let mut followed: Vec<&'static str> = panel
        .resources
        .iter()
        .flat_map(|resource| followed_events(&**resource).map(LiveEvent::channel))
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

// What the resource's list and its lenses follow, which the same users open.
fn followed_events<U>(resource: &dyn Resource<U>) -> impl Iterator<Item = &LiveEvent> {
    let lenses = resource.navigation().lenses().iter();
    resource
        .schema()
        .live_events()
        .iter()
        .chain(lenses.flat_map(|lens| lens.table().live_events()))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ChannelTenant {
    #[serde(default)]
    tenant: Option<String>,
}

impl ChannelTenant {
    // The panel's own endpoint identifies no tenant, so it authorizes no tenant's channel.
    pub(crate) fn is_current(&self) -> bool {
        self.tenant == crate::tenancy::current_segment()
    }
}

async fn resource_channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments(resource)): Params<Segments<String>>,
) -> laravel::Result<bool> {
    if !tenant.is_current() {
        return Ok(false);
    }
    // Nested channels name the parent as well. Resolve the same scoped resource as the list.
    if let Ok(resource) = panel.resource_at(&user, &resource.replace(';', "/")).await {
        return resource.authorization().can_view_any(Some(&user)).await;
    }
    match panel.pages.iter().find(|page| segment(page.slug()) == resource) {
        Some(page) if page.has_discussions() => page.can_access(&user).await,
        _ => Ok(false),
    }
}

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
        if followed_events(&**resource).any(|event| event.channel == channel)
            && resource.authorization().can_view_any(Some(&user)).await?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn record_channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments((resource, key))): Params<Segments<(String, String)>>,
) -> laravel::Result<bool> {
    Ok(tenant.is_current() && may_open(&panel, &user, &resource, &key).await?)
}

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

async fn may_open<U: PanelUser>(panel: &AnyPanel<U>, user: &U, resource: &str, key: &str) -> laravel::Result<bool> {
    let Ok(resource) = panel.resource_at(user, &resource.replace(';', "/")).await else {
        return Ok(false);
    };
    // A store's rows, which have no morph name, have one key, by which `owner` finds them.
    let route_key = match resource.identity().morph_name() {
        Some(_) => resource.reads().route_key_of(user, key).await?,
        None => Some(key.to_owned()),
    };
    let Some(route_key) = route_key else {
        return Ok(false);
    };
    for page in [
        crate::ResourcePage::View(route_key.as_str()),
        crate::ResourcePage::Edit(&route_key),
    ] {
        if resource.authorization().owner(user, page).await.is_ok() {
            return Ok(true);
        }
    }
    Ok(false)
}

// The endpoint admits the panel's users alone, under a tenant its members alone, and each badge counts under its user's
// checks when the browser reloads them.
async fn navigation_channel_access<U: PanelUser>(
    Authenticated(_): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
) -> laravel::Result<bool> {
    Ok(tenant.is_current())
}

async fn user_channel_access<U: PanelUser>(
    Authenticated(user): Authenticated<U>,
    Params(key): Params<String>,
) -> laravel::Result<bool> {
    may_hear(&user, None, &key).await
}

async fn typed_user_channel_access<U: PanelUser>(
    Authenticated(user): Authenticated<U>,
    Params((user_type, key)): Params<(String, String)>,
) -> laravel::Result<bool> {
    may_hear(&user, Some(&user_type), &key).await
}

async fn may_hear<U: PanelUser>(user: &U, user_type: Option<&str>, key: &str) -> laravel::Result<bool> {
    let is_theirs = key_text(&serde_json::to_value(user.auth_id())?) == key;
    Ok(is_theirs && crate::panel::user_type::<U>().await.as_deref() == user_type)
}

// None for another connection, or for one without a key, as `log` in local development.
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

pub(crate) fn is_connected<U>(panel: &AnyPanel<U>) -> bool {
    panel.http.broadcasting && connection(&laravel::config(), &panel.path).is_some()
}

pub(crate) fn websocket_origin(connection: &schema::props::Broadcasting) -> String {
    let scheme = if connection.force_tls { "wss" } else { "ws" };
    let host = if connection.ws_host.contains(':') {
        format!("[{}]", connection.ws_host)
    } else {
        connection.ws_host.clone()
    };
    format!("{scheme}://{host}:{}", connection.ws_port)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use laravel::broadcast::BroadcastFake;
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
        assert_eq!(user_channel_of(None, &json!(42)), "halogen-user.42");
        assert_eq!(
            user_channel_of(Some("customer"), &json!(42)),
            "halogen-user.customer.42"
        );
        assert_eq!(navigation_channel("/admin", None), "halogen-navigation.admin");
        assert_eq!(
            navigation_channel("/admin", Some("forge")),
            "halogen-navigation.admin.forge"
        );
        assert_eq!(navigation_channel("/", None), "halogen-navigation.root");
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
    fn a_change_broadcasts_on_the_resource_and_on_each_record() {
        let changed = RecordsChanged {
            panel: "/admin".into(),
            tenant: None,
            resource: "posts".into(),
            keys: vec![json!(42), json!(43)],
            actor: json!(7),
            deleted: false,
        };
        let names: Vec<String> = changed
            .broadcast_on()
            .unwrap()
            .iter()
            .map(|channel| channel.name().to_owned())
            .collect();
        assert_eq!(
            names,
            [
                "halogen.admin.posts",
                "halogen.admin.posts.42",
                "halogen.admin.posts.43"
            ]
        );
        let spaced = RecordsChanged {
            keys: vec![json!("not a channel")],
            ..changed.clone()
        };
        assert_eq!(spaced.broadcast_on().unwrap().len(), 1, "a key a channel can't hold");
        let under = RecordsChanged {
            tenant: Some("forge".into()),
            ..spaced
        };
        assert_eq!(under.broadcast_on().unwrap()[0].name(), "halogen.admin.forge.posts");
        let dotted = RecordsChanged {
            keys: vec![json!("crowd.jpg")],
            ..changed
        };
        assert_eq!(dotted.broadcast_on().unwrap().len(), 1, "a key that a dot splits");
    }

    fn writes(resource: &str, deleted: bool, keys: impl IntoIterator<Item = Value>) -> RecordsChanged {
        RecordsChanged {
            panel: "/admin".into(),
            tenant: None,
            resource: resource.into(),
            keys: keys.into_iter().collect(),
            actor: json!(3),
            deleted,
        }
    }

    fn events(writes: impl IntoIterator<Item = RecordsChanged>) -> Vec<RecordsChanged> {
        let mut changes = Vec::new();
        for changed in writes {
            gather(&mut changes, changed);
        }
        events_of(changes)
    }

    #[test]
    fn a_run_tells_of_a_hundred_records_in_each_event() {
        let told = events((1..=250).map(|key| writes("posts", false, [json!(key)])));
        assert_eq!(
            told,
            [
                writes("posts", false, (1..=100).map(|key| json!(key))),
                writes("posts", false, (101..=200).map(|key| json!(key))),
                writes("posts", false, (201..=250).map(|key| json!(key))),
            ]
        );
    }

    #[test]
    fn a_run_tells_of_each_record_once_and_of_a_deleted_one_as_deleted() {
        // A bulk delete tells of each record as deleted, then as one that the action ran on.
        let told = events([
            writes("posts", true, [json!(1)]),
            writes("posts", false, [json!(1)]),
            writes("posts", true, [json!(2)]),
            writes("posts", false, [json!(2)]),
            writes("posts", false, [json!(3)]),
            writes("posts", false, [json!(3)]),
            writes("tags", false, [json!(1)]),
        ]);
        assert_eq!(
            told,
            [
                writes("posts", true, [json!(1), json!(2)]),
                writes("posts", false, [json!(3)]),
                writes("tags", false, [json!(1)]),
            ]
        );
    }

    #[test]
    fn an_event_of_long_keys_stays_within_what_reverb_takes() {
        let key = |index| json!(format!("0199f3a2-7c5e-7d10-8f00-{index:012}"));
        let told = events((0..100).map(|index| writes("newsletter-subscribers", false, [key(index)])));
        assert_eq!(told.len(), 2);
        assert_eq!(told.iter().map(|event| event.keys.len()).sum::<usize>(), 100);
        for event in told {
            let channels: Vec<String> = event
                .broadcast_on()
                .unwrap()
                .iter()
                .map(|channel| format!("private-{}", channel.name()))
                .collect();
            let request = json!({
                "name": "RecordsChanged",
                "data": serde_json::to_string(&event).unwrap(),
                "channels": channels,
                "socket_id": "1234567890.1234567890",
            });
            assert!(request.to_string().len() <= 10_000, "{} records", event.keys.len());
        }
    }

    fn told(sent: &BroadcastFake) -> Vec<Value> {
        let events = sent.broadcast_named("RecordsChanged");
        events.iter().map(|event| event.payload["keys"].clone()).collect()
    }

    fn navigation_told(sent: &BroadcastFake) -> usize {
        sent.broadcast_named(NAVIGATION_EVENT).len()
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_run_tells_of_its_writes_once_it_ends_and_a_single_write_at_once(_app: laravel::Application) {
        let sent = broadcast::fake();
        let write = |key: i64| announce(Some(writes("posts", false, [json!(key)])), true);
        gathered(async {
            write(1).await;
            gathered(write(2)).await;
            assert!(told(&sent).is_empty(), "the run goes on");
        })
        .await;
        assert_eq!(told(&sent), [json!([1, 2])]);
        assert_eq!(navigation_told(&sent), 1, "the navigation hears of the run once");
        write(3).await;
        assert_eq!(told(&sent), [json!([1, 2]), json!([3])]);
        assert_eq!(navigation_told(&sent), 2);
    }

    #[laravel::test(app = application)]
    async fn the_navigation_hears_of_the_writes_of_a_resource_with_a_badge_alone(_app: laravel::Application) {
        let sent = broadcast::fake();
        announce(Some(writes("posts", false, [json!(1)])), false).await;
        assert_eq!(navigation_told(&sent), 0);
        let mut counted = writes("comments", false, [json!(2)]);
        counted.tenant = Some("forge".into());
        announce(Some(counted), true).await;
        let told = sent.broadcast_named(NAVIGATION_EVENT);
        assert_eq!(told[0].payload, json!({}), "it names no resource, record or writer");
        assert_eq!(told[0].channels, ["private-halogen-navigation.admin.forge"]);
    }

    #[laravel::test(app = application)]
    async fn a_run_that_its_browser_left_tells_of_what_it_wrote(_app: laravel::Application) {
        let sent = broadcast::fake();
        let run = gathered(async {
            announce(Some(writes("posts", false, [json!(1)])), true).await;
            std::future::pending::<()>().await;
        });
        tokio::time::timeout(Duration::from_millis(10), run)
            .await
            .expect_err("the run never ends");
        tokio::time::timeout(Duration::from_secs(5), async {
            while told(&sent).is_empty() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("the run's write is told");
        assert_eq!(told(&sent), [json!([1])]);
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
