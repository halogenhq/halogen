use crate::action::kebab_case;
use crate::action::trigger::{Trigger, trigger_methods};
use crate::schema;

/// A link under a notification's body, such as "View" for the record that the notification is
/// about. It opens its URL in the browser and never runs on the server, so it needs no action type
/// (D26):
///
/// ```ignore
/// Notification::new("Export ready")
///     .actions([NotificationAction::new("Download").url(export.url()).mark_as_read()])
///     .send_to_database(&user)
///     .await?;
/// ```
///
/// Its URL is relative to the panel's page, or has the scheme `http`, `https`, `mailto` or `tel`:
/// a notification with any other fails to send. Its name is its label in kebab case, such as
/// `download`.
pub struct NotificationAction {
    name: String,
    trigger: Trigger,
    url: Option<String>,
    open_url_in_new_tab: bool,
    mark_as_read: bool,
    mark_as_unread: bool,
}

impl NotificationAction {
    /// A link labelled `label`, which `url` points somewhere.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: kebab_case(&label),
            trigger: Trigger {
                label: Some(label.into()),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            mark_as_read: false,
            mark_as_unread: false,
        }
    }

    trigger_methods!();

    /// The URL the action opens.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Marks the notification as read in the user's notifications before the URL opens.
    pub fn mark_as_read(mut self) -> Self {
        self.mark_as_read = true;
        self
    }

    /// Marks the notification as unread in the user's notifications.
    pub fn mark_as_unread(mut self) -> Self {
        self.mark_as_unread = true;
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
            should_open_url_in_new_tab: self.open_url_in_new_tab,
            should_mark_as_read: self.mark_as_read,
            should_mark_as_unread: self.mark_as_unread,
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
}
