use laravel::hash::PasswordHash;
use laravel::model::{Changes, Draft, Hooks, model};
use laravel::str::Str;
use laravel::time::Timestamp;

/// The slug is never in the form: the hooks keep it in sync with the title.
#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub body: Option<String>,
    #[default]
    pub published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(slug) = post.get(Post::title).map(|title| title.slug()) {
            post.set(Post::slug, slug);
        }

        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Post::title) {
            self.slug = self.title.slug();
        }

        Ok(())
    }
}

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
