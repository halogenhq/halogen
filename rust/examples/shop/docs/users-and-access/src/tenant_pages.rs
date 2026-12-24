//! The samples of docs/users/tenant-domains-and-billing.md.

pub mod switch_tenants_tenant_menu {
    use halogen::{Icon, MenuItem, Panel};
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/1
            .tenant::<Store>()
            .tenant_menu_items([MenuItem::new("Storefront")
                .url("https://shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::Store)])
        //#endregion users-and-access/tenant-pages/1
    }
}

pub mod run_action_from_menu {
    use halogen::action::PanelAction;
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;

    #[derive(Action)]
    pub struct RefreshStorefront;

    impl PanelAction<User> for RefreshStorefront {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(user.is_admin().into())
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            laravel::cache::forget("storefront").await?;
            Ok(ActionResult::success("The storefront is up to date."))
        }
    }

    use halogen::{MenuItem, Panel};
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/menu-action
            .tenant::<Store>()
            .tenant_menu_items([MenuItem::action::<RefreshStorefront>()])
        //#endregion users-and-access/tenant-pages/menu-action
    }
}

pub mod label_current_tenant {
    use halogen::Tenant;
    use laravel::model::model;

    #[model(route_key = "slug")]
    pub struct Store {
        pub id: i64,
        pub name: String,
        pub slug: String,
    }

    impl Tenant for Store {
        fn name(&self) -> String {
            self.name.clone()
        }

        //#region users-and-access/tenant-pages/current-tenant-label
        fn current_tenant_label(&self) -> Option<String> {
            Some("Current store".to_owned())
        }
        //#endregion users-and-access/tenant-pages/current-tenant-label
    }
}

pub mod hide_switcher {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/without-tenant-switcher
            .tenant::<Store>()
            .without_tenant_switcher()
        //#endregion users-and-access/tenant-pages/without-tenant-switcher
    }
}

pub mod hide_menu {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/without-tenant-menu
            .tenant::<Store>()
            .without_tenant_menu()
        //#endregion users-and-access/tenant-pages/without-tenant-menu
    }
}

pub mod register_both_lifecycle_pages {
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::{EditStoreProfilePage, RegisterStorePage};
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/6
            .tenant::<Store>()
            .tenant_registration::<RegisterStorePage>()
            .tenant_profile::<EditStoreProfilePage>()
        //#endregion users-and-access/tenant-pages/6
    }
}

pub mod set_tenant_host_pattern {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/domains-1
            .tenant::<Store>()
            .tenant_domain("{tenant}.shop.example.com")
        //#endregion users-and-access/tenant-pages/domains-1
    }
}

pub mod share_session_across_intended {
    //#region users-and-access/tenant-pages/domains-3
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_middleware(|middleware, _| {
            middleware.trust_hosts(["shop.example.com", "*.shop.example.com"]);
        })
    }
    //#endregion users-and-access/tenant-pages/domains-3
}

pub mod add_billing_page {
    use halogen::Panel;
    use halogen_react::React;

    use crate::billing::Subscriptions;
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/billing-page
            .tenant::<Store>()
            .tenant_billing_provider(Subscriptions)
        //#endregion users-and-access/tenant-pages/billing-page
    }
}

pub mod implement_billing_adapter_2 {
    use halogen::Panel;
    use halogen_react::React;

    use crate::billing::Subscriptions;
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/billing-2
            .tenant::<Store>()
            .tenant_billing_provider(Subscriptions)
            .requires_tenant_subscription()
        //#endregion users-and-access/tenant-pages/billing-2
    }
}

pub mod name_billing_page {
    use halogen::Panel;
    use halogen_react::React;

    use crate::billing::Subscriptions;
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/tenant-pages/billing-slug
            .tenant::<Store>()
            .tenant_billing_provider(Subscriptions)
            .tenant_billing_route_slug("subscription")
        //#endregion users-and-access/tenant-pages/billing-slug
    }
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
