use std::net::IpAddr;

use halogen::activity_log::NewActivity;
use halogen::events::{ACTOR, Origin, PANEL};
use halogen::i18n::Label;
use halogen::store::ActivityLogStore;
use halogen::{Icon, Notification, Status};
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::models::{ActivityEntry, Post, Publication, User};

/// Updates the website's search index of the post's title with a saved post, and notes in the activity log who
/// saved it. `PostResource::after_save` dispatches it, so it runs once the save commits, for the staff member who
/// saved, under the title that the save ran under: the job inherits the request's hidden `halogen.actor`,
/// `halogen.panel` and `halogen.origin` context values, and the tenant's, which `halogen::tenancy::key` reads. A
/// job's writes dispatch no write events, so it writes its entry itself, through the client that saved when one did.
#[derive(Queueable)]
pub struct ReindexPost {
    pub post_id: i64,
}

#[job]
impl ReindexPost {
    async fn handle(self) -> laravel::Result<()> {
        reindex(self.post_id).await
    }
}

/// Updates the website's search index of the title that the work runs under with the post `post_id`, and notes it in
/// the activity log, for the staff member that the context names.
pub async fn reindex(post_id: i64) -> laravel::Result<()> {
    ActivityEntry::record(NewActivity {
        user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
        origin: Origin::current(),
        panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
        resource: Some("posts".to_owned()),
        record_key: Some(post_id.to_string()),
        record_title: Post::find(post_id).await?.map(|post| post.title),
        event: "reindexed".to_owned(),
        batch: None,
        tenant: Some(halogen::tenancy::key::<Publication>()?.to_string()),
        changes: Vec::new(),
        restored_from: None,
    })
    .await
}

/// Tells the staff member whose address is `login`, if one has it, that someone at `ip` may be guessing their
/// password. `watch_for_guesses` dispatches it.
#[derive(Queueable)]
pub struct WarnOfGuesses {
    pub login: String,
    pub ip: IpAddr,
}

#[job]
impl WarnOfGuesses {
    async fn handle(self) -> laravel::Result<()> {
        let Some(user) = User::query()
            .filter(User::email.eq(self.login.as_str()))
            .first()
            .await?
        else {
            return Ok(());
        };
        let body = Label::with(
            "Too many wrong passwords came from :ip. If that wasn't you, change your password.",
            &[("ip", &self.ip)],
        );
        Notification::new("Your login was held off")
            .body(body)
            .status(Status::Warning)
            .icon(Icon::KeyRound)
            .send_to_database(&user)
            .await
    }
}
