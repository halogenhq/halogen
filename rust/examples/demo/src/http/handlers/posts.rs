use laravel::routing::Params;
use laravel::view::{View, data, view};

use crate::admin::blocks::MeetupCard;
use crate::models::{Post, Publication, User};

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

/// A public post of a title on the website, under the title's slug and the post's, which the
/// newsletter's stories link to. A draft, a members' or private post, one scheduled for later and
/// one past its last day are not found.
pub async fn show(Params((publication, slug)): Params<(String, String)>) -> laravel::Result<View> {
    let publication = Publication::query()
        .filter(Publication::slug.eq(publication.as_str()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let post = Post::query()
        .filter(Post::publication_id.eq(publication.id))
        .filter(Post::slug.eq(slug.as_str()))
        .first()
        .await?
        .filter(Post::is_public)
        .ok_or_else(|| laravel::abort(404))?;
    let author = User::find(post.user_id).await?.map(|author| author.name);
    let content = halogen::rich_content::render(&post.content)
        .custom_block::<MeetupCard>()
        .file_attachments_disk("local")
        .to_html()
        .await?;
    Ok(view(
        "posts.show",
        data! { title => post.title, excerpt => post.excerpt, author, publication => publication.name },
    )
    .with_html("content", content))
}

/// The address of `post` on the website, under the slug of its title, `publication`.
pub fn url(publication: &Publication, post: &Post) -> laravel::Result<String> {
    laravel::url::route(show, (publication.slug.as_str(), post.slug.as_str()))
}
