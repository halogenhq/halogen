use std::any::TypeId;
use std::sync::Arc;

use laravel::broadcast::Channel;
use laravel::inertia::{self, Props};
use serde_json::Value;

use super::DiscussionChanged;
use super::store::ContextRef;
use crate::page::AnyPage;
use crate::panel::AnyPanel;
use crate::resource::key_segment;
use crate::resource::{PageReader, Seen};
use crate::{PanelUser, Resource, broadcast, schema};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Context {
    pub(crate) context_type: String,
    pub(crate) key: String,
    /// The record's, empty for a page.
    pub(crate) route_key: String,
    pub(crate) tenant: Option<String>,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) url: String,
    pub(crate) channel: Option<String>,
    pub(crate) can_post: bool,
    pub(crate) can_moderate: bool,
    /// The labels of the fields that the assistant reads here, or none where it takes no question.
    pub(crate) reads: Option<Vec<String>>,
}

impl Context {
    pub(crate) fn link<U: PanelUser>(&self, panel: &AnyPanel<U>) -> String {
        panel.url(&self.path)
    }

    pub(crate) fn as_ref<'a>(&'a self, panel: &'a str) -> ContextRef<'a> {
        ContextRef {
            panel,
            context_type: &self.context_type,
            key: &self.key,
        }
    }
}

pub(crate) async fn record<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: DiscussionKey<'_>,
) -> laravel::Result<Option<Context>> {
    let (Some(_), Some(discussions)) = (&panel.features.discussions, resource.discussions()) else {
        return Ok(None);
    };
    let discussion = discussions.discussion(user, key).await?;
    Ok(discussion.map(|record| of_record(panel, &**resource, record)))
}

fn of_record<U: PanelUser>(panel: &AnyPanel<U>, resource: &dyn Resource<U>, record: RecordDiscussion) -> Context {
    let slug = resource.identity().slug();
    let route_key = key_segment(&record.route_key);
    let tenant = crate::tenancy::current_key();
    Context {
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
        route_key: record.route_key,
        // The job finds a record by its resource's slug, which a nested one's path isn't.
        reads: resource
            .discussions()
            .filter(|_| !slug.contains('/'))
            .and_then(|discussions| discussions.discussion_reads()),
    }
}

// A page has no record, so under tenancy each tenant has a thread of its own.
pub(crate) async fn page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    page: &dyn AnyPage<U>,
) -> laravel::Result<Option<Context>> {
    let tenant = crate::tenancy::current_key().unwrap_or_default();
    page_under(panel, user, page, tenant).await
}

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
        route_key: String::new(),
        reads: None,
    }))
}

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

pub(crate) async fn record_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &dyn Resource<U>,
    owner: &Seen<PageReader>,
    props: Props,
) -> laravel::Result<Props> {
    let (Some(_), Some(discussions)) = (&panel.features.discussions, resource.discussions()) else {
        return Ok(props);
    };
    let owner = owner.read();
    let reachable = discussions.discussion_of(user, owner.record());
    let Some(record) = owner.reading(Some(user), reachable).await? else {
        return Ok(props);
    };
    let context = of_record(panel, resource, record);
    let (shown, opened) = (Arc::clone(panel), context.clone());
    let prop = inertia::lazy(async move || discussion(&shown, Some(opened)).await);
    Ok(props.with("discussion", live(panel, &context, prop)))
}

pub(crate) async fn page_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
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
    let (panel_for_prop, user) = (Arc::clone(panel), user.clone());
    let prop = inertia::lazy(async move || {
        let context = page(&panel_for_prop, &user, &*shown).await?;
        discussion(&panel_for_prop, context).await
    });
    Ok(props.with("discussion", live(panel, &context, prop)))
}

async fn discussion<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: Option<Context>,
) -> laravel::Result<Option<schema::Discussion>> {
    let (Some(context), Some(discussions)) = (context, panel.features.discussions.as_ref()) else {
        return Ok(None);
    };
    let latest = discussions
        .store
        .latest(context.as_ref(panel.rows_place().key()))
        .await?;
    Ok(Some(schema::Discussion {
        url: context.url,
        latest,
        can_post: context.can_post,
        polling_interval: (!broadcast::is_connected(panel)).then_some(POLLING_INTERVAL),
    }))
}

fn live<U>(panel: &AnyPanel<U>, context: &Context, prop: inertia::Prop) -> inertia::Prop {
    match context.channel.clone().map(Channel::private) {
        Some(Ok(channel)) if broadcast::is_connected(panel) => {
            prop.live(inertia::on_channel::<DiscussionChanged>(channel))
        }
        _ => prop,
    }
}
