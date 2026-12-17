use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use laravel::view::{data, view};

use crate::admin::resources::IssueResource;
use crate::models::{Issue, IssuePolicy, SubscriberTag, User};

/// Sends an issue to the editor's own address, to read it as the subscribers will, its note greeting
/// the editor. An issue without a section has nothing to read yet.
#[derive(Action)]
pub struct SendTestIssue;

impl Action<IssueResource> for SendTestIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send test")
            .button()
            .disabled_with(|issue| issue.sections.0.is_empty())
            // The mail server may take seconds to answer, while the desk goes on with the issue.
            .without_database_transactions()
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send_test(user, issue))
    }

    async fn handle(issue: &mut Issue, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let first_name = user.name.split_whitespace().next().unwrap_or_default();
        let message = email(issue, |tag| match tag {
            SubscriberTag::FirstName => first_name,
            SubscriberTag::Email => &user.email,
        })
        .await?;
        mail::to(user)
            .send(message.subject(format!("[Test] {}", issue.subject)))
            .await?;
        Ok(ActionResult::success(format!("Test sent to {}.", user.email)))
    }
}

/// The issue's email: the editor's note, whose merge tags read `tag`'s value for its reader, then
/// each section.
pub(super) async fn email<'a>(
    issue: &Issue,
    tag: impl Fn(SubscriberTag) -> &'a str + Send + Sync,
) -> laravel::Result<Message> {
    let intro = halogen::rich_content::render(&issue.intro)
        .merge_tags_with(|name| tag(name).to_owned())
        .to_html()
        .await?;
    let sections = &issue.sections.0;
    Ok(Message::new()
        .subject(issue.subject.clone())
        .view(view("mail.issue", data! { sections }).with_html("intro", intro)))
}
