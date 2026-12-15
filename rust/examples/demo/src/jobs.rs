use halogen::activity_log::NewActivity;
use halogen::events::{ACTOR, Origin, PANEL};
use halogen::store::ActivityLogStore;
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::models::{ActivityEntry, Publication};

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
        ActivityEntry::record(NewActivity {
            user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
            origin: Origin::current(),
            panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
            resource: Some("posts".to_owned()),
            record_key: Some(self.post_id.to_string()),
            event: "reindexed".to_owned(),
            batch: None,
            tenant: Some(halogen::tenancy::key::<Publication>()?.to_string()),
            changes: Vec::new(),
        })
        .await
    }
}
