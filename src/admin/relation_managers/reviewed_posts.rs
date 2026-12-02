use halogen::Icon;
use halogen::action::{AssociateAction, DissociateAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RecordActions};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, User};

/// The posts a user reviews, which their edit page assigns to them and takes off them, among the
/// posts that the post resource gives the editor, paged by cursor.
#[halogen::relation_manager(
    relationship = User::reviewed_posts,
    foreign_key = Post::reviewer_id,
    record_title_attribute = "title",
    label = "Reviews",
    icon = Icon::ClipboardCheck
)]
impl ReviewedPostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).searchable(),
                TextColumn::relationship(Post::user, User::name).label("Author"),
            ))
            .cursor_paginate()
    }

    fn header_actions(actions: HeaderActions) -> HeaderActions {
        actions.add::<AssociateAction>()
    }

    fn record_actions(actions: RecordActions) -> RecordActions {
        actions.add::<DissociateAction>()
    }
}
