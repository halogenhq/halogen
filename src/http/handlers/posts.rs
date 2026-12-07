use laravel::view::{View, data, view};

use crate::admin::blocks::MeetupCard;
use crate::models::{Post, User};

/// A post as the website shows it, before it's published: the link of the panel's Preview, whose
/// signature shows that the panel gave it. Its content renders as its editor shows it, meetup cards
/// included, with its private images behind signed URLs.
pub async fn preview(post: Post) -> laravel::Result<View> {
    let author = User::find(post.user_id).await?.map(|author| author.name);
    let content = halogen::rich_content::render(&post.content)
        .custom_block::<MeetupCard>()
        .file_attachments_disk("local")
        .to_html()
        .await?;
    Ok(view(
        "posts.preview",
        data! { title => post.title, excerpt => post.excerpt, author },
    )
    .with_html("content", content))
}
