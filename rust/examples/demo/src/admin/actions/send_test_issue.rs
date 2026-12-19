use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult};
use halogen_translatable::spatie_translatable::{HasTranslations, Translatable};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use laravel::view::{data, view};

use serde::Serialize;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::{IssueResource, meetup_time};
use crate::http::handlers::posts;
use crate::models::{Issue, IssuePolicy, Leadable, SubscriberTag, User};

/// Sends an issue to the editor's own address, to read it as the subscribers will, its note greeting
/// the editor. An issue without a section has nothing to read yet.
#[derive(Action)]
pub struct SendTestIssue;

impl Action<IssueResource> for SendTestIssue {
    type Input = ();

    fn definition(definition: ActionDefinition<Issue, ()>) -> ActionDefinition<Issue, ()> {
        definition
            .label(Newsroom::IssuesSendTest)
            .button()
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
        let message = email(issue, &user.locale, |tag| match tag {
            SubscriberTag::FirstName => first_name,
            SubscriberTag::Email => &user.email,
        })
        .await?;
        let subject = Newsroom::IssuesTestSubject.message_with(&[("subject", &issue.subject)]);
        mail::to(user).send(message.subject(subject)).await?;
        Ok(ActionResult::success(
            Newsroom::IssuesTestSent.message_with(&[("email", &user.email)]),
        ))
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

/// The issue's email: the preheader in `locale`, the reader's language, the editor's note, whose
/// merge tags read `tag`'s value for its reader, then what `issue` leads with, which is loaded, and
/// each section.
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
    let intro = halogen::rich_content::render(&issue.intro)
        .merge_tags_with(|name| tag(name).to_owned())
        .to_html()
        .await?;
    let (lead, sections) = (lead(issue)?, &issue.sections.0);
    Ok(Message::new()
        .subject(issue.subject.clone())
        .view(view("mail.issue", data! { preheader, lead, sections }).with_html("intro", intro)))
}
