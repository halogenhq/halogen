//! The magazine's side of the Tags plugin (`halogen-tags`, from a repository of its own): the meetups' topics, Spatie's
//! tags of the type `topic`, which the editors name in English and Vietnamese, since the meetups serve both titles and
//! both communities.

use halogen_tags::{Tags, TagsPage, TagsPlugin, TagsUser};

use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::models::{Meetup, MeetupPolicy, User};

/// The editors keep the topics, as they keep the posts' taxonomy.
impl TagsUser for User {
    fn can_manage_tags(&self) -> bool {
        self.role.can_edit()
    }
}

/// A meetup's topics, among which the community team chooses, and which an editor names as they type.
pub fn topics() -> Tags<Meetup> {
    Tags::of_type("topic").creates_tags_for(MeetupPolicy::create_topics)
}

/// The Topics page at the Events desk, after the calendar, over one set of topics that both titles share, as they
/// share the meetups. A deleted meetup's topics come off it.
pub fn plugin() -> TagsPlugin {
    TagsPlugin::default()
        .page(
            TagsPage::of_type("topic")
                .slug("topics")
                .model_label(Newsroom::TopicsModel)
                .plural_model_label(Newsroom::TopicsPlural)
                .navigation_group(Desk::Events)
                .navigation_sort(4),
        )
        .shared_type("topic")
        .owner::<Meetup>()
}
