use super::definition::RecordFn;
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use crate::i18n::Label;
use crate::schema::{self, names};
use crate::url::is_safe_url;

/// A closure that gives a record's URL, or none.
pub(super) type UrlFn<M> = dyn Fn(&M) -> Option<String> + Send + Sync;

/// An action that opens a page for a record of the model `M`, such as the post on the blog, rather
/// than running on the server: it has no handler and no endpoint, so nothing that it does reaches
/// the server.
///
/// ```ignore
/// UrlAction::new("View on blog")
///     .url_with(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
///     .open_url_in_new_tab()
/// ```
///
/// A record whose URL is `None`, or whose URL has a scheme other than `http`, `https`, `mailto` or
/// `tel`, hides the action. Its name is its label in kebab case by the contract's naming rule, such as
/// `view-on-blog`.
pub struct UrlAction<M> {
    pub(crate) name: String,
    trigger: Trigger,
    pub(super) url: Option<Box<UrlFn<M>>>,
    open_url_in_new_tab: bool,
    pub(super) visible: Option<Box<RecordFn<M>>>,
}

impl<M> std::fmt::Debug for UrlAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UrlAction")
            .field("name", &self.name)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .finish_non_exhaustive()
    }
}

impl<M> UrlAction<M> {
    /// An action labelled `label` that opens the record's URL, which `url_with` sets.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: names::kebab(&label),
            trigger: Trigger {
                label: Some(label.into()),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            visible: None,
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// The URL the action opens for a record, relative to the panel's page or absolute, or `None`
    /// for a record that doesn't show the action.
    pub fn url_with<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(move |record| url(record).into()));
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Shows the action only on the records for which `visible_with` is true.
    pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    /// The action as a duplicate name's panic names it, by its label: `UrlAction::new("View on blog")`.
    pub(super) fn source(&self) -> String {
        let label = self.trigger.label.as_ref().map(Label::text).unwrap_or_default();
        format!("UrlAction::new({label:?})")
    }

    /// The trigger's label as the action gives it, which a record action words in each request's
    /// locale.
    pub(super) fn trigger_label(&self) -> Option<Label> {
        self.trigger.label.clone()
    }

    pub(super) fn to_schema(&self) -> schema::Action {
        let mut action = schema::Action {
            name: self.name.clone(),
            should_open_url_in_new_tab: self.open_url_in_new_tab,
            ..schema::Action::default()
        };
        let label = self.trigger.label.as_ref().map(Label::text);
        self.trigger.apply(&mut action, label.unwrap_or_default());
        action
    }

    /// Whether the action has a URL to open.
    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }

    /// The action as an entry shows it beside its value on `record`, with no state on a record that
    /// hides it or gives it no URL that it may open. `None` for an action without a URL.
    pub(crate) fn on_record(&self, record: &M) -> Option<schema::EntryAction> {
        let url = self.url.as_deref()?;
        let shown = self.visible.as_ref().is_none_or(|visible| visible(record));
        Some(schema::EntryAction {
            action: self.to_schema(),
            state: safe_url(url, record)
                .filter(|_| shown)
                .map(|url| schema::RecordActionState {
                    url: Some(url),
                    ..schema::RecordActionState::default()
                }),
        })
    }
}

/// The URL that `url_with` gives `record`, when it is one a URL action may open (`crate::url`).
pub(super) fn safe_url<M>(url: &UrlFn<M>, record: &M) -> Option<String> {
    url(record).filter(|url| is_safe_url(url))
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
        assert_eq!(UrlAction::<Post>::new("Open on GitHub").name, "open-on-git-hub");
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
    fn only_safe_urls_open() {
        let action = UrlAction::<Post>::new("Open").url_with(|post| post.slug.to_owned());
        let url = action.url.as_deref().unwrap();
        for allowed in ["/blog/1", "https://example.com", "mailto:ann@example.com"] {
            assert_eq!(safe_url(url, &Post { slug: allowed }).as_deref(), Some(allowed));
        }
        for denied in ["javascript:alert(1)", " javascript:x", "data:text/html,x"] {
            assert_eq!(safe_url(url, &Post { slug: denied }), None, "{denied}");
        }
        let none = UrlAction::<Post>::new("Open").url_with(|_| None);
        assert_eq!(safe_url(none.url.as_deref().unwrap(), &Post { slug: "/" }), None);
    }
}
