//! The samples of docs/customization/custom-elements.md.

pub mod declare_typed_props {
    //#region extending/custom-elements/2
    use halogen::custom::CustomField;
    use serde::Serialize;

    /// What the `StockStepper` element receives besides its field's props.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct StockStepperProps {
        /// How many units one press of a button adds or takes away.
        pub step: i32,
    }

    pub struct StockStepper;

    impl CustomField for StockStepper {
        const COMPONENT: &'static str = "StockStepper";
        type Props = StockStepperProps;
        type Value = i32;
    }
    //#endregion extending/custom-elements/2
}

pub mod register_module_panel {
    use halogen::{AssetModule, CustomElements, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/custom-elements/5
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["StockStepper"]),
            )
        //#endregion extending/custom-elements/5
    }
}
