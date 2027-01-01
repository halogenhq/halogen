//! The magazine's desks, which group the panel's sidebar, and the clusters within them.

use halogen::Icon;

/// A desk of the magazine: a group of the sidebar, which its resources and pages join by value, so
/// that a misspelt desk doesn't compile. Each is headed in the staff member's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Desk {
    #[label("Newsroom")]
    Newsroom,
    #[label("Events")]
    Events,
    #[label("Audience")]
    Audience,
    #[label("Administration")]
    Administration,
}

/// What keeps the magazine's website working, under one item of the Administration desk and a
/// sub-navigation, at `/admin/website`: the publication's settings, and the Redirects plugin's redirects
/// and missing pages, which the panel files here.
#[derive(halogen::Cluster)]
#[cluster(title = "Website", navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;

/// The work that the website and the newsletter do outside a request, under one item of the
/// Administration desk and a sub-navigation, at `/admin/operations`: the Operations plugin's queues,
/// failed and finished jobs, batches, workflows' runs, the schedule's tasks and the editors' own, the Webhooks
/// plugin's partners, deliveries and received calls, and the Feature flags plugin's flags, which the panel files here.
#[derive(halogen::Cluster)]
#[cluster(title = "Operations", navigation_icon = Icon::ServerCog, navigation_group = Desk::Administration)]
pub struct OperationsCluster;
