//! The magazine's desks, which group the panel's sidebar, and the clusters within them.

use halogen::Icon;

use super::newsroom::Newsroom;

/// A desk of the magazine: a group of the sidebar, which its resources and pages join by value, so
/// that a misspelt desk doesn't compile. Each is headed in the staff member's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Desk {
    #[label(Newsroom::NewsroomDesk)]
    Newsroom,
    #[label(Newsroom::EventsDesk)]
    Events,
    #[label(Newsroom::AudienceDesk)]
    Audience,
    #[label(Newsroom::AdministrationDesk)]
    Administration,
}

/// What keeps the magazine's website working, under one item of the Administration desk and a
/// sub-navigation, at `/admin/website`: the publication's settings, and the Redirects plugin's old
/// links and its page that checks where a reader's link leads, which the panel files here.
#[derive(halogen::Cluster)]
#[cluster(title = Newsroom::Website, navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;

/// The work that the website and the newsletter do outside a request, under one item of the
/// Administration desk and a sub-navigation, at `/admin/operations`: the Operations plugin's queues,
/// failed jobs, batches, workflows' runs and the schedule's tasks, which the panel files here.
#[derive(halogen::Cluster)]
#[cluster(title = Newsroom::Operations, navigation_icon = Icon::ServerCog, navigation_group = Desk::Administration)]
pub struct OperationsCluster;
