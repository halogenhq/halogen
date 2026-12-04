use halogen::Icon;
use halogen::action::{AssociateAction, DissociateAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RecordActions};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, User};

/// The posts a staff member reviews, which their record assigns to them and releases, among the
/// posts that the post resource gives the user, paged by cursor.
#[halogen::relation_manager(
    relationship = User::reviewed_posts,
    foreign_key = Post::reviewer_id,
    record_title_attribute = Post::title,
    label = "Reviews",
    icon = Icon::ClipboardCheck
)]
impl ReviewsRelationManager {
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

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AssociateAction>()
    }

    fn record_actions(actions: RecordActions<Self>) -> RecordActions<Self> {
        actions.add::<DissociateAction>()
    }
}
