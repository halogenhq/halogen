use laravel::http::StatusCode;
use laravel::http::header;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::routing::Router;
use laravel::validation::{Rule, Rules};
use serde_json::Value;

use crate::discussions::context::{self, Context, DiscussionKey};
use crate::discussions::{DiscussionDelivery, DiscussionReason, NewMessage, StoredMessage, markdown, mentions};
use crate::form::Wording;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Notification, NotificationAction, Panel, schema};
use crate::{PanelId, PanelUser};

const PER_PAGE: u64 = 50;

const LIMIT: Limit = Limit::per_minute(30);

const EXCERPT: usize = 140;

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
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    thread(&panel, &user, &context, query).await
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = record(&panel, &user, &slug, &key).await?;
    post(&panel, &user, &context, input).await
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

pub(crate) fn page_routes<P: Page, I: PanelId>(route: &mut Router, path: &str) {
    route.get(&format!("{path}/discussion"), page_index::<P, I>);
    route.post(&format!("{path}/discussion"), page_store::<P, I>);
    route.get(&format!("{path}/discussion/mentions"), page_mentions::<P, I>);
    route.patch(&format!("{path}/discussion/{{message}}"), page_update::<P, I>);
    route.delete(&format!("{path}/discussion/{{message}}"), page_destroy::<P, I>);
}

pub(crate) async fn page_index<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Query(query): Query<ThreadQuery>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    thread(&panel, &user, &context, query).await
}

pub(crate) async fn page_store<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Valid(input): Valid<StoreMessage>,
) -> laravel::Result<Response> {
    let context = page::<P>(&panel, &user).await?;
    post(&panel, &user, &context, input).await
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

async fn thread<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &Context,
    query: ThreadQuery,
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
    throttle(user, context).await?;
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
    let id = discussions
        .store
        .post(NewMessage {
            author: author.clone(),
            panel: place.key().to_owned(),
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
    if !is_author(&stored, author)? && !context.can_moderate {
        return Err(laravel::abort(403));
    }
    Ok(stored)
}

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
        .find(context.as_ref(panel.rows_place().key()), id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(schema::DiscussionPosted {
        message: message(panel, author, context, stored)?,
        unnotified: mentions::unnotified(mentioned, notified, author),
    })
}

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

fn excerpt(body: &str) -> String {
    let line = body.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(EXCERPT) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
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
