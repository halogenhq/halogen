use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Post, Tag, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    Post::factory().for_(Post::user, &user).count(3).create().await?;
    let news = Category::create().name("News").slug("news").await?;
    Category::create()
        .name("Releases")
        .slug("releases")
        .parent_id(news.id)
        .await?;
    for name in ["Rust", "Laravel", "React", "Release"] {
        Tag::create().name(name).await?;
    }

    Ok(())
}
