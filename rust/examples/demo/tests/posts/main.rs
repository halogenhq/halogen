//! The newsroom's posts: the resource's list, form, View page and the related records it shows,
//! actions, the pages beside them in its sub-navigation (Comments, Tags and the SEO preview), header
//! widget, the notifications its writes send, its review thread, the article its writer and editor
//! write together, the old links that the Redirects plugin keeps, and a roles plugin's grants over them.

#[path = "../support/mod.rs"]
mod support;

mod actions;
mod api;
mod archive;
mod blind_review;
mod bulk_actions;
mod collaboration;
mod conflicts;
mod crud;
mod discussions;
mod editable_cells;
mod export;
mod fields;
mod filter_fields;
mod form;
mod grants;
mod import;
mod infolist;
mod joined_sort;
mod mcp;
mod notifications;
mod option_forms;
mod page_actions;
mod policy_calls;
mod query_counts;
mod read_only;
mod realtime;
mod record_navigation;
mod records;
mod redirects;
mod relation_managers;
mod rich_content;
mod saved_views;
mod scoping;
mod screens;
mod spans;
mod sub_navigation;
mod table;
mod uploads;
mod view;
mod website;
mod widgets;
mod write_events;

use app::models::Post;
use halogen::testing::FormData;

/// The post form's input for an edit of `post`, which carries the values the form requires:
/// the title is required, and so are the excerpt of a ready post and the rights to a cover.
fn edit_of(post: &Post) -> FormData<Post> {
    FormData::new()
        .set(Post::title, post.title.as_str())
        .set(Post::excerpt, post.excerpt.clone())
        .set(Post::cover_licensed, post.cover_licensed)
}
