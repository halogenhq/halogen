//! The samples of docs/rust/tenancy/tenant-pages.md.

pub mod switch_tenants_tenant_menu {
    //#region tenancy/tenant-pages/1
    use halogen::{Icon, MenuItem, Panel};
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_menu_items([MenuItem::new("Storefront")
                .url("https://shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::Store)])
    }
    //#endregion tenancy/tenant-pages/1
}

pub mod register_both_lifecycle_pages {
    //#region tenancy/tenant-pages/6
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::{EditStoreProfilePage, RegisterStorePage};
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_registration::<RegisterStorePage>()
            .tenant_profile::<EditStoreProfilePage>()
    }
    //#endregion tenancy/tenant-pages/6
}
