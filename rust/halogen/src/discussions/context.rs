//! The context of a discussion, a record of a resource or a page, and what a user may do in it, which
//! every request and every delivery asks again.

use std::any::TypeId;
use std::sync::Arc;

use laravel::broadcast::Channel;
use laravel::inertia::{self, Props};
use serde_json::Value;

use super::DiscussionChanged;
use super::store::ContextRef;
use crate::http::PanelUser;
use crate::page::AnyPage;
use crate::panel::AnyPanel;
use crate::resource::key_segment;
use crate::{Resource, broadcast, schema};

/// How often an open sheet asks for new messages in a panel that doesn't broadcast, in seconds.
const POLLING_INTERVAL: u32 = 10;

/// The record of a resource's discussion, by the key that the request or the table names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscussionKey<'a> {
    /// The record's route key, which its pages' URLs hold.
    Route(&'a str),
    /// The record's primary key, as text, which the table keys its messages by.
    Primary(&'a str),
}

/// What a user may do in the discussion of a record that they may read, which
/// `#[halogen::resource(.., discussions)]` answers through the resource's policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordDiscussion {
    /// The record's primary key, as text.
    pub key: String,
    /// The record's route key.
    pub route_key: String,
    /// The record's title, which a notification names it by.
    pub title: String,
    /// Whether the policy's `view` lets the user open the record's View page, which a notification
    /// links to. Otherwise it links to the edit page, which `update` opens to them.
    pub can_view: bool,
    /// Whether the user may post and reply: the policy's `discuss`, or else the read access.
    pub can_post: bool,
    /// Whether the user may edit or delete the others' messages: the policy's `moderate_discussion`,
    /// which nobody has by default.
    pub can_moderate: bool,
}

/// A discussion that the user may read, and what else they may do in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Context {
    /// The resource's slug, or the page's.
    pub(crate) context_type: String,
    /// The record's primary key, as text, or for a page the current tenant's key, empty without one.
    pub(crate) key: String,
    /// The key of the tenant that the discussion is under, as text, in a panel with tenants: the
    /// request's for a record, and the key's for a page.
    pub(crate) tenant: Option<String>,
    /// The record's title, or the page's.
    pub(crate) title: String,
    /// The path, under the panel or its tenant, of the page that the user reaches the discussion on,
    /// which a notification to them links to.
    pub(crate) path: String,
    /// The discussion's own URL.
    pub(crate) url: String,
    /// The name of the context's private channel, without its `private-` prefix, unless its record
    /// has no channel of its own, whose discussion then isn't live.
    pub(crate) channel: Option<String>,
    pub(crate) can_post: bool,
    pub(crate) can_moderate: bool,
}

impl Context {
    /// The URL of the page that the user reaches the discussion on, under the request's tenant.
    pub(crate) fn link<U: PanelUser>(&self, panel: &AnyPanel<U>) -> String {
        panel.url(&self.path)
    }

    /// The context as the table keys it.
    pub(crate) fn as_ref<'a>(&'a self, panel: &'a str) -> ContextRef<'a> {
        ContextRef {
            panel,
            context_type: &self.context_type,
            key: &self.key,
        }
    }
}

/// The discussion of `resource`'s record whose key is `key`, when the resource has one and `user`
/// may read it: the record is in their query scope and the policy lets them `view` or `update` it.
pub(crate) async fn record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: DiscussionKey<'_>,
) -> laravel::Result<Option<Context>> {
    let (Some(_), Some(discussions)) = (&panel.features.discussions, resource.discussions()) else {
        return Ok(None);
    };
    let Some(record) = discussions.discussion(user, key).await? else {
        return Ok(None);
    };
    let slug = resource.identity().slug();
    let route_key = key_segment(&record.route_key);
    let tenant = crate::tenancy::current_key();
    Ok(Some(Context {
        context_type: slug.to_owned(),
        url: panel.url(&format!("/{slug}/{route_key}/discussion")),
        path: if record.can_view {
            format!("/{slug}/{route_key}")
        } else {
            format!("/{slug}/{route_key}/edit")
        },
        channel: broadcast::record_channel(
            &panel.channel_path(),
            crate::tenancy::current_segment().as_deref(),
            slug,
            &Value::String(record.key.clone()),
        ),
        key: record.key,
        tenant,
        title: record.title,
        can_post: record.can_post,
        can_moderate: record.can_moderate,
    }))
}

