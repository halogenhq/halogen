//! The samples of docs/rust/integrations/oauth.md.

pub mod enable_authorization_server {
    //#region integrations/oauth/1
    use halogen::Panel;
    use halogen::ai::Mcp;
    use halogen::api::Api;
    use halogen_react::React;

    use crate::models::{OauthClient, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .oauth::<OauthClient>()
            .mcp(Mcp::new())
            .api(Api::new())
    }
    //#endregion integrations/oauth/1
}
