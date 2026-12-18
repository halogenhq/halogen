use laravel::db::Json;
use laravel::inertia::ProvidesScrollMetadata;
use laravel::model::{create, model, update};
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::schema::{self, Notification};
use crate::store::DatabaseNotificationStore;
use crate::{DatabaseNotificationPage, NotifiableKey, PanelUser};

laravel::db::migrations!(fn migrations = "src/testing/migrations");

/// The users' notifications in a plugin crate's tests and in its conformance check, for users of any type, by
/// the key that the session holds. [`assert_plugin_conforms`](super::assert_plugin_conforms) gives its panel
/// these, so that a plugin with a queued action boots there, and [`plugin_app`](super::plugin_app) migrates
/// their table, `halogen_fixture_notifications`:
///
/// ```ignore
/// let panel = Panel::new(any_user::<FixtureUser>)
///     .database_notifications::<FixtureNotification>()
///     .plugin::<Maintenance>();
/// ```
///
/// They queue no run of a queued action, whose jobs carry a user that the queue reads again by its key. A
/// plugin's test of its queued action derives `halogen::DatabaseNotificationStore` over a model of its tests'
/// users.
#[model(table = "halogen_fixture_notifications")]
pub struct FixtureNotification {
    /// The notification's key, which orders it among those of its moment.
    pub id: Ulid,
    /// The user's key, as JSON.
    pub user_id: String,
    /// What the panel shows of it.
    pub data: Json<Notification>,
    /// When the user read it, or `None` while it is unread.
    pub read_at: Option<Timestamp>,
    /// When it was stored.
    pub created_at: Timestamp,
}

pub(super) fn fixture_migrations() -> laravel::db::Migrations {
    migrations()
}

fn key<U: PanelUser>(user: &U) -> laravel::Result<String> {
    Ok(serde_json::to_string(&user.auth_id())?)
}

// A query of one notification that changed no row found none of the user's.
fn found(rows: u64) -> laravel::Result<()> {
    match rows {
        0 => Err(laravel::abort(404)),
        _ => Ok(()),
    }
}

impl<U: PanelUser> DatabaseNotificationStore<U> for FixtureNotification {
    async fn store(user: NotifiableKey, notification: Notification) -> laravel::Result<()> {
        let user_id = user.decode::<serde_json::Value>()?.to_string();
        let data = Json(notification);
        create!(FixtureNotification { user_id, data }).await?;
        Ok(())
    }

    async fn unread_count(user: &U) -> laravel::Result<u64> {
        Self::query()
            .filter(Self::user_id.eq(key(user)?))
            .filter(Self::read_at.is_null())
            .count()
            .await
    }

    async fn page(user: &U, per_page: u64, cursor_name: &str) -> laravel::Result<DatabaseNotificationPage> {
        let page = Self::query()
            .filter(Self::user_id.eq(key(user)?))
            .order_by(Self::created_at.desc())
            .order_by(Self::id.desc())
            .cursor_paginate(per_page)
            .cursor_name(cursor_name)
            .await?;
        let scroll = page.scroll_metadata();
        let notifications = page
            .into_items()
            .into_iter()
            .map(|notification| schema::DatabaseNotification {
                id: notification.id.to_string(),
                notification: notification.data.0,
                read_at: notification.read_at.as_ref().map(ToString::to_string),
                created_at: notification.created_at.to_string(),
            })
            .collect();
        Ok(DatabaseNotificationPage::new(notifications, scroll))
    }

    async fn mark_as_read(user: &U, id: &str) -> laravel::Result<()> {
        let id = crate::macro_support::parse_key::<Ulid>(id)?;
        let rows = update!(Self::query().filter(Self::user_id.eq(key(user)?)).filter(Self::id.eq(id)) {
            read_at: laravel::now()
        })
        .await?;
        found(rows)
    }

    async fn mark_as_unread(user: &U, id: &str) -> laravel::Result<()> {
        let id = crate::macro_support::parse_key::<Ulid>(id)?;
        let rows = update!(Self::query().filter(Self::user_id.eq(key(user)?)).filter(Self::id.eq(id)) {
            read_at: None::<Timestamp>
        })
        .await?;
        found(rows)
    }

    async fn remove(user: &U, id: &str) -> laravel::Result<()> {
        let id = crate::macro_support::parse_key::<Ulid>(id)?;
        let rows = Self::query()
            .filter(Self::user_id.eq(key(user)?))
            .filter(Self::id.eq(id))
            .delete()
            .await?;
        found(rows)
    }

    async fn mark_all_as_read(user: &U) -> laravel::Result<()> {
        update!(Self::query().filter(Self::user_id.eq(key(user)?)).filter(Self::read_at.is_null()) {
            read_at: laravel::now()
        })
        .await?;
        Ok(())
    }

    async fn clear(user: &U) -> laravel::Result<()> {
        Self::query().filter(Self::user_id.eq(key(user)?)).delete().await?;
        Ok(())
    }
}
