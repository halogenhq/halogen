use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Issue, Records, User};

/// How an issue of the newsletter reached its readers, as the newsletter's provider reports it: once it's sent, and
/// again as its readers open it. Nobody types it in the panel.
#[model]
pub struct Delivery {
    pub id: i64,
    pub issue_id: i64,
    /// The addresses that took the email.
    pub delivered: i32,
    /// The readers who opened it, which an issue that tracks no opens leaves at zero.
    pub opened: i32,
    /// The addresses that refused it.
    pub bounced: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub issue: BelongsTo<Issue>,
}

pub struct DeliveryPolicy;

#[policy]
impl DeliveryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _delivery: &Delivery) -> bool {
        true
    }

    /// The provider's script reports on an editor's token.
    pub fn create(user: &User) -> Access {
        reports(user)
    }

    pub fn update(user: &User, _delivery: &Delivery) -> Access {
        reports(user)
    }

    pub fn delete(_user: &User, _delivery: &Delivery) -> bool {
        false
    }
}

fn reports(user: &User) -> Access {
    if user.role.can_edit() {
        Access::allow()
    } else {
        Access::deny(Records::EditorsWriteNewsletter.message())
    }
}
