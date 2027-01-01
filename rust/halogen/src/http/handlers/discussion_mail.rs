use laravel::prelude::*;

use crate::discussions::mutes;
use crate::panel::AnyPanel;
use crate::schema::DiscussionMailState;
use crate::{Panel, PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct UpdateDiscussionMail {
    enabled: bool,
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Valid(input): Valid<UpdateDiscussionMail>,
) -> laravel::Result<Redirect> {
    let mutes = mutes::store(&panel).ok_or_else(|| laravel::abort(404))?;
    let place = panel.rows_place();
    if input.enabled {
        mutes.unmute(&user, place.key(), None).await?;
    } else {
        mutes.mute(&user, place.key(), None).await?;
    }
    Ok(Redirect::back())
}

pub(crate) async fn state<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    profile: &str,
) -> laravel::Result<Option<DiscussionMailState>> {
    if !panel.switches_discussion_mail() {
        return Ok(None);
    }
    Ok(Some(DiscussionMailState {
        enabled: !mutes::is_muted(panel, user, None).await?,
        url: panel.url(&format!("/{profile}/discussion-mail")),
    }))
}
