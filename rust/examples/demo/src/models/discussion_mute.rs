use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A thread that a user muted, or without one a user who gets no email of the discussions.
#[model(table = "halogen_discussion_mutes")]
#[derive(halogen::DiscussionMuteStore)]
pub struct DiscussionMute {
    pub id: Ulid,
    pub panel: String,
    pub user_id: i64,
    pub thread_id: Option<Ulid>,
    pub created_at: Timestamp,
}
