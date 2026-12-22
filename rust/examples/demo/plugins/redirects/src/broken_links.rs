//! The redirects that lead nowhere: an old link whose redirect leads to a post's link that no post
//! has any more, as when an editor's redirect outlives the post it named. A reader who follows one
//! lands on a 404, so an editor reads their count at the end of the sidebar's navigation, and
//! downloads their list from `GET {panel}/redirects/broken-links` to fix them.

use std::collections::HashSet;

use halogen::HookComponent;
use laravel::auth::Authenticated;
use laravel::http::{IntoResponse, Response, header};
use laravel::lang;
use serde::Serialize;

use crate::{PostLinks, Redirect, RedirectPolicy, RedirectsConfig, RedirectsUser};

/// What `BrokenLinksNotice` receives as `props`, which
/// `resources/js/halogen/broken-links-notice.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokenLinksNoticeProps {
    /// How many redirects lead to a post that no longer exists.
    pub count: usize,
    /// Where their list downloads, as a CSV file.
    pub url: String,
    /// How many lead nowhere, in the user's language.
    pub lead: String,
    /// The label of the link to their list, in the user's language.
    pub download: String,
}

/// The editors' notice at the end of the sidebar's navigation: how many redirects lead nowhere, with a
/// link to their list. It hides when none does.
pub struct BrokenLinksNotice;

impl HookComponent for BrokenLinksNotice {
    const COMPONENT: &'static str = "BrokenLinksNotice";
    type Props = BrokenLinksNoticeProps;
}

/// The notice's props, which each visit of an editor computes.
pub(crate) async fn notice<U, R>() -> laravel::Result<BrokenLinksNoticeProps>
where
    U: RedirectsUser,
    R: PostLinks,
{
    let count = broken_links::<R>().await?.len();
    Ok(BrokenLinksNoticeProps {
        count,
        url: laravel::url::route(download::<U, R>, ())?,
        lead: lang::choice!(
            count,
            ":count redirect leads nowhere.",
            ":count redirects lead nowhere."
        ),
        download: lang::get!("Download the list"),
    })
}

/// The redirects that lead to a post's link that none of the posts of `R` has, oldest first.
pub async fn broken_links<R: PostLinks>() -> laravel::Result<Vec<Redirect>> {
    let config = laravel::config();
    let post_path = &config.section::<RedirectsConfig>().post_path;
    let redirects = Redirect::query()
        .filter(Redirect::to_path.starts_with(post_path))
        .order_by(Redirect::id.asc())
        .get()
        .await?;
    let slugs: HashSet<String> = R::slugs().await?.into_iter().collect();
    Ok(redirects
        .into_iter()
        .filter(|redirect| !slugs.contains(&redirect.to_path[post_path.len()..]))
        .collect())
}

/// `GET {panel}/redirects/broken-links`: the redirects that lead nowhere, as a CSV file of their old
/// link and where it leads, for a user who keeps the links, and a `403` for anyone else the panel
/// lets in.
pub async fn download<U, R>(Authenticated(user): Authenticated<U>) -> laravel::Result<Response>
where
    U: RedirectsUser,
    R: PostLinks,
{
    RedirectPolicy::create(&user).authorize()?;
    let mut csv = String::from("from_path,to_path\n");
    for redirect in broken_links::<R>().await? {
        csv.push_str(&format!(
            "{},{}\n",
            field(&redirect.from_path),
            field(&redirect.to_path)
        ));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                r#"attachment; filename="broken-links.csv""#,
            ),
        ],
        csv,
    )
        .into_response())
}

/// A CSV field: quoted, with its quotes doubled, when it holds a comma, a quote or a line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}
