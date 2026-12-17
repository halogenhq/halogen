use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::mail;
use laravel::time::Timestamp;

use super::send_test_issue::email;
use crate::admin::resources::IssueResource;
use crate::models::{Issue, IssuePolicy, IssueStatus, Subscriber, SubscriberStatus, User};

/// Sends an issue to every subscribed reader, from its View page, where the editor reads it through
/// first. Its note greets each reader by their own name. The send runs on the queue, since the list
/// runs to thousands of readers: the page answers at once, and a notification tells the editor how
/// many readers it reached. Each email waits in the queue for the send to commit, and a sent issue no
/// longer changes.
#[derive(Action)]
pub struct SendIssue;

impl Action<IssueResource> for SendIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send")
            .requires_confirmation()
            .modal_description_with(|issue| format!("Every subscribed reader receives #{} now.", issue.number))
            .queued()
            .visible_with(|issue| issue.status != IssueStatus::Sent)
            .disabled_with(|issue| issue.sections.0.is_empty())
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send(user, issue))
    }

    async fn handle(issue: &mut Issue, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let readers = Subscriber::query()
            .filter(Subscriber::publication_id.eq(issue.publication_id))
            .filter(Subscriber::status.eq(SubscriberStatus::Subscribed))
            .get()
            .await?;
        issue.load((Issue::lead, Issue::publication)).await?;
        for reader in &readers {
            let message = email(issue, |tag| reader.merge_tag(tag)).await?;
            mail::to(reader.email.as_str()).queue(message).await?;
        }
        issue
            .update()
            .status(IssueStatus::Sent)
            .sent_at(Some(Timestamp::now()))
            .await?;
        Ok(ActionResult::success(match readers.len() {
            1 => "Sent to 1 reader.".to_owned(),
            count => format!("Sent to {count} readers."),
        }))
    }
}
