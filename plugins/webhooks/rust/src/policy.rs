use halogen::PanelUser;
use laravel::auth::Access;
use laravel::lang;

use crate::endpoint::Endpoint;

/// What the plugin asks of the application's user, as `impl WebhooksUser for User`. A delivery and a received
/// call show the data that they carry, so answer for staff who may read it.
pub trait WebhooksUser: PanelUser + Clone {
    /// Whether the user sees the webhooks, what was sent to them and what was received.
    fn can_view_webhooks(&self) -> bool;

    /// Whether the user adds, changes and deletes webhooks, reads their secrets, sends again and processes
    /// again.
    fn can_manage_webhooks(&self) -> bool;
}

fn view<U: WebhooksUser>(user: &U) -> Access {
    if user.can_view_webhooks() {
        Access::allow()
    } else {
        Access::deny(lang::get!("You can't see the webhooks."))
    }
}

fn manage<U: WebhooksUser>(user: &U) -> Access {
    if user.can_manage_webhooks() {
        Access::allow()
    } else {
        Access::deny(lang::get!("You can't change the webhooks."))
    }
}

/// Who sees the webhooks and who changes them, as [`WebhooksUser`] answers.
pub struct WebhookPolicy;

impl WebhookPolicy {
    pub fn view_any<U: WebhooksUser>(user: &U) -> Access {
        view(user)
    }

    pub fn view<U: WebhooksUser>(user: &U, _endpoint: &Endpoint) -> Access {
        view(user)
    }

    pub fn create<U: WebhooksUser>(user: &U) -> Access {
        manage(user)
    }

    pub fn update<U: WebhooksUser>(user: &U, _endpoint: &Endpoint) -> Access {
        manage(user)
    }

    pub fn delete<U: WebhooksUser>(user: &U, _endpoint: &Endpoint) -> Access {
        manage(user)
    }
}

/// Who sees the deliveries and the received calls, and who sends or processes one again. Nobody writes one.
pub struct WebhookCallPolicy;

impl WebhookCallPolicy {
    pub fn view_any<U: WebhooksUser>(user: &U) -> Access {
        view(user)
    }

    pub fn view<U: WebhooksUser, R>(user: &U, _call: &R) -> Access {
        view(user)
    }

    pub fn create<U: WebhooksUser>(_user: &U) -> bool {
        false
    }

    pub fn update<U: WebhooksUser, R>(_user: &U, _call: &R) -> bool {
        false
    }

    pub fn delete<U: WebhooksUser, R>(_user: &U, _call: &R) -> bool {
        false
    }

    pub fn manage<U: WebhooksUser>(user: &U) -> Access {
        manage(user)
    }
}
