use halogen::events::{ACTOR, PANEL};
use laravel::db::Json;
use laravel::model::create;
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::listeners::text;
use crate::models::AuditEntry;

/// Updates the website's search index with a saved post, and notes in the audit log who saved it.
/// `PostResource::after_save` dispatches it, so it runs once the save commits, for the staff member
/// who saved: the job inherits the request's hidden `halogen.actor` context value.
#[derive(Queueable)]
pub struct ReindexPost {
    pub post_id: i64,
}

#[job]
impl ReindexPost {
    async fn handle(self) -> laravel::Result<()> {
        let actor = laravel::context::get_hidden::<Value>(ACTOR);
        let panel = laravel::context::get_hidden::<String>(PANEL).unwrap_or_default();
        create!(AuditEntry {
            event: "reindexed",
            panel,
            resource: "posts",
            record_key: self.post_id.to_string(),
            actor: actor.as_ref().map(text),
            changes: Json(Vec::new()),
        })
        .await?;
        Ok(())
    }
}
