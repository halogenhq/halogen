//! The tenant menu: the request's tenant and the others of the user's that it switches to.

use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::{self, Icon};

/// The request's tenant as `user` sees it, heading the tenant menu: its name, avatar, label and home,
/// and unless the panel is `without_tenant_menu`, the menu's items that `user` may see, the link to
/// the tenant's billing when the panel has a billing provider, and the links to the tenant's profile
/// and to the page that registers a tenant when its policy lets `user` open it. None outside a
/// tenant.
pub(crate) async fn tenant<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Option<schema::PanelTenant>> {
    let Some(current) = crate::tenancy::current().filter(|_| !panel.is_outside_tenant()) else {
        return Ok(None);
    };
    let menu = match panel.tenancy.has_menu {
        true => Some(tenant_menu(panel, user).await?),
        false => None,
    };
    Ok(Some(schema::PanelTenant {
        name: current.name,
        avatar_url: current.avatar_url,
        label: current.label,
        url: panel.url(""),
        menu,
    }))
}

/// The tenant menu as `user` sees it, under the request's tenant.
async fn tenant_menu<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<schema::TenantMenu> {
    let mut items = Vec::new();
    for item in &panel.tenancy.menu_items {
        items.extend(item.to_schema_for(user).await?);
    }
    // The page that registers a tenant answers outside any tenant, and the tenant's profile under it.
    let link = async |tenant_page: Option<crate::tenancy::TenantPage>, outside_tenant: bool| {
        let Some(tenant_page) = tenant_page else {
            return Ok(None);
        };
        let Some(page) = panel.pages.iter().find(|page| page.page_type() == tenant_page.page) else {
            return Ok(None);
        };
        if !page.can_access(user).await? {
            return Ok(None);
        }
        Ok::<_, laravel::Error>(Some(schema::MenuItem {
            label: (tenant_page.label)().text(),
            url: Some(match outside_tenant {
                true => panel.root_url(&format!("/{}", page.slug())),
                false => panel.url(&format!("/{}", page.slug())),
            }),
            icon: tenant_page.icon,
            ..schema::MenuItem::default()
        }))
    };
    Ok(schema::TenantMenu {
        without_switcher: !panel.tenancy.has_switcher,
        items,
        profile: link(panel.tenancy.profile, false).await?,
        billing: panel.tenancy.billing_path().map(|path| schema::MenuItem {
            label: panel.trans("tenancy.menu.billing", &[]),
            url: Some(panel.url(&path)),
            icon: Some(Icon::CreditCard),
            ..schema::MenuItem::default()
        }),
        registration: link(panel.tenancy.registration, true).await?,
    })
}

/// The user's tenants other than the request's, as the tenant menu lists them once it opens, each
/// leading to `switch_path` under it: the page that the user is on, without its record.
pub(crate) async fn tenants<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    switch_path: &str,
) -> laravel::Result<Vec<schema::props::TenantItem>> {
    let Some(members) = panel.tenancy.members() else {
        return Ok(Vec::new());
    };
    let current = crate::tenancy::current().map(|current| current.segment);
    Ok(members
        .memberships(user, panel.tenancy.attribute())
        .await?
        .into_iter()
        .filter(|membership| current.as_ref() != Some(&membership.segment))
        .filter_map(|membership| {
            Some(schema::props::TenantItem {
                url: panel.tenant_url(&membership.segment, switch_path)?,
                name: membership.name,
                avatar_url: membership.avatar_url,
            })
        })
        .collect())
}
