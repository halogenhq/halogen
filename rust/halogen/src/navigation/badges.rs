use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia;

use super::NavigationBuilder;
use super::build::{
    Found, can_open, can_open_activity, find, is_visible, own_item, page_url, resource_type, resource_url,
};
use super::items::{Badge, NavigationItem};
use crate::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::schema;

/// The badge, or none when it fails, which is reported: a count that can't be read holds up neither the page nor the
/// other badges.
pub(crate) async fn shown(badge: BoxFuture<'_, Option<Badge>>) -> Option<schema::NavigationBadge> {
    match badge.await {
        Ok(badge) => badge.map(Badge::into_schema),
        Err(error) => {
            laravel::report(error);
            None
        }
    }
}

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
    let is_shown = match &target {
        Some(Found::Resource(resource)) => resource.authorization().can_view_any(Some(user)).await?,
        Some(Found::Page(page)) => page.navigation().is_some() && can_open(panel, user, *page).await?,
        None => item.registered().is_none(),
    };
    if !is_shown {
        return Ok(None);
    }
    let badge = match (&item.badge, target) {
        (Some(badge), _) => Some(badge(user.clone())),
        (None, Some(Found::Resource(resource))) => resource.navigation().navigation_badge(user),
        (None, Some(Found::Page(page))) => page.navigation_badge(user),
        (None, None) => None,
    };
    let Some(badge) = badge else {
        return Ok(None);
    };
    match shown(badge).await {
        Some(badge) => Ok(Some((item.url_for(panel, Some(user))?, badge))),
        None => Ok(None),
    }
}

pub(crate) async fn badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    // The error page of a tenant that the user can't open asks for them too.
    if panel.navigation.shell.without_navigation || panel.is_outside_tenant() {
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
            && let Some(badge) = shown(badge).await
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
            && let Some(badge) = shown(badge).await
        {
            badges.insert(page_url(panel, &**page), badge);
        }
    }
    for item in &panel.navigation.items {
        badges.extend(item_badge(panel, user, item).await?);
    }
    Ok(badges)
}

// The route names the tenant before `IdentifyTenant` runs. Every badge follows the panel's navigation channel, which one
// authorization opens however many there are, and the host's channels of the resources' lists.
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
                if listeners.is_empty() {
                    listeners.push(crate::broadcast::navigation_listener(&panel.channel_path(), tenant));
                }
                listeners.extend(crate::broadcast::host_listeners(tenant, &**resource)?);
            }
        }
    }
    let prop = inertia::optional(async move || badges(&panel, &user).await);
    Ok(if listeners.is_empty() {
        prop
    } else {
        crate::broadcast::live(prop, &listeners)
    })
}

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
