use std::future::Future;

use laravel::routing::Router;
use laravel::session::Session;

use crate::PanelUser;
use crate::accounts::impersonation;
use crate::page::denial;
use crate::panel::AnyPanel;
use crate::resource::BoxAbility;
use crate::schema::props::AccountDeletionState;

/// A user who may delete their own account from the profile, which
/// [`Panel::account_deletion`](crate::Panel::account_deletion) offers.
///
/// `delete_account` hands the user's records over or anonymizes them, then deletes the user, inside
/// the transaction that the panel opens, so that a failure keeps the account and its records whole:
///
/// ```ignore
/// impl HasAccountDeletion for User {
///     async fn delete_account(self) -> laravel::Result<()> {
///         let admin = User::query().filter(User::role.eq(Role::Admin)).first_or_fail().await?;
///         self.posts().update().user_id(admin.id).await?;
///         self.delete().await
///     }
/// }
/// ```
///
/// By then the panel has erased the user from its own tables, as [`forget_user`](super::forget_user) does.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't delete their own account",
    note = "implement `halogen::accounts::HasAccountDeletion` for `{Self}`, whose `delete_account` deletes the user"
)]
pub trait HasAccountDeletion: PanelUser + Sized {
    /// Hands the user's records over or anonymizes them, then deletes the user.
    fn delete_account(self) -> impl Future<Output = laravel::Result<()>> + Send;
}

pub(crate) struct AccountDeletion<U> {
    pub(crate) ability: Option<BoxAbility<U>>,
    pub(crate) routes: fn(&mut Router, &str),
}

impl<U> Clone for AccountDeletion<U> {
    fn clone(&self) -> Self {
        Self {
            ability: self.ability.clone(),
            routes: self.routes,
        }
    }
}

impl<U: PanelUser> AccountDeletion<U> {
    /// Why `user` may not delete their account: they act as another, or the ability refuses them.
    pub(crate) async fn denial(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        session: &Session,
    ) -> laravel::Result<Option<String>> {
        if impersonation::is_impersonating(panel, session) {
            return Ok(Some(panel.trans("auth.account_deletion.impersonating", &[])));
        }
        match &self.ability {
            Some(ability) => Ok(denial(ability.check(user).await?)),
            None => Ok(None),
        }
    }

    pub(crate) async fn state(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        session: &Session,
        url: String,
    ) -> laravel::Result<AccountDeletionState> {
        Ok(AccountDeletionState {
            url,
            denial: self.denial(panel, user, session).await?,
        })
    }
}
