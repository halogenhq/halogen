//! The samples of docs/rust/panels/middleware.md.

pub mod register_middleware {
    //#region panels/middleware/2
    use halogen::Panel;
    use halogen_react::React;

    use crate::http::middleware::add_server_timing;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .middleware(add_server_timing)
    }
    //#endregion panels/middleware/2
}

pub mod choose_boundary {
    //#region panels/middleware/3
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::middleware::CacheHeaders;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .middleware(CacheHeaders::new().private().no_cache())
            .auth_middleware(CacheHeaders::new().private().no_store())
    }
    //#endregion panels/middleware/3
}
