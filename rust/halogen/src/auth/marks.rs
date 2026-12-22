// Panels of two user types may share a session, and each type may have a user of one key, so what the session keeps of a
// user names their type. A bare key is what 0.5.0 kept, and what an application with one user type still does for a
// second factor. It counts there alone.

use laravel::auth::Authenticatable;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::panel::{type_names, user_type};

#[derive(Serialize, Deserialize)]
struct Mark {
    user: Value,
    user_type: String,
}

// Its whole path, which no panel that is added later changes.
pub(crate) fn declared<U: 'static>() -> String {
    type_names(std::any::type_name::<U>()).1
}

pub(crate) fn typed<U: Authenticatable>(user: &U) -> laravel::Result<Value> {
    Ok(serde_json::to_value(Mark {
        user: serde_json::to_value(user.auth_id())?,
        user_type: declared::<U>(),
    })?)
}

pub(crate) async fn of<U: Authenticatable>(user: &U) -> laravel::Result<Value> {
    match user_type::<U>().await {
        Some(_) => typed(user),
        None => Ok(serde_json::to_value(user.auth_id())?),
    }
}

pub(crate) async fn is_of<U: Authenticatable>(mark: Value, user: &U) -> laravel::Result<bool> {
    match serde_json::from_value::<Mark>(mark.clone()) {
        Ok(mark) => is_user(&mark.user, Some(&mark.user_type), user).await,
        Err(_) => is_user(&mark, None, user).await,
    }
}

pub(crate) async fn is_user<U: Authenticatable>(
    key: &Value,
    marked_type: Option<&str>,
    user: &U,
) -> laravel::Result<bool> {
    Ok(*key == serde_json::to_value(user.auth_id())?
        && match marked_type {
            Some(marked) => marked == declared::<U>(),
            None => user_type::<U>().await.is_none(),
        })
}
