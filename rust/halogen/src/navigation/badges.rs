//! The navigation's badges, which a page loads once it shows, and which reload live in a panel that
//! broadcasts.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia;

use super::NavigationBuilder;
use super::build::{
    Found, can_open, can_open_activity, find, is_visible, own_item, page_url, resource_type, resource_url,
};
use super::items::{Badge, NavigationItem};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema;

/// The badge of `item` for `user`, by the item's URL: its own, or else that of the resource or the
/// page that it stands for. An item that the user doesn't see has none: one that its `visible`
/// hides, one of a resource that they may not list, of a page that they may not open or that has no
/// item, of a cluster none of whose members they may open, and the Activity item of a user whom the
/// page's ability turns away.
async fn item_badge<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    item: &NavigationItem<U>,
) -> laravel::Result<Option<(String, schema::NavigationBadge)>> {
    if !is_visible(item.visible.as_ref(), Some(user)).await?
        || (item.is_activity() && !can_open_activity(panel, Some(user)).await?)
    {
        return Ok(None);
    }
    let target = item.registered().and_then(|registered| find(panel, registered.id));
    let shown = match &target {
        Some(Found::Resource(resource)) => resource.authorization().can_view_any(Some(user)).await?,
        Some(Found::Page(page)) => page.navigation().is_some() && can_open(panel, user, *page).await?,
        None => item.registered().is_none(),
    };
    if !shown {
        return Ok(None);
    }
    let badge = match (&item.badge, target) {
        (Some(badge), _) => badge(user.clone()).await?,
        (None, Some(Found::Resource(resource))) => match resource.navigation().navigation_badge(user) {
            Some(badge) => badge.await?,
            None => None,
        },
        (None, Some(Found::Page(page))) => match page.navigation_badge(user) {
            Some(badge) => badge.await?,
            None => None,
        },
        (None, None) => None,
    };
    match badge {
        Some(Badge(badge)) => Ok(Some((item.url_for(panel, Some(user))?, badge))),
        None => Ok(None),
    }
}

/// The badges of the items that `user` may see, by the items' URLs: the resources', the pages' and
/// the panel's own, or those of the items that [`navigation_with`](Panel::navigation_with) builds.
pub(crate) async fn badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    if panel.navigation.shell.without_navigation {
        return Ok(badges);
    }
    if let Some(build) = &panel.navigation.builder {
        let builder = build(NavigationBuilder::new(), user);
        for (_, item) in &builder.items {
            badges.extend(item_badge(panel, user, item).await?);
        }
        return Ok(badges);
    }
    for resource in &panel.resources {
        if !resource.navigation().should_register_navigation()
            || resource.identity().cluster().is_some()
            || resource_type(panel, &**resource).is_some_and(|id| own_item(panel, id).is_some())
        {
            continue;
        }
        let Some(badge) = resource.navigation().navigation_badge(user) else {
            continue;
        };
        if resource.authorization().can_view_any(Some(user)).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(resource_url(panel, &**resource), badge);
        }
    }
    for page in &panel.pages {
        if page.navigation().is_none()
            || page.cluster().is_some()
            || panel.is_profile(page.page_type())
            || own_item(panel, page.page_type()).is_some()
        {
            continue;
        }
        let Some(badge) = page.navigation_badge(user) else {
            continue;
        };
        if page.can_access(user).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(page_url(panel, &**page), badge);
        }
    }
    for item in &panel.navigation.items {
        badges.extend(item_badge(panel, user, item).await?);
    }
    Ok(badges)
}

/// The `navigationBadges` prop of `user`, a user who may be shown a badge: the badges load once the
/// page shows and asks for them, and in a panel that broadcasts, a write of a record of a resource
/// whose badge the user may see reloads them, throttled, in place of the next page's reload. The page's
/// channels are those of the tenant whose segment is `tenant`, which the route names before
/// `IdentifyTenant` runs.
pub(crate) async fn badges_prop<U: PanelUser>(
    panel: Arc<AnyPanel<U>>,
    user: U,
    tenant: Option<&str>,
) -> laravel::Result<inertia::Prop> {
    let mut listeners = Vec::new();
    if crate::broadcast::is_connected(&panel) {
        for resource in &panel.resources {
            if resource.navigation().should_register_navigation()
                && resource.navigation().navigation_badge(&user).is_some()
                && resource.authorization().can_view_any(Some(&user)).await?
            {
                listeners.extend(crate::broadcast::resource_listeners(
                    &panel.channel_path(),
                    tenant,
                    &**resource,
                )?);
            }
        }
    }
    let prop = inertia::optional(async move || badges(&panel, &user).await);
    Ok(match listeners.is_empty() {
        true => prop,
        false => crate::broadcast::live(prop, &listeners),
    })
}

/// Whether an item that `user` may be shown has a badge, which the pages then load: none in a panel
/// with tenants on a page outside any tenant, `in_tenant` false, whose navigation is empty.
pub(crate) fn has_badges<U: PanelUser>(panel: &AnyPanel<U>, user: &U, in_tenant: bool) -> bool {
    if panel.navigation.shell.without_navigation || (panel.tenancy.is_enabled() && !in_tenant) {
        return false;
    }
    let has_badge = |item: &NavigationItem<U>| {
        item.badge.is_some()
            || match item.registered().and_then(|registered| find(panel, registered.id)) {
                Some(Found::Resource(resource)) => resource.navigation().navigation_badge(user).is_some(),
                Some(Found::Page(page)) => page.navigation_badge(user).is_some(),
                None => false,
            }
    };
    if let Some(build) = &panel.navigation.builder {
        return build(NavigationBuilder::new(), user)
            .items
            .iter()
            .any(|(_, item)| has_badge(item));
    }
    panel.resources.iter().any(|resource| {
        resource.navigation().should_register_navigation()
            && resource.identity().cluster().is_none()
            && resource.navigation().navigation_badge(user).is_some()
    }) || panel.pages.iter().any(|page| {
        page.navigation().is_some()
            && page.cluster().is_none()
            && !panel.is_profile(page.page_type())
            && !panel.tenancy.is_tenant_page(page.page_type())
            && page.navigation_badge(user).is_some()
    }) || panel.navigation.items.iter().any(has_badge)
}
