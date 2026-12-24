//! Samples for docs/production/health-checks.md.

pub mod probe_release_takes_traffic {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/doctor/18
            .readiness_route()
        //#endregion test-and-deploy/doctor/18
    }
}
