//! Mentions: the users whom the picker offers, and the ones whom a message notifies, all of whom
//! may read the discussion.

use serde_json::Value;

use super::context::Context;
use super::notifications::may_read;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema;

/// How many users the picker offers at once.
pub(crate) const PICKER_LIMIT: usize = 8;

/// How many users that match the search the picker checks for access, which keeps one search to a
/// bounded number of policy checks.
const SEARCH_LIMIT: u64 = 50;

/// The longest search that the picker sends.
const SEARCH_LENGTH: usize = 100;

/// How many users one message may mention.
pub(crate) const MAX_MENTIONS: usize = 20;

/// A user as a discussion shows them: their key, name and avatar, never their email address.
pub(crate) fn shown<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<schema::DiscussionUser> {
    let shown = crate::http::middleware::panel_user(panel, user, &serde_json::to_value(user)?)?;
    Ok(schema::DiscussionUser {
        id: shown.id,
        name: shown.name,
        avatar_url: shown.avatar_url,
    })
}

/// The key of `user`, as JSON.
pub(crate) fn key_of<U: PanelUser>(user: &U) -> laravel::Result<Value> {
    Ok(serde_json::to_value(user.auth_id())?)
}

/// The users whose searched columns contain `search` and who may read `context`, checked through
/// the policy one by one, at most [`PICKER_LIMIT`] of them, the author aside.
pub(crate) async fn candidates<U: PanelUser>(
    panel: &AnyPanel<U>,
    author: &U,
    context: &Context,
    search: &str,
) -> laravel::Result<Vec<schema::DiscussionUser>> {
    let Some(discussions) = &panel.discussions else {
        return Ok(Vec::new());
    };
    let search: String = search.trim().chars().take(SEARCH_LENGTH).collect();
    let author = key_of(author)?;
    let mut offered = Vec::new();
    for user in discussions.store.search_users(&search, SEARCH_LIMIT).await? {
        if offered.len() == PICKER_LIMIT {
            break;
        }
        if key_of(&user)? != author && may_read(panel, &user, &context.context_type, &context.key).await? {
            offered.push(shown(panel, &user)?);
        }
    }
    Ok(offered)
}

/// The users among `keys` who may read `context`, the author aside, each once.
pub(crate) async fn readers<U: PanelUser>(
    panel: &AnyPanel<U>,
    author: &U,
    context: &Context,
    keys: &[Value],
) -> laravel::Result<Vec<U>> {
    let Some(discussions) = &panel.discussions else {
        return Ok(Vec::new());
    };
    let keys = distinct(keys, &key_of(author)?);
    let mut readers = Vec::new();
    for user in discussions.store.users(&keys).await? {
        if may_read(panel, &user, &context.context_type, &context.key).await? {
            readers.push(user);
        }
    }
    Ok(readers)
}

/// `keys` without `author` and without repeats, at most [`MAX_MENTIONS`] of them, compared as text
/// so that `7` and `"7"` are the same user.
pub(crate) fn distinct(keys: &[Value], author: &Value) -> Vec<Value> {
    let mut seen = vec![text(author)];
    let mut distinct = Vec::new();
    for key in keys {
        let text = text(key);
        if !seen.contains(&text) && distinct.len() < MAX_MENTIONS {
            seen.push(text);
            distinct.push(key.clone());
        }
    }
    distinct
}

/// The keys among `mentioned` that `notified` doesn't hold, the author's aside: the mentions that
/// notified nobody, as the request sent them.
pub(crate) fn unnotified(mentioned: &[Value], notified: &[Value], author: &Value) -> Vec<Value> {
    let notified: Vec<String> = notified.iter().map(text).collect();
    distinct(mentioned, author)
        .into_iter()
        .filter(|key| !notified.contains(&text(key)))
        .collect()
}

fn text(key: &Value) -> String {
    match key {
        Value::String(text) => text.clone(),
        key => key.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn mentions_leave_out_the_author_and_repeats() {
        assert_eq!(
            distinct(&[json!(2), json!("2"), json!(1), json!(3)], &json!(1)),
            vec![json!(2), json!(3)]
        );
    }

    #[test]
    fn mentions_stop_at_the_limit() {
        let keys: Vec<Value> = (0..30).map(|key| json!(key + 10)).collect();
        assert_eq!(distinct(&keys, &json!(1)).len(), MAX_MENTIONS);
    }

    #[test]
    fn a_mention_of_a_non_reader_is_unnotified() {
        let mentioned = [json!(2), json!(3), json!(99), json!(1)];
        assert_eq!(
            unnotified(&mentioned, &[json!(2)], &json!(1)),
            vec![json!(3), json!(99)]
        );
    }

    #[test]
    fn a_forged_key_of_another_type_is_unnotified() {
        assert_eq!(
            unnotified(&[json!({ "id": 2 })], &[json!(2)], &json!(1)),
            vec![json!({ "id": 2 })]
        );
    }
}
