use halogen::action::{Actions, AssociateAction, CreateAction, DissociateAction, EditAction};
use halogen::form::{Form, Operation, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::{Color, HasOptions, Icon};
use laravel::lang;

use crate::models::{Issue, IssueStatus, Meetup, Post, User};

/// The issues that lead with a post, on the post's pages. An editor drafts the issue that leads
/// with the post from here, or makes a draft lead with it, and lets it go. The issue's
/// `#[morph_to]` relation `lead` holds the post's type and key.
#[halogen::relation_manager(
    relationship = Post::issues,
    morph_to = Issue::lead,
    record_title_attribute = Issue::subject,
    title = "Issues that led with it",
    icon = Icon::Send
)]
impl halogen::RelationManagerHooks for PostIssuesRelationManager {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number)
                .required()
                .min_value(1)
                .unique()
                .disabled_on(Operation::Edit),
            TextInput::new(Issue::subject).required().max_length(150),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table
            .columns((
                TextColumn::new(Issue::number).prefix("#").sortable(),
                TextColumn::new(Issue::subject).searchable().limit(60).grow(),
                TextColumn::new(Issue::status)
                    .badge()
                    .labels(IssueStatus::options())
                    .colors([
                        (IssueStatus::Scheduled, Color::Warning),
                        (IssueStatus::Sent, Color::Success),
                    ]),
                TextColumn::new(Issue::send_at).label("Sends").date_time(),
            ))
            .default_sort(Issue::number, SortDirection::Desc)
    }

    async fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        sent(issue)
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>().add_with::<AssociateAction>(|associate| {
            associate.query_with(|query, _: &User| query.filter(Issue::status.ne(IssueStatus::Sent)))
        })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add_with::<DissociateAction>(|dissociate| {
            dissociate.visible_with(|issue| issue.status != IssueStatus::Sent)
        })
    }
}

/// The issues that lead with a meetup, on the meetup's pages, where the community team sees which
/// issue announces it.
#[halogen::relation_manager(
    relationship = Meetup::issues,
    morph_to = Issue::lead,
    record_title_attribute = Issue::subject,
    title = "Issues that led with it",
    icon = Icon::Send
)]
impl halogen::RelationManagerHooks for MeetupIssuesRelationManager {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number)
                .required()
                .min_value(1)
                .unique()
                .disabled_on(Operation::Edit),
            TextInput::new(Issue::subject).required().max_length(150),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table
            .columns((
                TextColumn::new(Issue::number).prefix("#").sortable(),
                TextColumn::new(Issue::subject).searchable().limit(60).grow(),
                TextColumn::new(Issue::status)
                    .badge()
                    .labels(IssueStatus::options())
                    .colors([
                        (IssueStatus::Scheduled, Color::Warning),
                        (IssueStatus::Sent, Color::Success),
                    ]),
                TextColumn::new(Issue::send_at).label("Sends").date_time(),
            ))
            .default_sort(Issue::number, SortDirection::Desc)
    }

    async fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        sent(issue)
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>().add_with::<AssociateAction>(|associate| {
            associate.query_with(|query, _: &User| query.filter(Issue::status.ne(IssueStatus::Sent)))
        })
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add_with::<DissociateAction>(|dissociate| {
            dissociate.visible_with(|issue| issue.status != IssueStatus::Sent)
        })
    }
}

/// The readers have a sent issue already, so its lead stays as it went out.
fn sent(issue: &Issue) -> Option<String> {
    (issue.status == IssueStatus::Sent).then(|| lang::get!("This issue has been sent, so it can't change."))
}
