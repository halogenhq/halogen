use halogen_settings::Group;
use laravel::http::{IntoResponse, Request, Response};
use laravel::routing::Params;
use laravel::view::{Html, View, data, view};
use serde_json::Value;

use crate::admin::blocks::MeetupCard;
use crate::admin::pages::Settings;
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
/// newsletter's stories link to, with the publisher's JSON-LD from the publication's settings. A
/// draft, a members' or private post, one scheduled for later and one past its last day are missing.
pub async fn show(
    Params((publication, slug)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(publication) = Publication::query()
        .filter(Publication::slug.eq(publication.as_str()))
        .first()
        .await?
    else {
        return missing(request).await;
    };
    let post = Post::query()
        .filter(Post::publication_id.eq(publication.id))
        .filter(Post::slug.eq(slug.as_str()))
        .first()
        .await?
        .filter(Post::is_public);
    let Some(post) = post else {
        return missing(request).await;
    };
    let author = User::find(post.user_id).await?.map(|author| author.name);
    let content = halogen::rich_content::render(&post.content)
        .custom_block::<MeetupCard>()
        .file_attachments_disk("local")
        .to_html()
        .await?;
    let structured_data = structured_data(Settings::load().await?.structured_data);
    Ok(view(
        "posts.show",
        data! { title => post.title, excerpt => post.excerpt, author, publication => publication.name },
    )
    .with_html("content", content)
    .with_html("structured_data", Html::raw(structured_data.unwrap_or_default()))
    .into_response())
}

/// An address that the website has no page at: the redirect that the Redirects plugin keeps of an old
/// link, or a 404.
pub async fn missing(request: Request) -> laravel::Result<Response> {
    let uri = request.uri();
    halogen_redirects::answer(uri.path(), uri.query())
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// The publisher's JSON-LD as a script element holds it: its JSON written again, with `<`, `>` and `&`
/// escaped, so that no value of the editors' closes the element. Settings refuse JSON that doesn't
/// parse, so none shows when it doesn't.
fn structured_data(stored: Option<String>) -> Option<String> {
    let data: Value = serde_json::from_str(&stored?).ok()?;
    Some(
        data.to_string()
            .replace('<', "\\u003c")
            .replace('>', "\\u003e")
            .replace('&', "\\u0026"),
    )
}

/// The address of `post` on the website, under the slug of its title, `publication`.
pub fn url(publication: &Publication, post: &Post) -> laravel::Result<String> {
    laravel::url::route(show, (publication.slug.as_str(), post.slug.as_str()))
}
