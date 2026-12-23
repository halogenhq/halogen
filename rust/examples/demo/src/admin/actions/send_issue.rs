use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::db::{self, col};
use laravel::lang;
use laravel::mail;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

use super::send_test_issue::email;
use crate::admin::resources::IssueResource;
use crate::events::IssueReachedReaders;
use crate::models::{Issue, IssuePolicy, IssueStatus, Subscriber, SubscriberStatus, User};

/// Sends an issue to every subscribed reader, from its View page, where the editor reads it through
/// first. Its note greets each reader by their own name. The send runs on the queue, since the list
/// runs to thousands of readers: the page answers at once, and a notification tells the editor how
/// many readers it reached. It marks the issue sent, which then no longer changes, and queues a job
/// for each reader, which waits for the send to commit.
#[derive(Action)]
pub struct SendIssue;

impl Action<IssueResource> for SendIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send")
            .past_label("Sent the issue")
            .requires_confirmation()
            .modal_description_with(|issue| {
                lang::get!("Every subscribed reader receives #:number now.", number = issue.number)
            })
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
        // Two editors may send one issue at once: the write that finds it unsent queues its emails.
        let claimed = Issue::query()
            .filter(Issue::id.eq(issue.id))
            .filter(Issue::status.ne(IssueStatus::Sent))
            .update()
            .status(IssueStatus::Sent)
            .sent_at(Some(Timestamp::now()))
            .readers(Some(i32::try_from(readers.len())?))
            .reached(Some(0))
            .await?;
        if claimed == 0 {
            return Err(laravel::abort_with(403, lang::get!("The issue is already sent.")));
        }
        issue.refresh().await?;
        for reader in &readers {
            SendIssueEmail {
                issue: issue.id,
                reader: reader.id,
            }
            .dispatch()
            .await?;
        }
        Ok(ActionResult::success(lang::choice!(
            readers.len(),
            "Sent to 1 reader.",
            "Sent to :count readers."
        )))
    }
}

/// One reader's copy of a sent issue. Each reader's is a job of its own, so that an address that the
/// mail server refuses fails that reader's alone, which an admin retries from the Failed jobs of the
/// Operations plugin.
#[derive(Clone, Debug, Queueable)]
pub struct SendIssueEmail {
    pub issue: i64,
    pub reader: i64,
}

#[job(name = "issues.send-email")]
impl SendIssueEmail {
    async fn handle(self) -> laravel::Result<()> {
        let mut issue = Issue::find_or_fail(self.issue).await?;
        // A draft, or an issue whose send rolled back, goes to no reader.
        if issue.status != IssueStatus::Sent {
            return Err(laravel::Error::msg(format!(
                "issue #{} hasn't been sent, so it goes to no reader",
                issue.number
            )));
        }
        let reader = Subscriber::find_or_fail(self.reader).await?;
        issue.load((Issue::lead, Issue::publication)).await?;
        let message = email(&issue, &reader.locale, |tag| reader.merge_tag(tag)).await?;
        mail::to(reader.email.as_str()).send(message).await?;
        // The reader has the email, so a count that fails must not send it again.
        if let Err(error) = count_reached(&mut issue).await {
            laravel::report(error);
        }
        Ok(())
    }
}

/// Counts one more reader of `issue`, and announces each whole percent alone, so that a send to thousands of readers
/// broadcasts a hundred times.
async fn count_reached(issue: &mut Issue) -> laravel::Result<()> {
    let publication = issue.publication.slug.clone();
    db::table("issues")
        .filter(col("id").eq(issue.id))
        .increment("reached", 1)
        .await?;
    issue.refresh().await?;
    let (Some(reached), Some(readers @ 1..)) = (issue.reached, issue.readers) else {
        return Ok(());
    };
    let percent = |reached: i32| i64::from(reached) * 100 / i64::from(readers);
    if percent(reached) > percent(reached - 1) {
        IssueReachedReaders {
            publication,
            issue: issue.id,
        }
        .dispatch()
        .await?;
    }
    Ok(())
}
