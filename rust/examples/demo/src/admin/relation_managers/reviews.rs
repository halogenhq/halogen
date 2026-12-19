use halogen::action::{Actions, AssociateAction, DissociateAction, ViewAction};
use halogen::form::{Form, TextInput, Textarea};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color, Icon};

use crate::admin::newsroom::Newsroom;
use crate::models::{Post, User};

/// The posts a staff member reviews, which their record assigns to them and releases, among the
/// posts that the post resource gives the user, paged by cursor. A row opens the draft's title and
/// excerpt in a modal, so the reviewer reads what they review without leaving the staff record. The
/// tab counts the drafts that still await their review.
#[halogen::relation_manager(
    relationship = User::reviewed_posts,
    foreign_key = Post::reviewer_id,
    record_title_attribute = Post::title,
    title = Newsroom::StaffReviews,
    icon = Icon::ClipboardCheck
)]
impl halogen::RelationManagerHooks for ReviewsRelationManager {
    async fn badge(owner: &User) -> laravel::Result<Option<Badge>> {
        let awaiting = owner.reviewed_posts().filter(Post::published.eq(false)).count().await?;
        Ok((awaiting > 0).then(|| {
            Badge::new(awaiting)
                .color(Color::Warning)
                .tooltip(Newsroom::StaffAwaitingReview)
        }))
    }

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
                // A reviewer takes a writer's drafts together, so the queue sorts by its author, through its cursor too.
                TextColumn::relationship(Post::user, User::name)
                    .label(Newsroom::Author)
                    .url_to_related()
                    .sortable(),
            ))
            .cursor_paginate()
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        // A published post awaits no review. An editor narrows the drafts by author, section and stage in
        // the posts' own table as they hand them out.
        actions.add_with::<AssociateAction>(|associate| {
            associate
                .pick_from_table()
                .query_with(|query, _: &User| query.filter(Post::published.eq(false)))
        })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<DissociateAction>()
    }
}
