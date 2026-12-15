// Each query is filtered by the user's key, so that another user's notification is a `404`.

use laravel::prelude::*;

use crate::PanelId;
use crate::database_notifications::store::UserNotifications;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct UpdateNotification {
    read: bool,
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
    Valid(input): Valid<UpdateNotification>,
) -> laravel::Result<Redirect> {
    let store = store(&panel)?;
    if input.read {
        store.mark_as_read(&user, &id).await?
    } else {
        store.mark_as_unread(&user, &id).await?
    }
    Ok(Redirect::back())
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    store(&panel)?.remove(&user, &id).await?;
    Ok(Redirect::back())
}

pub(crate) mod all {
    use crate::{PanelId, PanelUser};
    use laravel::prelude::*;

    use super::store;
    use crate::Panel;

    pub(crate) async fn update<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
    ) -> laravel::Result<Redirect> {
        store(&panel)?.mark_all_as_read(&user).await?;
        Ok(Redirect::back())
    }

    pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
    ) -> laravel::Result<Redirect> {
        store(&panel)?.clear(&user).await?;
        Ok(Redirect::back())
    }
}

fn store<U>(panel: &AnyPanel<U>) -> laravel::Result<&dyn UserNotifications<U>> {
    panel
        .notifications
        .database
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}
