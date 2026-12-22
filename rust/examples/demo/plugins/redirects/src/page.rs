use halogen::entries::TextEntry;
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::lang;
use laravel::time::ToSpan;
use serde::{Deserialize, Serialize};

use crate::{Redirect, RedirectPolicy, RedirectsConfig, RedirectsUser};

/// What the Check a link page shows of the website's links, with the link that its form checks.
#[derive(Input, Serialize, Deserialize)]
pub struct LinksOverview {
    /// The link as the reader sent it.
    pub link: String,
    /// Where the link that the user checked last leads.
    pub answer: String,
    /// Where the website serves a post, as `/posts/{slug}`.
    pub post_links: String,
    pub kept: u64,
}

/// Where a link leads, for the staff who answer a reader whose link no longer works: the form takes
/// the link as the reader pasted it, and Check says where it leads, under the link, which stays in its
/// field for the next try. Checking changes nothing, so the activity log leaves it out.
#[halogen::page(
    slug = "check-link",
    title = "Check a link",
    policy = RedirectPolicy::view_any,
    navigation_icon = Icon::Search,
    without_activity_log
)]
impl<U: RedirectsUser> halogen::Page for CheckLinkPage<U> {
    fn components(form: Form<LinksOverview>) -> Form<LinksOverview> {
        form.components((
            TextInput::new(LinksOverview::link)
                .label("Link")
                .required()
                .max_length(2048)
                .helper_text("Paste the link that the reader sent, such as https://theforge.example/posts/a-headline."),
            TextEntry::new(LinksOverview::answer)
                .label("Where it leads")
                .placeholder("Check a link to see where it leads."),
            TextEntry::new(LinksOverview::post_links).label("Post links"),
            TextEntry::new(LinksOverview::kept).label("Old links kept"),
        ))
    }

    async fn mount(user: &U) -> laravel::Result<Option<LinksOverview>> {
        let config = laravel::config();
        let post_path = &config.section::<RedirectsConfig>().post_path;
        let link: Option<String> = cache::get(&checked_key(user)?).await?;
        let answer = match &link {
            Some(link) => where_it_leads(link).await?.0,
            None => String::new(),
        };
        Ok(Some(LinksOverview {
            link: link.unwrap_or_default(),
            answer,
            post_links: format!("{post_path}{{slug}}"),
            kept: Redirect::query().count().await?,
        }))
    }

    async fn submit(user: &U, checked: LinksOverview) -> laravel::Result<ActionResult> {
        cache::put(&checked_key(user)?, &checked.link, 1.hour()).await?;
        let (answer, status) = where_it_leads(&checked.link).await?;
        Ok(ActionResult::notify(Notification::new(answer).status(status)))
    }

    fn submit_label(_user: &U, _data: Option<&LinksOverview>) -> Option<String> {
        Some(lang::get!("Check"))
    }
}

// The page keeps the link that a user checked for an hour, with its answer under it.
fn checked_key(user: &impl Authenticatable) -> laravel::Result<String> {
    Ok(format!("redirects.checked.{}", serde_json::to_string(&user.auth_id())?))
}

/// Where the path of `link` leads, or that the website serves it as it is, whether the reader pasted
/// it whole, with its query string, or only its path.
async fn where_it_leads(link: &str) -> laravel::Result<(String, Status)> {
    let path = path_of(link);
    let redirect = Redirect::query()
        .filter(Redirect::from_path.eq(path.as_str()))
        .first()
        .await?;
    Ok(match redirect {
        Some(redirect) => (
            lang::get!(
                ":path leads to :to, with a :code.",
                path = path,
                to = redirect.to_path,
                code = redirect.status.code()
            ),
            Status::Success,
        ),
        None => (
            lang::get!(":path has no redirect: the website serves it as it is.", path = path),
            Status::Info,
        ),
    })
}

/// The path of `link`, without its scheme and host, its query string and fragment, or a trailing
/// slash: `https://theforge.example/posts/a/?utm_source=x` is `/posts/a`.
pub fn path_of(link: &str) -> String {
    let link = link.trim();
    let after_host = match link.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("/", |slash| &rest[slash..]),
        None => link,
    };
    let path = after_host.split(['?', '#']).next().unwrap_or_default();
    let path = path.trim_end_matches('/');
    match path.strip_prefix('/') {
        Some(_) => path.to_owned(),
        None => format!("/{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::path_of;

    #[test]
    fn a_link_is_checked_by_its_path() {
        assert_eq!(
            path_of(" https://theforge.example/posts/a-headline/?utm_source=mail#comments "),
            "/posts/a-headline"
        );
        assert_eq!(path_of("/posts/a-headline"), "/posts/a-headline");
        assert_eq!(path_of("posts/a-headline"), "/posts/a-headline");
        assert_eq!(path_of("https://theforge.example"), "/");
        assert_eq!(path_of("/"), "/");
    }
}
