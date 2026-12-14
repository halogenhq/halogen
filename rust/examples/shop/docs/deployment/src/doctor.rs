//! The samples of docs/rust/deployment/doctor.md.

pub mod probe_release_takes_traffic {
    //#region deployment/doctor/18
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .readiness_route()
    }
    //#endregion deployment/doctor/18
}
