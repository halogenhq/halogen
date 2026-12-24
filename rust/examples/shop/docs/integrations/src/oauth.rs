//! The samples of docs/ai-and-api/oauth.md.

pub mod enable_authorization_server {
    use halogen::Panel;
    use halogen::ai::Mcp;
    use halogen::api::Api;
    use halogen_react::React;

    use crate::models::{OauthClient, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region integrations/oauth/1
            .oauth::<OauthClient>()
            .mcp(Mcp::new())
            .api(Api::new())
        //#endregion integrations/oauth/1
    }
}

pub mod dynamic_registration {
    use halogen::Panel;

    use crate::models::{OauthClient, User};

    //#region integrations/oauth/dynamic-registration
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.oauth::<OauthClient>().dynamic_client_registration()
    }
    //#endregion integrations/oauth/dynamic-registration
}
