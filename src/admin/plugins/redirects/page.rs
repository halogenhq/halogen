use halogen::action::{PageAction, PageActions};
use halogen::entries::TextEntry;
use halogen::form::{Form, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use super::RedirectsConfig;
use crate::admin::navigation::Desk;
use crate::models::{Redirect, RedirectPolicy, User};

/// What the Check a link page shows of the website's links.
#[derive(Input, Serialize, Deserialize)]
pub struct LinksOverview {
    /// Where the website serves a post, as `/posts/{slug}`.
    pub post_links: String,
    pub kept: u64,
}

/// Where a link leads, for the staff who answer a reader whose link no longer works: the header's
/// Check a link takes the link as the reader pasted it.
#[halogen::page(
    slug = "check-link",
    title = "Check a link",
    policy = RedirectPolicy::view_any,
    navigation_icon = Icon::Search,
    navigation_group = Desk::Administration
)]
impl CheckLinkPage {
    fn components(form: Form<LinksOverview>) -> Form<LinksOverview> {
        form.components((
            TextEntry::new(LinksOverview::post_links).label("Post links"),
            TextEntry::new(LinksOverview::kept).label("Old links kept"),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<LinksOverview> {
        let config = laravel::config();
        let post_path = &config.section::<RedirectsConfig>().post_path;
        Ok(LinksOverview {
            post_links: format!("{post_path}{{slug}}"),
            kept: Redirect::query().count().await?,
        })
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<CheckLink>()
    }
}

/// The link that [`CheckLink`] checks.
#[derive(Input, Serialize, Deserialize)]
pub struct CheckLinkInput {
    pub link: String,
}

/// Tells where a link of the website leads, whether the reader pasted it whole, with its query
/// string, or only its path.
#[derive(Action)]
pub struct CheckLink;

impl PageAction<CheckLinkPage> for CheckLink {
    type Input = CheckLinkInput;

    fn definition(definition: ActionDefinition<(), CheckLinkInput>) -> ActionDefinition<(), CheckLinkInput> {
        definition
            .label("Check a link")
            .icon(Icon::Search)
            .modal_description(
                "Paste the link that the reader sent, such as https://theforge.example/posts/a-headline.",
            )
            .modal_submit_action_label("Check")
            .schema((TextInput::new(CheckLinkInput::link)
                .label("Link")
                .required()
                .max_length(2048),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(RedirectPolicy::view_any(user))
    }

    async fn handle(_user: &User, input: CheckLinkInput) -> laravel::Result<ActionResult> {
        let path = path_of(&input.link);
        let redirect = Redirect::query()
            .filter(Redirect::from_path.eq(path.as_str()))
            .first()
            .await?;
        let notification = match redirect {
            Some(redirect) => Notification::new(format!(
                "{path} leads to {}, with a {}.",
                redirect.to_path,
                redirect.status.code()
            ))
            .status(Status::Success),
            None => Notification::new(format!("{path} has no redirect: the website serves it as it is."))
                .status(Status::Info),
        };
        Ok(ActionResult {
            notification: Some(notification),
            ..ActionResult::default()
        })
    }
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
