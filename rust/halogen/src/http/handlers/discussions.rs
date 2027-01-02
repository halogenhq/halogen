use laravel::http::StatusCode;
use laravel::http::header;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::routing::Router;
use laravel::session::Session;
use laravel::validation::{Rule, Rules};
use serde_json::Value;

use crate::accounts::impersonation;
use crate::assistant::conversation::Assisted;
use crate::discussions::context::{self, Context, DiscussionKey};
use crate::discussions::{
    DiscussionReason, NewMessage, StoredMessage, answers, markdown, mentions, mutes, notifications,
};
use crate::form::Wording;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser, schema};

const PER_PAGE: u64 = 50;

const LIMIT: Limit = Limit::per_minute(30);

#[laravel::query]
pub(crate) struct ThreadQuery {
    #[validate(max_length(26))]
    before: Option<String>,
    #[validate(max_length(26))]
    seen: Option<String>,
}

#[laravel::query]
pub(crate) struct MentionQuery {
    #[default]
    #[validate(max_length(100))]
    search: String,
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreMessage {
    body: String,
    parent_id: Option<String>,
    #[serde(default)]
    mentions: Vec<Value>,
    #[serde(default)]
    asks_assistant: bool,
}

impl StoreMessage {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field(
                "body",
                [
                    words.rule("validation.required", Rule::required()),
                    words.rule("validation.max.string", Rule::max_length(10_000)),
                ],
            )
            .field("parentId", [words.rule("validation.max.string", Rule::max_length(26))]))
    }
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateMessage {
    body: String,
    #[serde(default)]
    mentions: Vec<Value>,
}

impl UpdateMessage {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "body",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.max.string", Rule::max_length(10_000)),
            ],
        ))
    }
}

pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    let assisted = assisted(&panel, &user, &session, &context).await?;
    thread(&panel, &user, &context, query, assisted).await
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    let assisted = assisted(&panel, &user, &session, &context).await?;
    post(&panel, &user, &context, input, assisted).await
}

/// Has the assistant answer again a question of the user's that it failed to answer.
pub(crate) async fn answer<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    let assisted = assisted(&panel, &user, &session, &context).await?;
    ask_again(&panel, &user, &context, &id, assisted).await
}

pub(crate) async fn mentions<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<MentionQuery>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    candidates(&panel, &user, &context, &query.search).await
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
    Valid(input): Valid<UpdateMessage>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    edit(&panel, &user, &context, &id, input).await
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    delete(&panel, &user, &context, &id).await
}

pub(crate) async fn mute<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    set_muted(&panel, &user, &context, &id, true).await
}

pub(crate) async fn unmute<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    set_muted(&panel, &user, &context, &id, false).await
}

pub(crate) fn page_routes<P: Page, I: PanelId>(route: &mut Router, path: &str) {
    route.get(&format!("{path}/discussion"), page_index::<P, I>);
    route.post(&format!("{path}/discussion"), page_store::<P, I>);
    route.get(&format!("{path}/discussion/mentions"), page_mentions::<P, I>);
    route.patch(&format!("{path}/discussion/{{message}}"), page_update::<P, I>);
    route.delete(&format!("{path}/discussion/{{message}}"), page_destroy::<P, I>);
    route.post(&format!("{path}/discussion/{{message}}/mute"), page_mute::<P, I>);
    route.delete(&format!("{path}/discussion/{{message}}/mute"), page_unmute::<P, I>);
}

pub(crate) async fn page_index<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    thread(&panel, &user, &context, query, None).await
}

pub(crate) async fn page_store<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    post(&panel, &user, &context, input, None).await
}

pub(crate) async fn page_mentions<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Query(query): Query<MentionQuery>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    candidates(&panel, &user, &context, &query.search).await
}

pub(crate) async fn page_update<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
    Valid(input): Valid<UpdateMessage>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    edit(&panel, &user, &context, &id, input).await
}

pub(crate) async fn page_destroy<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    delete(&panel, &user, &context, &id).await
}

pub(crate) async fn page_mute<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    set_muted(&panel, &user, &context, &id, true).await
}

pub(crate) async fn page_unmute<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    set_muted(&panel, &user, &context, &id, false).await
}

