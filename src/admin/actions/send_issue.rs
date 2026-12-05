use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use laravel::time::Timestamp;

use super::send_test_issue::text;
use crate::admin::resources::IssueResource;
use crate::models::{Issue, IssuePolicy, IssueStatus, Subscriber, SubscriberStatus, User};

/// Sends an issue to every subscribed reader, from its View page, where the editor reads it through
/// first. Each email waits in the queue for the send to commit, and a sent issue no longer changes.
#[derive(Action)]
pub struct SendIssue;

impl Action<IssueResource> for SendIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send")
            .icon(Icon::Send)
            .requires_confirmation()
            .modal_description_with(|issue| format!("Every subscribed reader receives #{} now.", issue.number))
            .visible(|issue| issue.status != IssueStatus::Sent)
            .disabled(|issue| issue.sections.0.is_empty())
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send(user, issue))
    }

    async fn handle(issue: &mut Issue, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let readers = Subscriber::query()
            .filter(Subscriber::status.eq(SubscriberStatus::Subscribed))
            .get()
            .await?;
        let body = text(issue);
        for reader in &readers {
            let message = Message::new().subject(issue.subject.clone()).text(body.clone());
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
