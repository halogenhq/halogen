//#region extending/custom-components/8
use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the stock's bar receives, in a cell and in an entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockLevelProps {
    /// Below this many units, the bar shows the warning color.
    pub reorder_at: i32,
    /// The number of units that fills the bar.
    pub full_at: i32,
}

/// The shop reorders below 10 units, and a full shelf holds 100.
pub const LEVELS: StockLevelProps = StockLevelProps {
    reorder_at: 10,
    full_at: 100,
};

pub struct StockLevel;

impl CustomColumn for StockLevel {
    const COMPONENT: &'static str = "StockLevel";
    type Props = StockLevelProps;
    type Value = i32;
}

pub struct StockLevelEntry;

impl CustomEntry for StockLevelEntry {
    const COMPONENT: &'static str = "StockLevelEntry";
    type Props = StockLevelProps;
    type Value = i32;
}
//#endregion extending/custom-components/8
