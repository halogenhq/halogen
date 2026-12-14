//#region extending/custom-components/2
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` control receives besides its field's props.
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
//#endregion extending/custom-components/2
