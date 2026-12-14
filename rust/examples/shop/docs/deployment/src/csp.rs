//! The samples of docs/rust/deployment/csp.md.

pub mod allow_sources_content_needs {
    //#region deployment/csp/1
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy(|csp| {
                csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
            })
    }
    //#endregion deployment/csp/1
}

pub mod collect_violation_reports {
    //#region deployment/csp/4
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy(|csp| {
                csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
                    .report_to_panel()
            })
    }
    //#endregion deployment/csp/4
}

pub mod roll_out_stricter_policy {
    //#region deployment/csp/5
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy(|csp| csp.report_only().report_to_panel())
    }
    //#endregion deployment/csp/5
}
