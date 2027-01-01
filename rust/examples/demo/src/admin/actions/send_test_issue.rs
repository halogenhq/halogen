use halogen::rich_content::{self, fill_merge_tags};
use halogen::{Action, ActionDefinition, ActionResult};
use halogen_translatable::spatie_translatable::{HasTranslations, Translatable};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail::{self, Message};
use laravel::view::{data, view};

use serde::Serialize;

use crate::admin::resources::meetup_time;
use crate::http::handlers::posts;
use crate::models::{Issue, IssuePolicy, Leadable, SubscriberTag, User};

/// Sends an issue to the editor's own address, to read it as the subscribers will, its subject and
/// note greeting the editor. An issue without a section has nothing to read yet.
#[derive(Action)]
pub struct SendTestIssue;

impl Action for SendTestIssue {
    type Model = Issue;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label("Send test")
            .past_label("Sent a test")
            .disabled_with(|issue| issue.sections.0.is_empty())
            // The mail server may take seconds to answer, while the desk goes on with the issue.
            .without_database_transactions()
    }

    async fn authorize(user: &User, issue: &Issue) -> laravel::Result<Access> {
        Ok(IssuePolicy::send_test(user, issue))
    }

    async fn handle(issue: &mut Issue, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        issue.load((Issue::lead, Issue::publication)).await?;
        let first_name = user.name.split_whitespace().next().unwrap_or_default();
        let value = |tag: SubscriberTag| match tag {
            SubscriberTag::FirstName => first_name,
            SubscriberTag::Email => user.email.as_str(),
        };
        let message = email(issue, &user.locale, value).await?;
        let subject = lang::get!("[Test] :subject", subject = fill_merge_tags(&issue.subject, value));
        mail::to(user).send(message.subject(subject)).await?;
        Ok(ActionResult::success(lang::get!(
            "Test sent to :email",
            email = user.email
        )))
    }
}

/// What the issue leads with, as its email shows it.
#[derive(Serialize)]
struct Lead<'a> {
    title: &'a str,
    /// A post's page on the website, once it's public.
    url: Option<String>,
    /// A post's excerpt, or when a meetup starts.
    summary: Option<String>,
}

fn lead(issue: &Issue) -> laravel::Result<Option<Lead<'_>>> {
    Ok(match &*issue.lead {
        Some(Leadable::Post(post)) => Some(Lead {
            title: &post.title,
            url: if post.is_public() {
                Some(posts::url(&issue.publication, post)?)
            } else {
                None
            },
            summary: post.excerpt.clone(),
        }),
        Some(Leadable::Meetup(meetup)) => Some(Lead {
            title: &meetup.title,
            url: None,
            summary: meetup_time(meetup),
        }),
        None => None,
    })
}

/// The issue's email: the preheader in `locale`, the reader's language, the editor's note, then what
/// `issue` leads with, which is loaded, and each section. The merge tags of the subject and the note
/// read `tag`'s value for its reader.
pub(super) async fn email<'a>(
    issue: &Issue,
    locale: &str,
    tag: impl Fn(SubscriberTag) -> &'a str + Send + Sync,
) -> laravel::Result<Message> {
    let settings = Translatable::from_config(&laravel::config());
    let preheader = issue
        .clone()
        .translations(&settings)
        .get_translation("preheader", locale, true)?;
    let intro = rich_content::render(&issue.intro)
        .merge_tags_with(|name| tag(name).to_owned())
        .to_html()
        .await?;
    let (lead, sections) = (lead(issue)?, &issue.sections.0);
    Ok(Message::new()
        .subject(fill_merge_tags(&issue.subject, &tag))
        .view(view("mail.issue", data! { preheader, lead, sections }).with_html("intro", intro)))
}
