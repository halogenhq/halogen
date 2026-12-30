use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A time of day input: a time input of segments for the hours, the minutes and the seconds, a list
/// of the times its steps allow, or with `native`, the browser's own input. The wire carries the time
/// as `HH:MM:SS`, or `HH:MM` without seconds, which no time zone shifts. An empty input sends `null`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimePicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the input picks hours and minutes only, without seconds.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_seconds: bool,
    /// Whether the input is the browser's own time input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub native: bool,
    /// The earliest time the input accepts, as `HH:MM:SS`.
    pub min_time: Option<String>,
    /// The latest time the input accepts, as `HH:MM:SS`.
    pub max_time: Option<String>,
    /// The step of the minutes: the time's minute is a multiple of it, and the input lists only the
    /// times it allows.
    pub minutes_step: Option<u8>,
}

builtin!(TimePicker);
