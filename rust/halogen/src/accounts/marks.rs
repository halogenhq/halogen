// Panels of two user types may share a session, and each type may have a user of one key, so what the session keeps of a
// user names their type. A bare key is what 0.5.0 kept, and what an application with one user type still does for a
// second factor. It counts there alone. Each type keeps a mark of its own beside the one under the bare name.

use laravel::auth::Authenticatable;
use laravel::session::Session;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::panel::user_type;

#[derive(Serialize, Deserialize)]
struct Mark {
    user: Value,
    user_type: String,
}

// Its whole path, which no panel that is added later changes.
pub(crate) fn declared<U: 'static>() -> &'static str {
    std::any::type_name::<U>()
}

pub(crate) fn key<U: 'static>(name: &str) -> String {
    format!("{name}:{}", declared::<U>())
}

pub(crate) fn get<U: 'static, T: DeserializeOwned>(session: &Session, name: &str) -> Option<T> {
    session.get(&key::<U>(name)).or_else(|| session.get(name))
}

pub(crate) fn forget<U: 'static>(session: &Session, name: &str) {
    session.forget(&key::<U>(name));
    session.forget(name);
}

pub(crate) fn typed<U: Authenticatable>(user: &U) -> laravel::Result<Value> {
    Ok(serde_json::to_value(Mark {
        user: serde_json::to_value(user.auth_id())?,
        user_type: declared::<U>().to_owned(),
    })?)
}

pub(crate) async fn put<U: Authenticatable>(session: &Session, name: &str, user: &U) -> laravel::Result<()> {
    match user_type::<U>().await {
        Some(_) => session.put(&key::<U>(name), typed(user)?),
        None => session.put(name, serde_json::to_value(user.auth_id())?),
    }
    Ok(())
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
