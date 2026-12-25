//! Samples for docs/production/deployment.md.

pub mod trust_load_balancer_hosts {
    //#region test-and-deploy/deployment/3
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_middleware(|middleware, _| {
            middleware.trust_proxies(["10.0.0.0/8"]);
            middleware.trust_hosts(["shop.example.com", "*.shop.example.com"]);
        })
    }
    //#endregion test-and-deploy/deployment/3
}

pub mod dedicated_domain {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/deployment/domain
            .domain("admin.shop.example.com")
            .path("/")
        //#endregion production/deployment/domain
    }
}

pub mod hold_session_lock {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/deployment/session-lock
            .session_lock(30.seconds())
            .session_lock_wait(5.seconds())
        //#endregion production/deployment/session-lock
    }
}

pub mod read_replicas {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::middleware::PreventStaleDatabaseReads;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/deployment/replicas
            .middleware(PreventStaleDatabaseReads::new(10.seconds()))
        //#endregion production/deployment/replicas
    }
}