async fn record<U: PanelUser>(panel: &AnyPanel<U>, user: &U, slug: &str, key: &str) -> laravel::Result<Context> {
    let resource = &panel.resource_at(user, slug).await?;
    context::record(panel, user, resource, DiscussionKey::Route(key))
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn page<P: Page>(panel: &AnyPanel<P::User>, user: &P::User) -> laravel::Result<Context> {
    let page = panel.find_page::<P>()?;
    context::page(panel, user, page)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn assisted<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    session: &Session,
    context: &Context,
) -> laravel::Result<Option<Assisted<U>>> {
    answers::asked_by(
        &panel.erased(),
        user,
        context,
        impersonation::is_impersonating(panel, session),
    )
    .await
}

async fn thread<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    query: ThreadQuery,
    assisted: Option<Assisted<U>>,
) -> laravel::Result<Response> {
    let store = &discussions(panel)?.store;
    let place = panel.rows_place();
    let reference = context.as_ref(place.key());
    let mut page = store.page(reference, query.before.as_deref(), PER_PAGE + 1).await?;
    let before = (page.len() as u64 > PER_PAGE).then(|| {
        page.truncate(PER_PAGE as usize);
        page.last().map(|message| message.id.clone())
    });
    let unread = store.unread(reference, user, query.seen.as_deref()).await?;
    let reader = mentions::key_of(user)?;
    let mutes = mutes::store(panel);
    let muted = match mutes {
        Some(mutes) => {
            let threads: Vec<String> = page
                .iter()
                .filter(|stored| stored.parent.is_none())
                .map(|stored| stored.id.clone())
                .collect();
            mutes.muted(user, place.key(), &threads).await?
        }
        None => Vec::new(),
    };
    let mut messages = Vec::with_capacity(page.len());
    for stored in page.into_iter().rev() {
        if stored.is_seen_by(&reader)? {
            let is_muted = (mutes.is_some() && stored.parent.is_none()).then(|| muted.contains(&stored.id));
            messages.push(message(panel, &reader, context, stored, is_muted)?);
        }
    }
    let assistant = match (assisted, &context.reads) {
        (Some(_), Some(reads)) => Some(schema::DiscussionAssistant {
            is_answering: store.is_answering(reference).await?,
            reads: reads.clone(),
        }),
        _ => None,
    };
    json(schema::DiscussionThread {
        messages,
        before: before.flatten(),
        unread,
        can_post: context.can_post,
        assistant,
    })
}

async fn post<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    input: StoreMessage,
    assisted: Option<Assisted<U>>,
) -> laravel::Result<Response> {
    if !context.can_post || input.asks_assistant && assisted.is_none() {
        return Err(laravel::abort(403));
    }
    throttle(user, context).await?;
    if input.asks_assistant
        && let Some(assisted) = &assisted
        && let Some(over) = admit(panel, context, assisted).await?
    {
        return Ok(over);
    }
    let discussions = discussions(panel)?;
    let place = panel.rows_place();
    let reference = context.as_ref(place.key());
    let parent = match input.parent_id.as_deref() {
        Some(id) => {
            let parent = discussions
                .store
                .find(reference, id)
                .await?
                .filter(|parent| parent.deleted_at.is_none())
                .ok_or_else(|| laravel::abort_with(422, panel.trans("discussions.reply_gone", &[])))?;
            // A reply to a reply joins its thread, which stays one level deep.
            Some(parent.parent.unwrap_or(parent.id))
        }
        None => None,
    };
    let author = mentions::key_of(user)?;
    let mentioned = mentions::readers(panel, user, context, &input.mentions).await?;
    let notified = mentioned
        .iter()
        .map(mentions::key_of)
        .collect::<laravel::Result<Vec<_>>>()?;
    let written = NewMessage {
        author: author.clone(),
        panel: place.key().to_owned(),
        context_type: context.context_type.clone(),
        context_key: context.key.clone(),
        parent: parent.clone(),
        body: input.body.clone(),
        mentions: notified.clone(),
    };
    let (id, answer) = if input.asks_assistant {
        let (id, answer) = answers::post_question(panel, user, context, written).await?;
        (id, Some(answer))
    } else {
        (discussions.store.post(written).await?, None)
    };
    let name = mentions::shown(panel, user)?.name;
    let notify =
        async |users, reason| notifications::notify(panel, name.clone(), context, users, reason, &input.body).await;
    notify(mentioned, DiscussionReason::Mention).await?;
    if let Some(thread) = &parent {
        let participants = discussions.store.participants(reference, thread).await?;
        let mut replied = Vec::new();
        for participant in participants {
            let key = mentions::key_of(&participant)?;
            if key != author
                && !notified.contains(&key)
                && !mutes::is_muted(panel, &participant, Some(thread)).await?
                && crate::discussions::notifications::may_read(panel, &participant, context).await?
            {
                replied.push(participant);
            }
        }
        notify(replied, DiscussionReason::Reply).await?;
    }
    crate::discussions::announce(panel, context.channel.as_deref(), &id).await;
    if let Some(answer) = answer {
        answers::dispatch(panel, context, &author, answer).await?;
    }
    let posted = posted(panel, user, context, &id, &input.mentions, &notified).await?;
    Ok((StatusCode::CREATED, [(header::CACHE_CONTROL, "no-store")], Json(posted)).into_response())
}

