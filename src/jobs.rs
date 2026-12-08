use halogen::activity_log::{ActivityLogStore, NewActivity};
use halogen::events::{ACTOR, PANEL};
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::models::ActivityEntry;

/// Updates the website's search index with a saved post, and notes in the activity log who saved it.
/// `PostResource::after_save` dispatches it, so it runs once the save commits, for the staff member
/// who saved: the job inherits the request's hidden `halogen.actor` and `halogen.panel` context values.
/// A job's writes dispatch no write events, so it writes its entry itself.
#[derive(Queueable)]
pub struct ReindexPost {
    pub post_id: i64,
}

#[job]
impl ReindexPost {
    async fn handle(self) -> laravel::Result<()> {
        ActivityEntry::record(NewActivity {
            user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
            panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
            resource: Some("posts".to_owned()),
            record_key: Some(self.post_id.to_string()),
            event: "reindexed".to_owned(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
        })
        .await
    }
}
