// The assistant's answers in a record's discussion. A question posts at once with a running answer, and a job asks the
// model outside the request, as the user who asked: it reads the discussion again under the access that they have then,
// before the model answers and before the answer is saved.

use std::sync::Arc;
use std::time::Duration;

use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::context::{self, Context};
use super::notifications::{deliverer, notify};
use super::prompt::{self, Prompt, ReadField, Said};
use super::store::{NewAnswer, NewMessage, StoredMessage, UserDiscussions};
use super::{DiscussionReason, Discussions, announce_to_all, mentions};
use crate::assistant::conversation::Assisted;
use crate::assistant::provider::FinishReason;
use crate::database_notifications::NotifiableKey;
use crate::i18n;
use crate::panel::AnyPanel;
use crate::schema::{DiscussionAnswerRead, DiscussionAnswerStatus};
use crate::workplace::Workplace;
use crate::{PanelUser, Resource};

const ANSWER_TOKENS: u32 = 1_500;
// Before the job's own, so that it still says that the answer failed.
const STEP_TIME: Duration = Duration::from_secs(80);

/// The assistant of `user` in the discussion `context`, or none where they may not ask it.
pub(crate) async fn asked_by<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    context: &Context,
    is_impersonating: bool,
) -> laravel::Result<Option<Assisted<U>>> {
    if !context.can_post || context.reads.is_none() {
        return Ok(None);
    }
    Assisted::serving(Arc::clone(panel), user.clone(), is_impersonating).await
}

pub(crate) async fn refuse_while_answering<U>(panel: &AnyPanel<U>, context: &Context) -> laravel::Result<()> {
    let place = panel.rows_place();
    if store(panel)?.is_answering(context.as_ref(place.key())).await? {
        return Err(laravel::abort_with(409, panel.trans("discussions.assistant.busy", &[])));
    }
    Ok(())
}

// Holds the record while `write` starts an answer, so that two questions at once start one.
async fn asking<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    write: impl Future<Output = laravel::Result<(String, String)>> + Send,
) -> laravel::Result<(String, String)> {
    let resource = resource(panel, context)?;
    let discussions = resource.discussions().ok_or_else(|| laravel::abort(404))?;
    let held = Box::pin(async move {
        refuse_while_answering(panel, context).await?;
        write.await
    });
    discussions.while_held(user, &context.route_key, held).await
}

/// Posts `message`, which asks the assistant, with an answer that runs: the IDs of both.
pub(crate) async fn post_question<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    message: NewMessage,
) -> laravel::Result<(String, String)> {
    let store = store(panel)?;
    let write = async {
        let (asker, thread) = (message.author.clone(), message.parent.clone());
        let question = store.post(message).await?;
        let answer = start(panel, context, asker, &question, thread).await?;
        Ok((question, answer))
    };
    asking(panel, user, context, write).await
}

/// Starts an answer in place of the failed one, `id`, which the user `asker` asked for: the ID of the one that runs.
pub(crate) async fn ask_again<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    id: &str,
    asker: Value,
) -> laravel::Result<String> {
    let store = store(panel)?;
    let write = async {
        let place = panel.rows_place();
        let failed = failed_answer(panel, context, id, &asker).await?;
        let question = failed.answer.map(|answer| answer.question).unwrap_or_default();
        let question = store
            .find(context.as_ref(place.key()), &question)
            .await?
            .filter(|question| question.deleted_at.is_none())
            .ok_or_else(|| laravel::abort_with(422, panel.trans("discussions.reply_gone", &[])))?;
        store.forget_message(id).await?;
        let answer = start(panel, context, asker.clone(), &question.id, question.parent).await?;
        Ok((question.id, answer))
    };
    let (_, answer) = asking(panel, user, context, write).await?;
    Ok(answer)
}

/// The answer `id`, which failed and which its asker alone has.
pub(crate) async fn failed_answer<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    id: &str,
    asker: &Value,
) -> laravel::Result<StoredMessage<U>> {
    let stored = store(panel)?
        .find(context.as_ref(panel.rows_place().key()), id)
        .await?
        .filter(StoredMessage::has_failed)
        .ok_or_else(|| laravel::abort(404))?;
    if !stored.is_by(asker)? {
        return Err(laravel::abort(404));
    }
    Ok(stored)
}

async fn start<U>(
    panel: &AnyPanel<U>,
    context: &Context,
    asker: Value,
    question: &str,
    thread: Option<String>,
) -> laravel::Result<String> {
    let answer = NewAnswer {
        asker,
        panel: panel.rows_place().key().to_owned(),
        context_type: context.context_type.clone(),
        context_key: context.key.clone(),
        question: question.to_owned(),
        thread: thread.unwrap_or_else(|| question.to_owned()),
    };
    store(panel)?.start_answer(answer).await
}

