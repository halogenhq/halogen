use serde::{Deserialize, Serialize};

use super::SharedProps;
use crate::{SavedScreen, ScreenSource, ScreenView};

/// The props of the page that lists the saved screens, `Halogen/Screens/Index`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreensIndexProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The user's screens, then those that others share, each in title order.
    pub screens: Vec<SavedScreen>,
}

/// The props of a screen's page, `Halogen/Screens/Show`: a saved one, or one of a conversation that
/// nobody saved.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreensShowProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The screen, as the viewer sees it.
    pub view: ScreenView,
    /// What the panel keeps of it. Absent for a screen of a conversation.
    pub saved: Option<SavedScreen>,
    /// The call that composed it, which a save names. Absent for a saved one.
    pub source: Option<ScreenSource>,
}
