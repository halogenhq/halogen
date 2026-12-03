use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::mail::{self, Message};

use crate::admin::resources::IssueResource;
use crate::models::{Issue, IssuePolicy, User};

/// Sends an issue to the editor's own address, to read it as the subscribers will.
#[derive(Action)]
pub struct SendTestIssue;

impl Action<IssueResource> for SendTestIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition.label("Send test").icon(Icon::MailCheck)
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send_test(user, issue))
    }

    async fn handle(issue: &mut Issue, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let message = Message::new()
            .subject(format!("[Test] {}", issue.subject))
            .text(issue.intro.clone().unwrap_or_default());
        mail::to(user).send(message).await?;
        Ok(ActionResult {
            notification: Some(Notification::new(format!("Test sent to {}.", user.email)).status(Status::Success)),
            ..ActionResult::default()
        })
    }
}
