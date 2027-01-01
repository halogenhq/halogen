//! Samples for docs/production/security.md.

pub mod allow_sources_content_needs {
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/security/csp-1
            .content_security_policy(Directive::ImgSrc, ["https://cdn.shop.example.com"])
        //#endregion test-and-deploy/security/csp-1
    }
}

pub mod allow_a_disk {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/security/disk
            .content_security_policy_disk("s3")
        //#endregion production/security/disk
    }
}

pub mod limit_the_network {
    //#region production/security/network-middleware
    use std::net::{IpAddr, Ipv4Addr};

    use laravel::abort_unless;
    use laravel::http::{Next, Request, Response, middleware};

    /// The addresses of the office and the warehouse.
    const SHOP_NETWORK: [IpAddr; 2] = [
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)),
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 20)),
    ];

    #[middleware]
    pub async fn only_from_the_shop(
        request: Request,
        next: Next,
    ) -> laravel::Result<Response> {
        abort_unless(SHOP_NETWORK.contains(&request.ip()), 403)?;
        Ok(next.run(request).await)
    }
    //#endregion production/security/network-middleware
}

pub mod panel_of_the_network {
    use halogen::Panel;
    use halogen_react::React;

    use super::limit_the_network::only_from_the_shop;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/security/network
            .middleware(only_from_the_shop)
        //#endregion production/security/network
    }
}

pub mod collect_violation_reports {
    use halogen::Panel;
    use halogen::csp::Directive;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/security/csp-4
            .content_security_policy(Directive::ImgSrc, ["https://cdn.shop.example.com"])
            .content_security_policy_report_to_panel()
        //#endregion test-and-deploy/security/csp-4
    }
}

pub mod send_reports_elsewhere {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region production/security/report-to
            .content_security_policy_report_to("https://reports.example.com/csp")
        //#endregion production/security/report-to
    }
}

pub mod roll_out_stricter_policy {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/security/csp-5
            .content_security_policy_report_only()
            .content_security_policy_report_to_panel()
        //#endregion test-and-deploy/security/csp-5
    }
}
