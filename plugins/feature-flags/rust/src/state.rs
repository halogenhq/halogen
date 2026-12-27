use halogen::{HasColor, HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

/// What the stored values of a flag say together, or one of them, which is on, off or something else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, HasLabel, HasColor)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[label("On")]
    #[color(Success)]
    On,
    #[label("Off")]
    #[color(Gray)]
    Off,
    /// On for some and off for others.
    #[label("On for some")]
    #[color(Info)]
    Mixed,
    /// Nobody has checked the flag, so its rule hasn't run.
    #[label("Not checked yet")]
    #[color(Gray)]
    Unchecked,
    /// The values aren't on or off, such as the name of a variant.
    #[label("Other")]
    #[color(Warning)]
    Other,
    /// The application's store doesn't list the values.
    #[label("Unknown")]
    #[color(Gray)]
    Unknown,
}

impl State {
    /// Reads a value as Laravel stores it.
    pub(crate) fn of(value: &str) -> Self {
        match value {
            "true" => Self::On,
            "false" => Self::Off,
            _ => Self::Other,
        }
    }
}

/// How the activity log names what is stored, none for nothing.
pub(crate) fn logged(state: Option<State>) -> Option<String> {
    state.map(|state| state.label().text())
}
