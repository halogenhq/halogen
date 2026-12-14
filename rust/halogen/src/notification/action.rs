use laravel::url::RouteParam;

use crate::action::trigger::{Trigger, trigger_methods};
use crate::resource::key_segment;
use crate::schema::names;
use crate::{Action, ModelResource, schema};

/// An action under a notification's body: a link, such as "View" for the record that the
/// notification is about, or the run of one of a resource's record actions on a record, such as
/// "Approve" on the comment that a toast reports:
///
/// ```ignore
/// Notification::new("Export ready")
///     .actions([NotificationAction::new("Download").url(export.url()).mark_as_read()])
///     .send_to_database(&user)
///     .await?;
///
/// Notification::new("New comment on “Hello”")
///     .actions([NotificationAction::new("Approve").run::<CommentResource, Approve>(&comment.id)?.close()])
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
    /// An action labelled `label`, which `url` points somewhere or `run` runs on the server.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: names::kebab(&label),
            trigger: Trigger {
                label: Some(label.into()),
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

    /// The "Undo" under the toast of an undoable run, labelled `label` in the user's language and
    /// named `undo` in any, which posts to `url`, the run's undo, and closes the toast.
    pub(crate) fn undo(label: String, url: String) -> Self {
        Self {
            name: "undo".to_owned(),
            run_url: Some(url),
            close: true,
            ..Self::new(label)
        }
    }

    /// The run of the record action named `name` at `url`, labelled `label`, under the toast of a run
    /// that it undoes, which it closes (see [`ActionResult::undo`](crate::ActionResult::undo)).
    pub(crate) fn undo_run(label: String, name: &str, url: String) -> Self {
        Self {
            name: name.to_owned(),
            run_url: Some(url),
            close: true,
            ..Self::new(label)
        }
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
    /// Fails when the panel of `R`'s users isn't registered, as the resource's URLs do.
    pub fn run<R, A>(mut self, key: &(impl RouteParam + ?Sized)) -> laravel::Result<Self>
    where
        R: ModelResource,
        A: Action<R, Input = ()>,
    {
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

    pub(super) fn into_schema(self) -> schema::Action {
        schema::Action {
            name: self.name,
            label: self
                .trigger
                .label
                .as_ref()
                .map(crate::i18n::Label::text)
                .unwrap_or_default(),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip,
            url: self.url,
            run_url: self.run_url,
            should_open_url_in_new_tab: self.open_url_in_new_tab,
            should_mark_as_read: self.mark_as_read,
            should_mark_as_unread: self.mark_as_unread,
            should_close: self.close,
            ..schema::Action::default()
        }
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
            serde_json::to_value(action.into_schema()).unwrap(),
            json!({
                "name": "view-post",
                "label": "View post",
                "icon": "eye",
                "color": "primary",
                "view": "link",
                "requiresConfirmation": false,
                "url": "/admin/posts/1",
                "shouldOpenUrlInNewTab": true,
                "shouldMarkAsRead": true,
            })
        );
        let unread = NotificationAction::new("Later").mark_as_unread().button().into_schema();
        assert!(unread.should_mark_as_unread && !unread.should_mark_as_read);
        assert_eq!(unread.view, Some(schema::ActionView::Button));
    }

    #[test]
    fn an_action_may_close_its_toast() {
        let action = NotificationAction::new("Dismiss").close().into_schema();
        assert!(action.should_close && action.url.is_none() && action.run_url.is_none());
        assert_eq!(serde_json::to_value(action).unwrap()["shouldClose"], json!(true));
    }
}
