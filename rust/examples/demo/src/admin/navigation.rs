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

/// What keeps the magazine's website working: the publication's settings, the old links that the
/// redirects keep and the page that checks where a reader's link leads. They share one item of the
/// Administration desk and a sub-navigation, under `/admin/website`, since the editors who look after
/// the website move between them.
#[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;
