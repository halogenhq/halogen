//! The samples of docs/users/tenant-domains-and-billing.md.

pub mod switch_tenants_tenant_menu {
    //#region users-and-access/tenant-pages/1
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
    //#endregion users-and-access/tenant-pages/1
}

pub mod register_both_lifecycle_pages {
    //#region users-and-access/tenant-pages/6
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
    //#endregion users-and-access/tenant-pages/6
}

pub mod set_tenant_host_pattern {
    //#region users-and-access/tenant-pages/domains-1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_domain("{tenant}.shop.example.com")
    }
    //#endregion users-and-access/tenant-pages/domains-1
}

pub mod share_session_across_intended {
    //#region users-and-access/tenant-pages/domains-3
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_middleware(|middleware, _| {
            middleware.trust_hosts([
                "store.example.org",
                "shop.example.com",
                "*.shop.example.com",
            ]);
        })
    }
    //#endregion users-and-access/tenant-pages/domains-3
}

pub mod implement_billing_adapter_2 {
    //#region users-and-access/tenant-pages/billing-2
    use halogen::Panel;
    use halogen_react::React;

    use crate::billing::Subscriptions;
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_billing_provider(Subscriptions)
            .requires_tenant_subscription()
    }
    //#endregion users-and-access/tenant-pages/billing-2
}

pub mod override_resource_page {
    //#region users-and-access/tenant-pages/billing-3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        without_tenant_scope,
        requires_tenant_subscription = false, // [!code ++]
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }
    //#endregion users-and-access/tenant-pages/billing-3
}
