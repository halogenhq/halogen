use halogen::{HasColor, HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

/// Which text of a language goes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, HasLabel, HasColor)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The language has no text of its own, so the next one goes out, in the end the code's.
    #[label("Default")]
    #[color(Gray)]
    Default,
    /// The team's.
    #[label("Changed")]
    #[color(Info)]
    Changed,
    /// The default, since the team's text names a tag that is gone, or lacks one that the email needs.
    #[label("Needs attention")]
    #[color(Danger)]
    NeedsAttention,
}
