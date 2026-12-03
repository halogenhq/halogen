use super::definition::RecordFn;
use super::trigger::{Trigger, trigger_methods};
use crate::schema;

/// A closure that gives a record's URL, or none.
pub(super) type UrlFn<M> = dyn Fn(&M) -> Option<String> + Send + Sync;

/// The schemes that a URL action may open. Any other, such as `javascript:`, could run script in
/// the panel.
const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

/// An action that opens a page for a record of the model `M`, such as the post on the blog, rather
/// than running on the server: it has no handler and no endpoint, so nothing that it does reaches
/// the server.
///
/// ```ignore
/// UrlAction::new("View on blog")
///     .url(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
///     .open_url_in_new_tab()
/// ```
///
/// A record whose URL is `None`, or whose URL has a scheme other than `http`, `https`, `mailto` or
/// `tel`, hides the action. Its name is its label in kebab case, such as `view-on-blog`.
pub struct UrlAction<M> {
    pub(super) name: String,
    trigger: Trigger,
    pub(super) url: Option<Box<UrlFn<M>>>,
    open_url_in_new_tab: bool,
    pub(super) visible: Option<Box<RecordFn<M>>>,
}

impl<M> UrlAction<M> {
    /// An action labelled `label` that opens the record's URL, which `url` sets.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: kebab_case(&label),
            trigger: Trigger {
                label: Some(label),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            visible: None,
        }
    }

    trigger_methods!();

    /// The URL the action opens for a record, relative to the panel's page or absolute, or `None`
    /// for a record that doesn't show the action.
    pub fn url<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(move |record| url(record).into()));
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Shows the action only on the records for which `visible` is true.
    pub fn visible(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    pub(super) fn to_schema(&self) -> schema::Action {
        schema::Action {
            name: self.name.clone(),
            label: self.trigger.label.clone().unwrap_or_default(),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip.clone(),
            should_open_url_in_new_tab: self.open_url_in_new_tab,
            ..schema::Action::default()
        }
    }
}

/// The URL that `url` gives `record`, when its scheme is one a URL action may open.
pub(super) fn safe_url<M>(url: &UrlFn<M>, record: &M) -> Option<String> {
    url(record).filter(|url| is_allowed_url(url))
}

/// Whether `url` is relative, or has one of the [`SCHEMES`].
pub(crate) fn is_allowed_url(url: &str) -> bool {
    match url.find([':', '/', '?', '#']) {
        Some(end) if url[end..].starts_with(':') => {
            SCHEMES.iter().any(|scheme| url[..end].eq_ignore_ascii_case(scheme))
        }
        _ => true,
    }
}

/// A label as a name: lowercase words joined by `-`, as "View on blog" is `view-on-blog`.
pub(crate) fn kebab_case(label: &str) -> String {
    label
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Icon;

    struct Post {
        slug: &'static str,
    }

    #[test]
    fn the_name_is_the_label_in_kebab_case() {
        assert_eq!(UrlAction::<Post>::new("View on blog").name, "view-on-blog");
        assert_eq!(UrlAction::<Post>::new("  Préview — draft ").name, "préview-draft");
    }

    #[test]
    fn a_url_action_carries_its_trigger_and_tab() {
        let action = UrlAction::<Post>::new("View on blog")
            .icon(Icon::ExternalLink)
            .icon_button()
            .open_url_in_new_tab();
        assert_eq!(
            serde_json::to_value(action.to_schema()).unwrap(),
            json!({
                "name": "view-on-blog",
                "label": "View on blog",
                "icon": "external-link",
                "view": "iconButton",
                "requiresConfirmation": false,
                "shouldOpenUrlInNewTab": true,
            })
        );
    }

    #[test]
    fn only_relative_urls_and_allowed_schemes_open() {
        let action = UrlAction::<Post>::new("Open").url(|post| post.slug.to_owned());
        let url = action.url.as_deref().unwrap();
        for allowed in [
            "/blog/1",
            "blog/1",
            "?page=2",
            "#top",
            "https://example.com",
            "HTTP://example.com/a:b",
            "mailto:ann@example.com",
            "tel:+15550100",
        ] {
            assert_eq!(safe_url(url, &Post { slug: allowed }).as_deref(), Some(allowed));
        }
        for denied in [
            "javascript:alert(1)",
            "JavaScript:x",
            " javascript:x",
            "data:text/html,x",
            "file:///etc",
        ] {
            assert_eq!(safe_url(url, &Post { slug: denied }), None, "{denied}");
        }
        let none = UrlAction::<Post>::new("Open").url(|_| None);
        assert_eq!(safe_url(none.url.as_deref().unwrap(), &Post { slug: "/" }), None);
    }
}
