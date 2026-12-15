//! The magazine's desks, which group the panel's sidebar, and the clusters within them.

use halogen::Icon;

/// A desk of the magazine: a group of the sidebar, which its resources and pages join by value, so
/// that a misspelt desk doesn't compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Desk {
    Newsroom,
    Events,
    Audience,
    Administration,
}

/// What keeps the magazine's website working, under one item of the Administration desk and a
/// sub-navigation, at `/admin/website`: the publication's settings, and the Redirects plugin's old
/// links and its page that checks where a reader's link leads, which the panel files here.
#[derive(halogen::Cluster)]
#[cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;