/// Queues the job that has the assistant write the answer `answer`, as `asker`.
pub(crate) async fn dispatch<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    asker: &Value,
    answer: String,
) -> laravel::Result<()> {
    let question = AskedQuestion {
        panel: panel.name(),
        context_type: context.context_type.clone(),
        context_key: context.key.clone(),
        channel: context.channel.clone(),
        answer,
        workplace: Workplace::current(),
    };
    AnswerDiscussion {
        user: NotifiableKey::new(asker),
        question,
    }
    .dispatch()
    .await?;
    Ok(())
}

/// What the queue keeps of a question, whose job reads the rest again.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AskedQuestion {
    panel: String,
    context_type: String,
    context_key: String,
    channel: Option<String>,
    answer: String,
    workplace: Workplace,
}

/// The job that has the assistant answer a question in a record's discussion, for as long as the user who
/// asked may still ask there. It runs once, since a second try would pay the provider again.
#[derive(Debug, Clone, Queueable)]
pub struct AnswerDiscussion {
    /// The user who asked, as the panel's users' table keys them.
    pub user: NotifiableKey,
    pub(crate) question: AskedQuestion,
}

impl AnswerDiscussion {
    /// The slug of the resource and the key of the record that the discussion is of.
    pub fn record(&self) -> (&str, &str) {
        (&self.question.context_type, &self.question.context_key)
    }
}

// Within the 90 seconds after which a queue of Laravel's hands a job out again.
#[job(name = "halogen.discussions.answer", tries = 1, timeout = 85.seconds())]
impl AnswerDiscussion {
    async fn handle(self) -> laravel::Result<()> {
        let panel = deliverer(&self.question.panel).await?;
        panel.answer(self.user, self.question).await
    }

    // Where the worker ended the job, which had no chance to say so.
    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        let panel = deliverer(&self.question.panel).await?;
        panel.fail_answer(self.question).await
    }
}

pub(super) async fn answer<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &NotifiableKey,
    question: &AskedQuestion,
) -> laravel::Result<()> {
    let answering = Answering {
        panel,
        store: store(panel)?,
        asker: user.decode()?,
        question,
    };
    if let Err(error) = answering.run().await {
        if !is_denial(&error) {
            laravel::report(error);
        }
        return fail(panel, question).await;
    }
    Ok(())
}

pub(super) async fn fail<U: PanelUser>(panel: &AnyPanel<U>, question: &AskedQuestion) -> laravel::Result<()> {
    if store(panel)?.fail_answer(&question.answer).await? {
        announce_to_all(panel, question.channel.as_deref(), &question.answer).await;
    }
    Ok(())
}

fn is_denial(error: &laravel::Error) -> bool {
    matches!(error.status().as_u16(), 403 | 404)
}

struct Answering<'a, U> {
    panel: &'a Arc<AnyPanel<U>>,
    store: &'a dyn UserDiscussions<U>,
    asker: Value,
    question: &'a AskedQuestion,
}

