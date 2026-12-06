use halogen::Icon;
use halogen::action::{Actions, AssociateAction, DissociateAction, ViewAction};
use halogen::form::{Form, TextInput, Textarea};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};

use crate::models::{Post, User};

/// The posts a staff member reviews, which their record assigns to them and releases, among the
/// posts that the post resource gives the user, paged by cursor. A row opens the draft's title and
/// excerpt in a modal, so the reviewer reads what they review without leaving the staff record.
#[halogen::relation_manager(
    relationship = User::reviewed_posts,
    foreign_key = Post::reviewer_id,
    record_title_attribute = Post::title,
    label = "Reviews",
    icon = Icon::ClipboardCheck
)]
impl ReviewsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Textarea::new(Post::excerpt).rows(3),
        ))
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
        // A published post awaits no review.
        actions.add_with::<AssociateAction>(|associate| {
            associate.options_scope(|query, _: &User| query.filter(Post::published.eq(false)))
        })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<DissociateAction>()
    }
}
