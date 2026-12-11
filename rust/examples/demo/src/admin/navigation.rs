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

/// What keeps the magazine's website working: the publication's settings, under one item of the
/// Administration desk and a sub-navigation, at `/admin/website`. The Redirects plugin's old links
/// and its page that checks where a reader's link leads belong here too, but a plugin crate's
/// resource and page can't join the host's cluster: the page sits beside it in the desk, and the
/// resource, which can't take the host's group either, among the items that lead the sidebar.
#[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;
