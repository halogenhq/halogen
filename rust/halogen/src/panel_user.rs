use std::any::Any;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use serde::Serialize;

use crate::http::memo;

/// A user of a panel: the host's authenticatable model, which the panel shares with its pages. Every
/// type that is `Authenticatable` and `Serialize` is one, so that a plugin or a helper generic over
/// the panel's users bounds its user type with `U: PanelUser`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be the user of a panel",
    label = "a panel's user implements `laravel::auth::Authenticatable` and `serde::Serialize`",
    note = "write `{Self}` with `#[model]` and `#[derive(laravel::auth::Authenticatable)]`, or implement both traits"
)]
pub trait PanelUser: Authenticatable + Serialize {}

#[diagnostic::do_not_recommend]
impl<U: Authenticatable + Serialize> PanelUser for U {}

#[derive(Hash)]
struct RequestUser;

pub(crate) async fn enter_user<U: PanelUser>(user: &U) {
    let user: Arc<dyn Any + Send + Sync> = Arc::new(user.clone());
    memo::keep(RequestUser, user).await;
}

pub(crate) async fn request_user() -> Option<Arc<dyn Any + Send + Sync>> {
    memo::kept(RequestUser).await
}

/// The user of the panel's request, for a closure that the panel calls without one, such as a select's
/// [`search_results_with`](crate::form::Select::search_results_with):
///
/// ```ignore
/// async fn search(text: String) -> laravel::Result<Vec<(i64, String)>> {
///     let user = halogen::user::<User>().await?;
///     let panel = halogen::panel::<User>().await?;
///     let found = panel
///         .scoped_query::<Customer>(&user)?
///         .filter(Customer::name.contains(&text))
///         .limit(50)
///         .get()
///         .await?;
///     Ok(found.into_iter().map(|customer| (customer.id, customer.name)).collect())
/// }
/// ```
///
/// # Errors
///
/// Fails where no request of a panel of the users `U` admitted one: on a guest's page, in a command and in a job.
pub async fn user<U: PanelUser>() -> laravel::Result<U> {
    request_user()
        .await
        .and_then(|user| user.downcast_ref::<U>().cloned())
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "no request of a panel admitted a `{}`: call `halogen::user` in a request that a user makes",
                std::any::type_name::<U>()
            ))
        })
}
