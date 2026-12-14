//! The samples of docs/rust/integrations/mcp-server.md.

pub mod enable_server {
    //#region integrations/mcp-server/1
    use halogen::Panel;
    use halogen::ai::Mcp;
    use halogen_react::React;

    use crate::admin::resources::{
        CategoryResource, CustomerResource, OrderResource, ProductResource,
    };
    use crate::models::{AccessToken, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .access_tokens::<AccessToken>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
            .mcp(Mcp::new())
    }
    //#endregion integrations/mcp-server/1
}

pub mod limit_rate {
    //#region integrations/mcp-server/4
    use halogen::ai::Mcp;
    use laravel::rate_limit::Limit;

    pub fn mcp() -> Mcp {
        Mcp::new().write_rate_limit(Limit::per_minute(20))
    }
    //#endregion integrations/mcp-server/4
}
