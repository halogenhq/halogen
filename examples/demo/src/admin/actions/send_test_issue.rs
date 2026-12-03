use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::mail::{self, Message};

use crate::admin::resources::IssueResource;
use crate::models::{Issue, IssuePolicy, IssueSection, User};

/// Sends an issue to the editor's own address, to read it as the subscribers will. An issue without
/// a section has nothing to read yet.
#[derive(Action)]
pub struct SendTestIssue;

impl Action<IssueResource> for SendTestIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send test")
            .icon(Icon::MailCheck)
            .button()
            .disabled(|issue| issue.sections.0.is_empty())
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send_test(user, issue))
    }

    async fn handle(issue: &mut Issue, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let message = Message::new()
            .subject(format!("[Test] {}", issue.subject))
            .text(text(issue));
        mail::to(user).send(message).await?;
        Ok(ActionResult {
            notification: Some(Notification::new(format!("Test sent to {}.", user.email)).status(Status::Success)),
            ..ActionResult::default()
        })
    }
}

/// The issue as plain text: the editor's note, then each section.
fn text(issue: &Issue) -> String {
    let sections = issue.sections.0.iter().map(|section| match section {
        IssueSection::Heading(heading) => format!("## {}", heading.content),
        IssueSection::Story(story) => format!("{}\n{}\n{}", story.title, story.summary, story.url),
        IssueSection::Sponsor(sponsor) => format!("Sponsored by {}: {}\n{}", sponsor.name, sponsor.blurb, sponsor.url),
    });
    issue
        .intro
        .iter()
        .cloned()
        .chain(sections)
        .collect::<Vec<_>>()
        .join("\n\n")
}