impl<U: PanelUser> Answering<'_, U> {
    async fn run(&self) -> laravel::Result<()> {
        let (user, context, assisted) = self.reach().await?;
        let Some((words, read)) = self.ask(&user, &context, &assisted).await? else {
            return Ok(());
        };
        // The asker may have lost their access while the model wrote.
        let (user, context, _) = self.reach().await?;
        let answer = &self.question.answer;
        if !self.store.complete_answer(answer, words.clone(), read).await? {
            return Ok(());
        }
        announce_to_all(self.panel, self.question.channel.as_deref(), answer).await;
        // The answer stands whatever comes of its notification.
        let name = self.panel.trans("assistant.title", &[]);
        if let Err(error) = notify(self.panel, name, &context, vec![user], DiscussionReason::Reply, &words).await {
            laravel::report(error);
        }
        Ok(())
    }

    // The discussion as the user who asked reaches it, in their tenant and language, or a denial.
    async fn reach(&self) -> laravel::Result<(U, Context, Assisted<U>)> {
        let denied = || laravel::abort(404);
        let users = self.store.users(std::slice::from_ref(&self.asker)).await?;
        let user = users.into_iter().next().ok_or_else(denied)?;
        self.question.workplace.authorize(&user).await?;
        i18n::share_attributes(&self.panel.localization.translator, &i18n::locale());
        let (kind, key) = (&self.question.context_type, &self.question.context_key);
        let context = context::stored(self.panel, &user, kind, key)
            .await?
            .ok_or_else(denied)?;
        let assisted = asked_by(self.panel, &user, &context, false).await?.ok_or_else(denied)?;
        Ok((user, context, assisted))
    }

    // None where nobody waits for the answer any more.
    async fn ask(
        &self,
        user: &U,
        context: &Context,
        assisted: &Assisted<U>,
    ) -> laravel::Result<Option<(String, DiscussionAnswerRead)>> {
        let place = self.panel.rows_place();
        let reference = context.as_ref(place.key());
        let running = self.store.find(reference, &self.question.answer).await?;
        let Some(answer) = running.and_then(|message| message.answer) else {
            return Ok(None);
        };
        if answer.status != DiscussionAnswerStatus::Running {
            return Ok(None);
        }
        let asked = self.store.find(reference, &answer.question).await?;
        let Some(asked) = asked.filter(|asked| asked.deleted_at.is_none()) else {
            self.store.forget_message(&self.question.answer).await?;
            announce_to_all(self.panel, self.question.channel.as_deref(), &self.question.answer).await;
            return Ok(None);
        };
        if assisted.over_budget().await?.is_some() {
            return Err(laravel::Error::msg(
                "the user's tokens of the day were spent before the assistant answered in a discussion",
            ));
        }
        let prompt = self.prompt(user, context, asked).await?;
        let instructions = prompt::instructions(assisted.instructions());
        let said = assisted
            .ask(instructions, prompt.text()?, ANSWER_TOKENS, STEP_TIME)
            .await?;
        let mut words = said.text.trim().to_owned();
        if words.is_empty() {
            return Err(laravel::Error::msg(
                "the AI provider answered a discussion with no words",
            ));
        }
        if said.finish_reason == FinishReason::Length {
            words.push('…');
        }
        let read = DiscussionAnswerRead {
            // With the question.
            messages: prompt.read() as u64 + 1,
            fields: prompt.fields.into_iter().map(|field| field.label).collect(),
        };
        Ok(Some((words, read)))
    }

    async fn prompt(&self, user: &U, context: &Context, asked: StoredMessage<U>) -> laravel::Result<Prompt> {
        let discussions = resource(self.panel, context)?;
        let discussions = discussions.discussions().ok_or_else(|| laravel::abort(404))?;
        let fields = discussions.discussion_values(user, &context.key).await?;
        Ok(Prompt {
            asker: mentions::shown(self.panel, user)?.name,
            locale: i18n::locale(),
            today: laravel::time::today().to_string(),
            messages: self.said(context, &asked.id).await?,
            fields: fields
                .into_iter()
                .map(|(label, value)| ReadField { label, value })
                .collect(),
            question: asked.body,
        })
    }

    // The messages before the answer but the question, newest first, and one more than an answer reads, which tells
    // that some are left out.
    async fn said(&self, context: &Context, question: &str) -> laravel::Result<Vec<Said>> {
        let place = self.panel.rows_place();
        let mut said = Vec::new();
        let mut before = self.question.answer.clone();
        while said.len() <= prompt::MESSAGES {
            let page = self
                .store
                .page(context.as_ref(place.key()), Some(&before), prompt::MESSAGES as u64 + 2)
                .await?;
            let Some(oldest) = page.last() else {
                break;
            };
            before = oldest.id.clone();
            for message in page {
                if message.id == question || message.deleted_at.is_some() || message.is_unfinished() {
                    continue;
                }
                let author = match (&message.answer, &message.author) {
                    (Some(_), _) => Some("Assistant".to_owned()),
                    (None, Some(author)) => Some(mentions::shown(self.panel, author)?.name),
                    (None, None) => None,
                };
                said.push(Said {
                    author,
                    text: message.body,
                });
            }
        }
        said.truncate(prompt::MESSAGES + 1);
        Ok(said)
    }
}

fn store<U>(panel: &AnyPanel<U>) -> laravel::Result<&dyn UserDiscussions<U>> {
    let discussions: Option<&Discussions<U>> = panel.features.discussions.as_ref();
    discussions
        .map(|discussions| &*discussions.store)
        .ok_or_else(|| laravel::abort(404))
}

fn resource<'a, U: PanelUser>(panel: &'a AnyPanel<U>, context: &Context) -> laravel::Result<&'a Arc<dyn Resource<U>>> {
    let slug = &context.context_type;
    let found = panel
        .resources
        .iter()
        .find(|resource| resource.identity().slug() == slug);
    found.ok_or_else(|| laravel::abort(404))
}
