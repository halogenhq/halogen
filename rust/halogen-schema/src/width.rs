use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// How wide something is at most, a modal or a page's content, by Tailwind's names for the sizes, as
/// Filament's `Width` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub enum Width {
    /// `sm`, 24rem.
    #[serde(rename = "sm")]
    Small,
    /// `md`, 28rem.
    #[serde(rename = "md")]
    Medium,
    /// `lg`, 32rem.
    #[serde(rename = "lg")]
    Large,
    /// `xl`, 36rem.
    #[serde(rename = "xl")]
    ExtraLarge,
    /// `2xl`, 42rem.
    #[serde(rename = "2xl")]
    TwoExtraLarge,
    /// `3xl`, 48rem.
    #[serde(rename = "3xl")]
    ThreeExtraLarge,
    /// `4xl`, 56rem.
    #[serde(rename = "4xl")]
    FourExtraLarge,
    /// `5xl`, 64rem.
    #[serde(rename = "5xl")]
    FiveExtraLarge,
    /// `6xl`, 72rem.
    #[serde(rename = "6xl")]
    SixExtraLarge,
    /// `7xl`, 80rem.
    #[serde(rename = "7xl")]
    SevenExtraLarge,
    /// As wide as the page, with no bound.
    #[serde(rename = "full")]
    Full,
}