// A question that waits for a running answer takes nothing of the user's limits.
async fn admit<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    assisted: &Assisted<U>,
) -> laravel::Result<Option<Response>> {
    answers::refuse_while_answering(panel, context).await?;
    let over = assisted.count_question().await?;
    Ok(over.map(|over| over.into_response().with_header("cache-control", "no-store")))
}

async fn ask_again<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    id: &str,
    assisted: Option<Assisted<U>>,
) -> laravel::Result<Response> {
    let assisted = assisted.ok_or_else(|| laravel::abort(403))?;
    let asker = mentions::key_of(user)?;
    answers::failed_answer(panel, context, id, &asker).await?;
    throttle(user, context).await?;
    if let Some(over) = admit(panel, context, &assisted).await? {
        return Ok(over);
    }
    let answer = answers::ask_again(panel, user, context, id, asker.clone()).await?;
    crate::discussions::announce(panel, context.channel.as_deref(), &answer).await;
    answers::dispatch(panel, context, &asker, answer.clone()).await?;
    let posted = posted(panel, user, context, &answer, &[], &[]).await?;
    Ok((StatusCode::CREATED, [(header::CACHE_CONTROL, "no-store")], Json(posted)).into_response())
}

async fn edit<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    id: &str,
    input: UpdateMessage,
) -> laravel::Result<Response> {
    let discussions = discussions(panel)?;
    let author = mentions::key_of(user)?;
    let stored = writable(panel, context, id, &author).await?;
    if stored.answer.is_some() {
        return Err(laravel::abort(403));
    }
    throttle(user, context).await?;
    let mentioned = mentions::readers(panel, user, context, &input.mentions).await?;
    let notified = mentioned
        .iter()
        .map(mentions::key_of)
        .collect::<laravel::Result<Vec<_>>>()?;
    discussions.store.edit(id, input.body.clone(), notified.clone()).await?;
    // Only a mention that the edit adds notifies, so that fixing a typo notifies nobody twice.
    let mut added = Vec::new();
    for (user, key) in mentioned.into_iter().zip(&notified) {
        if !stored.mentions.contains(key) {
            added.push(user);
        }
    }
    let name = mentions::shown(panel, user)?.name;
    notifications::notify(panel, name, context, added, DiscussionReason::Mention, &input.body).await?;
    crate::discussions::announce(panel, context.channel.as_deref(), id).await;
    let posted = posted(panel, user, context, id, &input.mentions, &notified).await?;
    json(posted)
}

async fn delete<U: PanelUser>(panel: &AnyPanel<U>, user: &U, context: &Context, id: &str) -> laravel::Result<Response> {
    let author = mentions::key_of(user)?;
    let stored = writable(panel, context, id, &author).await?;
    let store = &discussions(panel)?.store;
    // An answer that never came leaves nothing.
    if stored.is_unfinished() {
        store.forget_message(id).await?;
    } else {
        store.delete(id).await?;
    }
    crate::discussions::announce(panel, context.channel.as_deref(), id).await;
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn candidates<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    search: &str,
) -> laravel::Result<Response> {
    if !context.can_post {
        return Err(laravel::abort(403));
    }
    json(mentions::candidates(panel, user, context, search).await?)
}

async fn writable<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    id: &str,
    author: &Value,
) -> laravel::Result<StoredMessage<U>> {
    let stored = discussions(panel)?
        .store
        .find(context.as_ref(panel.rows_place().key()), id)
        .await?
        .filter(|stored| stored.deleted_at.is_none())
        .ok_or_else(|| laravel::abort(404))?;
    if !stored.is_seen_by(author)? {
        return Err(laravel::abort(404));
    }
    if !stored.is_by(author)? && !context.can_moderate {
        return Err(laravel::abort(403));
    }
    Ok(stored)
}

