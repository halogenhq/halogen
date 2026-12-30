use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::{Color, Icon};

/// An on/off switch.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Toggle {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The icon in the switch's thumb while it is on.
    pub on_icon: Option<Icon>,
    /// The icon in the switch's thumb while it is off.
    pub off_icon: Option<Icon>,
    /// The switch's color while it is on. It defaults to `primary`.
    pub on_color: Option<Color>,
    /// The switch's color while it is off. It defaults to `gray`.
    pub off_color: Option<Color>,
    /// Whether the label sits beside the switch, rather than above it as other fields' labels do.
    #[serde(default = "inline", skip_serializing_if = "is_inline")]
    pub inline: bool,
    /// Whether the switch must be on, as Laravel's `accepted` rule checks, such as for agreeing to
    /// terms.
    #[serde(default, skip_serializing_if = "is_false")]
    pub accepted: bool,
}

impl Default for Toggle {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            on_icon: None,
            off_icon: None,
            on_color: None,
            off_color: None,
            inline: true,
            accepted: false,
        }
    }
}

fn inline() -> bool {
    true
}

fn is_inline(inline: &bool) -> bool {
    *inline
}

builtin!(Toggle);
