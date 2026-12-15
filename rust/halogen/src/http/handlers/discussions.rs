//! The discussions of records and pages, which their sheets read and write as JSON: `GET` and `POST
//! {context}/discussion`, the mention picker's `GET {context}/discussion/mentions?search=`, and
//! `PATCH` and `DELETE {context}/discussion/{message}`, where the context is
//! `{panel}/{resource}/{key}` or `{panel}/{page}`. Every request asks the context's access again
//! (see [`crate::discussions`]).

use laravel::http::StatusCode;
use laravel::http::header;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::routing::Router;
use serde_json::Value;

use crate::PanelId;
use crate::discussions::context::{self, Context, DiscussionKey};
use crate::discussions::{DiscussionDelivery, DiscussionReason, NewMessage, StoredMessage, markdown, mentions};
use crate::http::PanelUser;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Notification, NotificationAction, Panel, schema};

/// How many messages a page of the discussion holds.
const PER_PAGE: u64 = 50;

/// The messages one user may post or edit a minute.
const LIMIT: Limit = Limit::per_minute(30);

/// How much of a message a notification quotes.
const EXCERPT: usize = 140;

/// The query string of a page of the discussion: the cursor of an older page, and the message that
/// the reader saw last, which the unread count starts after.
#[laravel::query]
pub(crate) struct ThreadQuery {
    #[validate(max_length(26))]
    before: Option<String>,
    #[validate(max_length(26))]
    seen: Option<String>,
}

/// The mention picker's search.
#[laravel::query]
pub(crate) struct MentionQuery {
    #[default]
    #[validate(max_length(100))]
    search: String,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreMessage {
    /// The message, as Markdown.
    #[validate(required, max_length(10000))]
    body: String,
    /// The message that it replies to.
    #[validate(max_length(26))]
    parent_id: Option<String>,
    /// The keys of the users whom it mentions.
    #[serde(default)]
    mentions: Vec<Value>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateMessage {
    /// The message's new text, as Markdown.
    #[validate(required, max_length(10000))]
    body: String,
    /// The keys of the users whom it mentions.
    #[serde(default)]
    mentions: Vec<Value>,
}

/// A page of a record's discussion: its newest messages, or those before `?before=`.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    thread(&panel, &user, &context, query).await
}

/// Posts a message, or a reply, in a record's discussion.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    post(&panel, &user, &context, input).await
}

/// The users whom a record's discussion may mention.
pub(crate) async fn mentions<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<MentionQuery>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    candidates(&panel, &user, &context, &query.search).await
}

/// Edits a message of a record's discussion.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
    Valid(input): Valid<UpdateMessage>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    edit(&panel, &user, &context, &id, input).await
}

/// Deletes a message of a record's discussion.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    delete(&panel, &user, &context, &id).await
}

/// Adds the discussion's routes of the page `P` at `path`.
pub(crate) fn page_routes<P: Page, I: PanelId>(route: &mut Router, path: &str) {
    route.get(&format!("{path}/discussion"), page_index::<P, I>);
    route.post(&format!("{path}/discussion"), page_store::<P, I>);
    route.get(&format!("{path}/discussion/mentions"), page_mentions::<P, I>);
    route.patch(&format!("{path}/discussion/{{message}}"), page_update::<P, I>);
    route.delete(&format!("{path}/discussion/{{message}}"), page_destroy::<P, I>);
}

/// A page of the page `P`'s discussion.
pub(crate) async fn page_index<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    thread(&panel, &user, &context, query).await
}

/// Posts a message, or a reply, in the page `P`'s discussion.
pub(crate) async fn page_store<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    post(&panel, &user, &context, input).await
}

/// The users whom the page `P`'s discussion may mention.
pub(crate) async fn page_mentions<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Query(query): Query<MentionQuery>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    candidates(&panel, &user, &context, &query.search).await
}

/// Edits a message of the page `P`'s discussion.
pub(crate) async fn page_update<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
    Valid(input): Valid<UpdateMessage>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    edit(&panel, &user, &context, &id, input).await
}

/// Deletes a message of the page `P`'s discussion.
pub(crate) async fn page_destroy<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    delete(&panel, &user, &context, &id).await
}

