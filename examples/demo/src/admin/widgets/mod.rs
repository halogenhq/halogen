//! The widgets of the dashboard (`crate::admin::dashboard`) and of the resources' pages.

mod activity;
mod latest_posts;
mod post_costs;
mod posts_overview;
mod tags_overview;

pub use activity::Activity;
pub use latest_posts::LatestPosts;
pub use post_costs::PostCosts;
pub use posts_overview::PostsOverview;
pub use tags_overview::TagsOverview;
