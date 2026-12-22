//! Samples for docs/production/security.md.

pub mod allow_sources_content_needs {
    //#region test-and-deploy/security/csp-1
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy(Directive::ImgSrc, ["https://cdn.shop.example.com"])
    }
    //#endregion test-and-deploy/security/csp-1
}

pub mod collect_violation_reports {
    //#region test-and-deploy/security/csp-4
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy(Directive::ImgSrc, ["https://cdn.shop.example.com"])
            .content_security_policy_report_to_panel()
    }
    //#endregion test-and-deploy/security/csp-4
}

pub mod send_reports_elsewhere {
    //#region production/security/report-to
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy_report_to("https://reports.example.com/csp")
    }
    //#endregion production/security/report-to
}

pub mod roll_out_stricter_policy {
    //#region test-and-deploy/security/csp-5
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .content_security_policy_report_only()
            .content_security_policy_report_to_panel()
    }
    //#endregion test-and-deploy/security/csp-5
}