/// The discussion of the record of the resource at `slug` whose route key is `key`: a `404` when
/// the user may not read it.
async fn record<U: PanelUser>(panel: &AnyPanel<U>, user: &U, slug: &str, key: &str) -> laravel::Result<Context> {
    let resource = &panel.resource_at(user, slug).await?;
    context::record(panel, user, resource, DiscussionKey::Route(key))
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// The discussion of the page `P`: a `404` when the user may not open the page.
async fn page<P: Page>(panel: &AnyPanel<P::User>, user: &P::User) -> laravel::Result<Context> {
    let page = panel.find_page::<P>()?;
    context::page(panel, user, page)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn thread<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    query: ThreadQuery,
) -> laravel::Result<Response> {
    let store = &discussions(panel)?.store;
    let reference = context.as_ref(&panel.path);
    let mut page = store.page(reference, query.before.as_deref(), PER_PAGE + 1).await?;
    let before = (page.len() as u64 > PER_PAGE).then(|| {
        page.truncate(PER_PAGE as usize);
        page.last().map(|message| message.id.clone())
    });
    let unread = store.unread(reference, user, query.seen.as_deref()).await?;
    let reader = mentions::key_of(user)?;
    let messages = page
        .into_iter()
        .rev()
        .map(|stored| message(panel, &reader, context, stored))
        .collect::<laravel::Result<_>>()?;
    json(schema::DiscussionThread {
        messages,
        before: before.flatten(),
        unread,
        can_post: context.can_post,
    })
}

async fn post<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    input: StoreMessage,
) -> laravel::Result<Response> {
    if !context.can_post {
        return Err(laravel::abort(403));
    }
    throttle(panel, user, context).await?;
    let discussions = discussions(panel)?;
    let reference = context.as_ref(&panel.path);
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
    let id = discussions
        .store
        .post(NewMessage {
            author: author.clone(),
            panel: panel.path.to_string(),
            context_type: context.context_type.clone(),
            context_key: context.key.clone(),
            parent: parent.clone(),
            body: input.body.clone(),
            mentions: notified.clone(),
        })
        .await?;
    notify(panel, user, context, mentioned, DiscussionReason::Mention, &input.body).await?;
    if let Some(thread) = &parent {
        let participants = discussions.store.participants(reference, thread).await?;
        let mut replied = Vec::new();
        for participant in participants {
            let key = mentions::key_of(&participant)?;
            if key != author
                && !notified.contains(&key)
                && crate::discussions::notifications::may_read(panel, &participant, context).await?
            {
                replied.push(participant);
            }
        }
        notify(panel, user, context, replied, DiscussionReason::Reply, &input.body).await?;
    }
    crate::discussions::announce(panel, context.channel.as_deref(), &id).await;
    let posted = posted(panel, context, &id, &author, &input.mentions, &notified).await?;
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
    throttle(panel, user, context).await?;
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
    notify(panel, user, context, added, DiscussionReason::Mention, &input.body).await?;
    crate::discussions::announce(panel, context.channel.as_deref(), id).await;
    let posted = posted(panel, context, id, &author, &input.mentions, &notified).await?;
    json(posted)
}

async fn delete<U: PanelUser>(panel: &AnyPanel<U>, user: &U, context: &Context, id: &str) -> laravel::Result<Response> {
    let author = mentions::key_of(user)?;
    writable(panel, context, id, &author).await?;
    discussions(panel)?.store.delete(id).await?;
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

/// The message `id` of the discussion, which `author` wrote or the reader moderates: a `404` when
/// the discussion has no such message, or it was deleted, and a `403` when it isn't theirs.
async fn writable<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    id: &str,
    author: &Value,
) -> laravel::Result<StoredMessage<U>> {
    let stored = discussions(panel)?
        .store
        .find(context.as_ref(&panel.path), id)
        .await?
        .filter(|stored| stored.deleted_at.is_none())
        .ok_or_else(|| laravel::abort(404))?;
    if !is_author(&stored, author)? && !context.can_moderate {
        return Err(laravel::abort(403));
    }
    Ok(stored)
}