async fn posted<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    id: &str,
    mentioned: &[Value],
    notified: &[Value],
) -> laravel::Result<schema::DiscussionPosted> {
    let stored = discussions(panel)?
        .store
        .find(context.as_ref(panel.rows_place().key()), id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let author = mentions::key_of(user)?;
    let is_muted = match stored.parent {
        None if mutes::store(panel).is_some() => Some(mutes::is_muted(panel, user, Some(id)).await?),
        _ => None,
    };
    Ok(schema::DiscussionPosted {
        message: message(panel, &author, context, stored, is_muted)?,
        unnotified: mentions::unnotified(mentioned, notified, &author),
    })
}

// A reply to a deleted message still notifies, so its thread can be muted too.
async fn set_muted<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    id: &str,
    is_muted: bool,
) -> laravel::Result<Response> {
    let mutes = mutes::store(panel).ok_or_else(|| laravel::abort(404))?;
    let place = panel.rows_place();
    discussions(panel)?
        .store
        .find(context.as_ref(place.key()), id)
        .await?
        .filter(|stored| stored.parent.is_none())
        .ok_or_else(|| laravel::abort(404))?;
    if is_muted {
        mutes.mute(user, place.key(), Some(id)).await?;
    } else {
        mutes.unmute(user, place.key(), Some(id)).await?;
    }
    Ok((StatusCode::NO_CONTENT, [(header::CACHE_CONTROL, "no-store")]).into_response())
}

fn message<U: PanelUser>(
    panel: &AnyPanel<U>,
    reader: &Value,
    context: &Context,
    stored: StoredMessage<U>,
    is_muted: Option<bool>,
) -> laravel::Result<schema::DiscussionMessage> {
    let is_own = stored.is_by(reader)?;
    let deleted = stored.deleted_at.is_some();
    let can_delete = !deleted && (is_own || context.can_moderate);
    let can_edit = can_delete && stored.answer.is_none();
    // The browser draws the assistant's Markdown, without its images and its links out of the panel.
    let shows_source = can_edit || stored.answer.is_some() && !deleted && !stored.is_unfinished();
    let author = stored
        .author
        .as_ref()
        .map(|author| mentions::shown(panel, author))
        .transpose()?;
    Ok(schema::DiscussionMessage {
        id: stored.id,
        parent_id: stored.parent,
        author,
        is_muted,
        is_own,
        body_html: if deleted || stored.answer.is_some() {
            String::new()
        } else {
            markdown::render(&stored.body)
        },
        body: shows_source.then_some(stored.body),
        created_at: stored.created_at,
        edited_at: stored.edited_at,
        deleted,
        can_edit,
        can_delete,
        answer: stored.answer.map(|answer| schema::DiscussionAnswer {
            status: answer.status,
            read: answer.read,
        }),
    })
}

async fn throttle<U: PanelUser>(user: &U, context: &Context) -> laravel::Result<()> {
    let key = format!(
        "halogen.discussion:{}:{}",
        mentions::key_of(user)?,
        context.context_type
    );
    rate_limit::attempt(&key, LIMIT).await??;
    Ok(())
}

fn discussions<U>(panel: &AnyPanel<U>) -> laravel::Result<&crate::discussions::Discussions<U>> {
    panel.features.discussions.as_ref().ok_or_else(|| laravel::abort(404))
}

fn json(value: impl serde::Serialize) -> laravel::Result<Response> {
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(value)).into_response())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::DiscussionMessageWrite;

    #[test]
    fn a_message_and_its_edit_read_the_contracts_body() {
        let write = DiscussionMessageWrite {
            body: "Ready, @Ada?".into(),
            parent_id: Some(Some("01JF6Z3Q8M5W7X9Y2A4B6C8D0E".into())),
            mentions: vec![json!(3)],
            asks_assistant: true,
        };
        let message: StoreMessage = serde_json::from_value(serde_json::to_value(&write).unwrap()).unwrap();
        assert_eq!(
            (message.body.as_str(), message.parent_id.as_deref()),
            ("Ready, @Ada?", Some("01JF6Z3Q8M5W7X9Y2A4B6C8D0E"))
        );
        assert_eq!(message.mentions, [json!(3)]);
        assert!(message.asks_assistant);
        let edit = DiscussionMessageWrite {
            parent_id: None,
            ..write
        };
        let edited: UpdateMessage = serde_json::from_value(serde_json::to_value(&edit).unwrap()).unwrap();
        assert_eq!((edited.body.as_str(), edited.mentions.len()), ("Ready, @Ada?", 1));
    }
}
