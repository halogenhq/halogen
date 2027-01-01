//! The samples of docs/ai-and-api/mcp-server.md.

pub mod enable_server {
    //#region integrations/mcp-server/1
    use halogen::Panel;
    use halogen::ai::Mcp;

    use crate::models::{AccessToken, User};

    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.access_tokens::<AccessToken>().mcp(Mcp::new())
    }
    //#endregion integrations/mcp-server/1
}

pub mod limit_rate {
    //#region integrations/mcp-server/4
    use halogen::ai::Mcp;

    pub fn mcp() -> Mcp {
        Mcp::new().rate_limit(60).write_rate_limit(20)
    }
    //#endregion integrations/mcp-server/4
}

pub mod explain {
    //#region integrations/mcp-server/instructions
    use halogen::ai::Mcp;

    pub fn mcp() -> Mcp {
        Mcp::new().instructions(
            "An order ships once it is paid. A product runs low under ten units in stock.",
        )
    }
    //#endregion integrations/mcp-server/instructions
}

pub mod leave_out_cards {
    //#region integrations/mcp-server/without-screens
    use halogen::ai::Mcp;

    pub fn mcp() -> Mcp {
        Mcp::new().without_screens()
    }
    //#endregion integrations/mcp-server/without-screens
}

pub mod allow_origins {
    //#region integrations/mcp-server/origins
    use halogen::ai::Mcp;

    pub fn mcp() -> Mcp {
        Mcp::new().allowed_origins(["https://chat.example.com"])
    }
    //#endregion integrations/mcp-server/origins
}
