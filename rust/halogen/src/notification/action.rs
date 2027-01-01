use laravel::url::RouteParam;

use crate::action::trigger::{Trigger, trigger_methods};
use crate::action::{self, ActionOf};
use crate::i18n::Label;
use crate::resource::key_segment;
use crate::schema::names;
use crate::{ModelResource, schema};

/// An action under a notification's body: a link, such as "View" for the record that the
/// notification is about, or the run of one of a resource's record actions on a record, such as
/// "Submit for review" on the draft that a toast reports:
///
/// ```ignore
/// Notification::new("Export ready")
///     .actions([NotificationAction::new("Download").url(export.url()).mark_as_read()])
///     .send_to_database(&user)
///     .await?;
///
/// Notification::new("“Hello” is finished")
///     .actions([NotificationAction::new("Submit for review").run::<PostResource, SubmitForReview>(&post.id)?.close()])
///     .send()?;
/// ```
///
/// A link's URL is relative to the panel's page, or has the scheme `http`, `https`, `mailto` or
/// `tel`: a notification with any other fails to send. A run posts to the record action's own
/// endpoint, which authorizes, throttles and runs it as the record's own trigger does, so it is a
/// type that the server knows rather than a string (D26). Its name is its label in kebab case by the
/// contract's naming rule, such as `download`.
pub struct NotificationAction {
    name: String,
    trigger: Trigger,
    url: Option<String>,
    run_url: Option<String>,
    open_url_in_new_tab: bool,
    mark_as_read: bool,
    mark_as_unread: bool,
    close: bool,
}

impl std::fmt::Debug for NotificationAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NotificationAction")
            .field("name", &self.name)
            .field("url", &self.url)
            .field("run_url", &self.run_url)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .field("mark_as_read", &self.mark_as_read)
            .field("mark_as_unread", &self.mark_as_unread)
            .field("close", &self.close)
            .finish_non_exhaustive()
    }
}

impl NotificationAction {
    /// An action labelled `label`, which reads in the locale of the notification's
    /// reader, and which `url` points somewhere or `run` runs on the server.
    pub fn new(label: impl Into<Label>) -> Self {
        let label: Label = label.into();
        Self {
            name: names::kebab(&label.english()),
            trigger: Trigger {
                label: Some(label),
                ..Trigger::default()
            },
            url: None,
            run_url: None,
            open_url_in_new_tab: false,
            mark_as_read: false,
            mark_as_unread: false,
            close: false,
        }
    }

    trigger_methods!();

    pub(crate) fn undo(label: String, url: String) -> Self {
        Self {
            name: "undo".to_owned(),
            run_url: Some(url),
            close: true,
            ..Self::new(label)
        }
    }

    pub(crate) fn undo_run(label: String, name: &str, url: String) -> Self {
        Self {
            name: name.to_owned(),
            run_url: Some(url),
            close: true,
            ..Self::new(label)
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    // Adds `query` to the address that the action runs.
    pub(crate) fn run_query(mut self, query: &str) -> Self {
        if let Some(url) = &mut self.run_url {
            url.push('?');
            url.push_str(query);
        }
        self
    }

    pub(crate) fn label_text(&self) -> String {
        self.trigger.label.as_ref().map(Label::text).unwrap_or_default()
    }

    // An endpoint of the panel's own, which authorizes and throttles what it runs.
    pub(crate) fn run_url(mut self, url: String) -> Self {
        self.run_url = Some(url);
        self
    }

    /// The URL the action opens.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Runs the record action `A` of the resource `R` on the record whose route key is `key`, as the
    /// record's own trigger runs it, without a modal: at `{panel}/{resource}/{key}/actions/{name}`,
    /// under `A`'s `authorize` and rate limit, with `A`'s toast and redirect as the answer. A user
    /// whom `A` refuses on the record gets the panel's refusal toast, and the record stays as it is.
    ///
    /// `A` collects no input, since a notification has no modal, and is one of `R`'s record actions,
    /// or else its endpoint answers `404`. `R` is named beside `A`, as `call_action::<R, A>` names
    /// it in a test, since an action may serve more than one resource.
    ///
    /// # Errors
    ///
    /// Fails when the panel of `R`'s users isn't registered, as the resource's URLs do, and for an action that
    /// [requires a version](crate::ActionDefinition::requires_version), since a notification names none.
    pub fn run<R, A>(mut self, key: &(impl RouteParam + ?Sized)) -> laravel::Result<Self>
    where
        R: ModelResource,
        A: ActionOf<R, Model = R::Model, User = R::User, Input = ()>,
    {
        if action::requires_version::<R, A>() {
            return Err(laravel::Error::msg(format!(
                "a notification can't run the action `{}`, which requires the version of the record: link to the record's page",
                A::NAME
            )));
        }
        let index = R::page_url(crate::ResourcePage::Index)?;
        self.run_url = Some(format!(
            "{index}/{}/actions/{}",
            key_segment(&key.to_route_param()),
            A::NAME
        ));
        Ok(self)
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Marks the notification as read in the user's notifications before the URL opens or the run is sent.
    pub fn mark_as_read(mut self) -> Self {
        self.mark_as_read = true;
        self
    }

    /// Marks the notification as unread in the user's notifications before the URL opens or the run is sent.
    pub fn mark_as_unread(mut self) -> Self {
        self.mark_as_unread = true;
        self
    }

    /// Closes the toast once the user picks the action.
    pub fn close(mut self) -> Self {
        self.close = true;
        self
    }

    // The action with its label and tooltip apart, which the notification words in the locale that it is sent in.
    pub(super) fn into_parts(self) -> (schema::Action, Option<Label>, Option<Label>) {
        let action = schema::Action {
            name: self.name,
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            url: self.url,
            run_url: self.run_url,
            open_url_in_new_tab: self.open_url_in_new_tab,
            mark_as_read: self.mark_as_read,
            mark_as_unread: self.mark_as_unread,
            close: self.close,
            ..schema::Action::default()
        };
        (action, self.trigger.label, self.trigger.tooltip)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Color, Icon};

    #[test]
    fn the_name_is_the_label_by_the_contracts_naming_rule() {
        assert_eq!(NotificationAction::new("Open on GitHub").name, "open-on-git-hub");
    }

    #[test]
    fn an_action_is_a_link_with_its_trigger() {
        let action = NotificationAction::new("View post")
            .url("/admin/posts/1")
            .open_url_in_new_tab()
            .mark_as_read()
            .icon(Icon::Eye)
            .color(Color::Primary)
            .link();
        assert_eq!(
            serde_json::to_value(super::super::worded(&action.into_parts(), "en")).unwrap(),
            json!({
                "name": "view-post",
                "label": "View post",
                "icon": "eye",
                "color": "primary",
                "view": "link",
                "requiresConfirmation": false,
                "url": "/admin/posts/1",
                "openUrlInNewTab": true,
                "markAsRead": true,
            })
        );
        let unread = super::super::worded(
            &NotificationAction::new("Later").mark_as_unread().button().into_parts(),
            "en",
        );
        assert!(unread.mark_as_unread && !unread.mark_as_read);
        assert_eq!(unread.view, Some(schema::ActionView::Button));
    }

    #[test]
    fn an_action_may_close_its_toast() {
        let action = super::super::worded(&NotificationAction::new("Dismiss").close().into_parts(), "en");
        assert!(action.close && action.url.is_none() && action.run_url.is_none());
        assert_eq!(serde_json::to_value(action).unwrap()["close"], json!(true));
    }
}
