//! The samples of docs/rust/tenancy/domains.md.

pub mod set_tenant_host_pattern {
    //#region tenancy/domains/1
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
    //#endregion tenancy/domains/1
}

pub mod share_session_across_intended {
    //#region tenancy/domains/3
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
    //#endregion tenancy/domains/3
}
