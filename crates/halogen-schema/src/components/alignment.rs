use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// How a column's header and cells align their content: at the start of the line, which is the
/// default, in its center, or at its end, as numbers do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    Start,
    Center,
    End,
}