/// The discussion of `page` under the request's tenant, when it has one and `user` may open the page,
/// which lets them post too. A page has no record, so in a panel with tenancy its discussion is keyed
/// by the tenant, and each tenant has a thread of its own.
pub(crate) async fn page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    page: &dyn AnyPage<U>,
) -> laravel::Result<Option<Context>> {
    let tenant = crate::tenancy::current_key().unwrap_or_default();
    page_under(panel, user, page, tenant).await
}

/// The discussion of `page` under the tenant whose key is `tenant`, or without one when it is empty.
async fn page_under<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    page: &dyn AnyPage<U>,
    tenant: String,
) -> laravel::Result<Option<Context>> {
    if panel.features.discussions.is_none() || !page.has_discussions() || !page.can_access(user).await? {
        return Ok(None);
    }
    let slug = page.slug();
    let under = (!tenant.is_empty()).then(|| tenant.clone());
    Ok(Some(Context {
        context_type: slug.to_owned(),
        title: page
            .navigation()
            .map_or_else(|| slug.to_owned(), |navigation| navigation.label.text()),
        path: format!("/{slug}"),
        url: panel.url(&format!("/{slug}/discussion")),
        channel: Some(broadcast::resource_channel(
            &panel.channel_path(),
            crate::tenancy::current_segment().as_deref(),
            slug,
        )),
        key: tenant,
        tenant: under,
        can_post: true,
        can_moderate: page.can_moderate_discussion(user).await?,
    }))
}

/// The discussion that the table keys as `context_type` and `key`, as `user` may reach it now: the
/// record's of the resource of that slug, or else the page's under the tenant that `key` names.
pub(crate) async fn stored<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context_type: &str,
    key: &str,
) -> laravel::Result<Option<Context>> {
    if let Some(resource) = panel
        .resources
        .iter()
        .find(|resource| resource.identity().slug() == context_type)
    {
        return record(panel, user, resource, DiscussionKey::Primary(key)).await;
    }
    match panel.pages.iter().find(|page| page.slug() == context_type) {
        Some(found) => page_under(panel, user, &**found, key.to_owned()).await,
        None => Ok(None),
    }
}

/// Adds the `discussion` prop of a record's View or edit page to `props`, for a user who may read
/// the record's discussion.
pub(crate) async fn record_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    route_key: &str,
    props: Props,
) -> laravel::Result<Props> {
    let Some(context) = record(panel, user, resource, DiscussionKey::Route(route_key)).await? else {
        return Ok(props);
    };
    let (shown, user, resource, route_key) = (panel.clone(), user.clone(), Arc::clone(resource), route_key.to_owned());
    let prop = inertia::lazy(async move || {
        let context = record(&shown, &user, &resource, DiscussionKey::Route(&route_key)).await?;
        discussion(&shown, context).await
    });
    Ok(props.with("discussion", live(panel, &context, prop)))
}

/// Adds the `discussion` prop of the page of the type `page` to `props`, for a user who may open it.
pub(crate) async fn page_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    page_type: TypeId,
    props: Props,
) -> laravel::Result<Props> {
    let Some(shown) = panel
        .pages
        .iter()
        .find(|page| page.page_type() == page_type)
        .map(Arc::clone)
    else {
        return Ok(props);
    };
    let Some(context) = page(panel, user, &*shown).await? else {
        return Ok(props);
    };
    let (panel_for_prop, user) = (panel.clone(), user.clone());
    let prop = inertia::lazy(async move || {
        let context = page(&panel_for_prop, &user, &*shown).await?;
        discussion(&panel_for_prop, context).await
    });
    Ok(props.with("discussion", live(panel, &context, prop)))
}

/// The prop of `context`'s discussion, as the button and the sheet read it: none once the user may
/// no longer read it.
async fn discussion<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: Option<Context>,
) -> laravel::Result<Option<schema::Discussion>> {
    let (Some(context), Some(discussions)) = (context, panel.features.discussions.as_ref()) else {
        return Ok(None);
    };
    let latest = discussions.store.latest(context.as_ref(&panel.path)).await?;
    Ok(Some(schema::Discussion {
        url: context.url,
        latest,
        can_post: context.can_post,
        polling_interval: (!broadcast::is_connected(panel)).then_some(POLLING_INTERVAL),
    }))
}

/// `prop`, live on the context's channel in a panel that broadcasts, where each message's
/// [`DiscussionChanged`] reloads it.
fn live<U>(panel: &AnyPanel<U>, context: &Context, prop: inertia::Prop) -> inertia::Prop {
    match context.channel.clone().map(Channel::private) {
        Some(Ok(channel)) if broadcast::is_connected(panel) => {
            prop.live(inertia::on_channel::<DiscussionChanged>(channel))
        }
        _ => prop,
    }
}
