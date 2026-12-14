//! The samples of docs/rust/resources/create-a-resource.md.

pub mod register_open_resource {
    //#region resources/create-a-resource/4
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::resources::CustomerResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
    }
    //#endregion resources/create-a-resource/4
}
