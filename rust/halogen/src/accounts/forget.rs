use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::PanelUser;
use crate::model_database::transaction_on;
use crate::panel::{AnyPanel, Panels};
use crate::resource::{BoxFuture, decode_key};

/// What [`forget_user`] did in one of the stores that the panels keep.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Forgotten {
    /// What the store holds, such as `access tokens`.
    pub store: &'static str,
    /// How many rows it deleted or cleared, or `None` for a store of the application's own that doesn't implement
    /// `forget_user`, whose rows are yours to clear.
    pub rows: Option<u64>,
}

/// Erases the user whose key is `id` from every table that the panels of the users `U` keep, in one transaction, and
/// says what it did in each.
///
/// It deletes the user's notifications, conversations, saved screens, saved views, dashboard layouts, muted threads,
/// access tokens, connected apps and identities. It empties the messages that they wrote in the discussions, takes
/// them out of the mentions of the others, and clears their ID from the activity log's entries.
///
/// The user's own row stays, and so does what others wrote about them: their name in a message, in an entry's title and
/// in its changes. Call it before you delete the user, while the tables still hold their ID:
///
/// ```ignore
/// halogen::accounts::forget_user::<User>(user.id).await?;
/// user.delete().await?;
/// ```
///
/// A user who deletes their own account is forgotten without a call.
pub async fn forget_user<U: PanelUser>(id: impl Serialize) -> laravel::Result<Vec<Forgotten>> {
    let id = serde_json::to_value(id)?;
    let panels: Vec<_> = laravel::resolve::<Panels>()
        .await?
        .all::<U>()
        .into_iter()
        .map(|panel| panel as Arc<dyn ForgetsUsers>)
        .collect();
    forget_in(&panels, &id).await
}

pub(crate) async fn forget_in(panels: &[Arc<dyn ForgetsUsers>], id: &Value) -> laravel::Result<Vec<Forgotten>> {
    transaction_on(&laravel::db::default_connection()?, async {
        let mut forgotten: Vec<Forgotten> = Vec::new();
        for panel in panels {
            for (store, rows) in panel.forget(id).await? {
                // Panels may keep one table, whose second pass finds nothing left.
                match forgotten.iter_mut().find(|other| other.store == store) {
                    Some(other) => other.rows = other.rows.zip(rows).map(|(before, rows)| before + rows),
                    None => forgotten.push(Forgotten { store, rows }),
                }
            }
        }
        Ok(forgotten)
    })
    .await
}

/// A panel's stores, for any panel's user.
pub(crate) trait ForgetsUsers: Send + Sync {
    fn forget<'a>(&'a self, id: &'a Value) -> BoxFuture<'a, Vec<(&'static str, Option<u64>)>>;
}

impl<U: PanelUser> ForgetsUsers for AnyPanel<U> {
    fn forget<'a>(&'a self, id: &'a Value) -> BoxFuture<'a, Vec<(&'static str, Option<u64>)>> {
        Box::pin(async move {
            let mut forgotten = Vec::new();
            if let Some(discussions) = &self.features.discussions {
                forgotten.push(("discussion messages", discussions.store.forget_user(id).await?));
                if let Some(mutes) = &discussions.mutes {
                    forgotten.push(("muted discussions", mutes.forget_user(id).await?));
                }
            }
            if let Some(notifications) = &self.notifications.database {
                forgotten.push(("notifications", notifications.forget_user(id).await?));
            }
            if let Some(conversations) = &self.ai.conversations {
                forgotten.push(("conversations with the assistant", conversations.forget_user(id).await?));
            }
            if let Some(screens) = &self.ai.screens {
                forgotten.push(("saved screens", screens.forget_user(id).await?));
            }
            if let Some(views) = &self.features.saved_views {
                forgotten.push(("saved views", views.forget_user(id).await?));
            }
            if let Some(layouts) = &self.features.dashboard_layouts {
                forgotten.push(("dashboard layouts", layouts.forget_user(id).await?));
            }
            if let Some(tokens) = &self.ai.access_tokens {
                forgotten.push(("access tokens", tokens.forget_user(id).await?));
            }
            if let Some(oauth) = &self.ai.oauth {
                forgotten.push(("connected apps", oauth.forget_user(id).await?));
            }
            if let Some(log) = &self.features.activity_log {
                forgotten.push(("activity log entries", log.store.forget_user(id).await?));
            }
            Ok(forgotten)
        })
    }
}

/// The user's key that `id` holds, as the key's own type.
pub fn user_key<K: DeserializeOwned>(id: &Value) -> laravel::Result<K> {
    decode_key(id).ok_or_else(|| {
        laravel::Error::msg(format!(
            "{id} isn't the key of a user: give the ID as the users' table holds it"
        ))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::user_key;

    #[test]
    fn a_key_reads_from_json_and_from_the_command_line() {
        assert_eq!(user_key::<i64>(&json!(7)).unwrap(), 7);
        assert_eq!(user_key::<i64>(&json!("7")).unwrap(), 7);
        assert_eq!(
            user_key::<i64>(&json!("sam@example.com")).unwrap_err().to_string(),
            "\"sam@example.com\" isn't the key of a user: give the ID as the users' table holds it"
        );
    }
}
