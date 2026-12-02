use laravel::model::model;
use laravel::time::Timestamp;

/// A reader's comment on a post, which the posts table counts.
#[model]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