/// The message `id` as its author sees it, with the mentions among `mentioned` that `notified`
/// doesn't hold.
async fn posted<U: PanelUser>(
    panel: &AnyPanel<U>,
    context: &Context,
    id: &str,
    author: &Value,
    mentioned: &[Value],
    notified: &[Value],
) -> laravel::Result<schema::DiscussionPosted> {
    let stored = discussions(panel)?
        .store
        .find(context.as_ref(&panel.path), id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(schema::DiscussionPosted {
        message: message(panel, author, context, stored)?,
        unnotified: mentions::unnotified(mentioned, notified, author),
    })
}

/// `stored` as `reader` sees it.
fn message<U: PanelUser>(
    panel: &AnyPanel<U>,
    reader: &Value,
    context: &Context,
    stored: StoredMessage<U>,
) -> laravel::Result<schema::DiscussionMessage> {
    let is_own = is_author(&stored, reader)?;
    let deleted = stored.deleted_at.is_some();
    let can_edit = !deleted && (is_own || context.can_moderate);
    let author = stored
        .author
        .as_ref()
        .map(|author| mentions::shown(panel, author))
        .transpose()?;
    Ok(schema::DiscussionMessage {
        id: stored.id,
        parent_id: stored.parent,
        author,
        is_own,
        body_html: if deleted {
            String::new()
        } else {
            markdown::render(&stored.body)
        },
        body: can_edit.then_some(stored.body),
        created_at: stored.created_at,
        edited_at: stored.edited_at,
        deleted,
        can_edit,
        can_delete: can_edit,
    })
}

fn is_author<U: PanelUser>(stored: &StoredMessage<U>, user: &Value) -> laravel::Result<bool> {
    match &stored.author {
        Some(author) => Ok(&mentions::key_of(author)? == user),
        None => Ok(false),
    }
}

/// Queues the notification of `body`, by `author` in `context`, to `users`, each of whom the
/// delivery checks again.
async fn notify<U: PanelUser>(
    panel: &AnyPanel<U>,
    author: &U,
    context: &Context,
    users: Vec<U>,
    reason: DiscussionReason,
    body: &str,
) -> laravel::Result<()> {
    if users.is_empty() {
        return Ok(());
    }
    let name = mentions::shown(panel, author)?.name;
    let key = match reason {
        DiscussionReason::Mention => "discussions.notifications.mentioned",
        DiscussionReason::Reply => "discussions.notifications.replied",
    };
    let title = panel.trans(key, &[("name", &name), ("title", &context.title)]);
    let notification = Notification::new(title)
        .body(excerpt(body))
        .icon(schema::Icon::MessageCircle)
        .actions([
            NotificationAction::new(panel.trans("discussions.notifications.open", &[])).url(context.link(panel)),
        ]);
    let delivery = DiscussionDelivery {
        panel: panel.name(),
        context_type: context.context_type.clone(),
        context_key: context.key.clone(),
        tenant: context.tenant.clone(),
        reason,
        notification: notification.into(),
    };
    (discussions(panel)?.notify)(users, delivery).await
}

/// The start of `body`, on one line, cut at [`EXCERPT`] characters.
fn excerpt(body: &str) -> String {
    let line = body.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(EXCERPT) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
}

async fn throttle<U: PanelUser>(panel: &AnyPanel<U>, user: &U, context: &Context) -> laravel::Result<()> {
    let key = format!(
        "halogen.discussion:{}:{}",
        mentions::key_of(user)?,
        context.context_type
    );
    crate::http::throttle(panel, &key, LIMIT).await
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
        };
        let message: StoreMessage = serde_json::from_value(serde_json::to_value(&write).unwrap()).unwrap();
        assert_eq!(
            (message.body.as_str(), message.parent_id.as_deref()),
            ("Ready, @Ada?", Some("01JF6Z3Q8M5W7X9Y2A4B6C8D0E"))
        );
        assert_eq!(message.mentions, [json!(3)]);
        let edit = DiscussionMessageWrite {
            parent_id: None,
            ..write
        };
        let edited: UpdateMessage = serde_json::from_value(serde_json::to_value(&edit).unwrap()).unwrap();
        assert_eq!((edited.body.as_str(), edited.mentions.len()), ("Ready, @Ada?", 1));
    }

    #[test]
    fn an_excerpt_is_one_line_cut_at_its_length() {
        assert_eq!(excerpt("Cut the\n\nintro?"), "Cut the intro?");
        let long = "word ".repeat(60);
        let cut = excerpt(&long);
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= EXCERPT + 1);
    }
}
