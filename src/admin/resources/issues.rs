use halogen::form::{Form, MarkdownEditor, Operation, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasOptions, Icon};

use crate::models::{Issue, IssuePolicy, IssueStatus};

/// The newsletter's issues.
#[halogen::resource(
    model = Issue,
    policy = IssuePolicy,
    navigation_icon = Icon::Send,
    navigation_group = "Audience",
    navigation_sort = 2,
    record_title_attribute = "subject"
)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number)
                .required()
                .min_value(1)
                .unique()
                .disabled_on(Operation::Edit),
            TextInput::new(Issue::subject).required().max_length(150),
            TextInput::new(Issue::preheader).max_length(150),
            MarkdownEditor::new(Issue::intro).max_length(2_000),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((
            TextColumn::new(Issue::number).prefix("#").sortable(),
            TextColumn::new(Issue::subject).searchable().limit(60),
            TextColumn::new(Issue::status).badge().labels(IssueStatus::options()),
            TextColumn::new(Issue::sent_at).date_time().sortable(),
        ))
    }
}
