//! The logged-in user's database notifications, which the drawer marks, removes and clears. Each
//! query is filtered by the user's key, so that another user's notification is a `404`.

use laravel::prelude::*;

use crate::Panel;
use crate::PanelId;
use crate::database_notifications::store::UserNotifications;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct UpdateNotification {
    /// Whether the notification is read.
    read: bool,
}

/// Marks one of the user's notifications as read or unread: `PATCH {panel}/database-notifications/{id}`
/// with `{ read }`.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
    Valid(input): Valid<UpdateNotification>,
) -> laravel::Result<Redirect> {
    let store = store(&panel)?;
    match input.read {
        true => store.mark_as_read(&user, &id).await?,
        false => store.mark_as_unread(&user, &id).await?,
    }
    Ok(Redirect::back())
}

/// Removes one of the user's notifications: `DELETE {panel}/database-notifications/{id}`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    store(&panel)?.remove(&user, &id).await?;
    Ok(Redirect::back())
}

/// All the user's notifications at once.
pub(crate) mod all {
    use crate::PanelId;
    use laravel::prelude::*;

    use super::store;
    use crate::Panel;
    use crate::http::PanelUser;

    /// Marks all the user's notifications as read: `PATCH {panel}/database-notifications`.
    pub(crate) async fn update<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
    ) -> laravel::Result<Redirect> {
        store(&panel)?.mark_all_as_read(&user).await?;
        Ok(Redirect::back())
    }

    /// Removes all the user's notifications: `DELETE {panel}/database-notifications`.
    pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
    ) -> laravel::Result<Redirect> {
        store(&panel)?.clear(&user).await?;
        Ok(Redirect::back())
    }
}

/// The panel's store, whose routes only a panel with database notifications has.
fn store<U>(panel: &AnyPanel<U>) -> laravel::Result<&dyn UserNotifications<U>> {
    panel
        .notifications
        .database
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}
