use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::{Ability as PolicyFn, Access};
use serde::Serialize;
use serde_json::{Map, Value};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// The type-erased contract every resource implements; `#[halogen::resource]` will generate it.
pub trait DynResource<U>: Send + Sync + 'static {
    fn slug(&self) -> &'static str;
    fn schema(&self) -> Value;
    fn can<'a>(&'a self, user: &'a U, ability: Ability) -> BoxFuture<'a, bool>;
    fn list<'a>(&'a self, user: &'a U, query: QuerySpec) -> BoxFuture<'a, Value>;
    fn find<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Value>;
    fn save<'a>(&'a self, user: &'a U, key: Option<&'a str>, input: Map<String, Value>) -> BoxFuture<'a, Value>;
    fn delete<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ability {
    ViewAny,
    Create,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct QuerySpec {
    pub search: Option<String>,
    pub sort: Option<String>,
    pub descending: bool,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub filters: BTreeMap<String, String>,
}

impl QuerySpec {
    /// Parses `search`, `sort` (`-name` for descending), `page`, `per_page` and `filter[col]`.
    pub fn from_query(query: &str) -> Self {
        let mut spec = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match &*key {
                "search" => spec.search = Some(value.to_owned()),
                "sort" => {
                    spec.descending = value.starts_with('-');
                    spec.sort = Some(value.trim_start_matches('-').to_owned());
                }
                "page" => spec.page = value.parse().ok(),
                "per_page" => spec.per_page = value.parse().ok(),
                key => {
                    if let Some(column) = key.strip_prefix("filter[").and_then(|k| k.strip_suffix(']')) {
                        spec.filters.insert(column.to_owned(), value.to_owned());
                    }
                }
            }
        }
        spec
    }
}

pub type ClassCheck<U> = Arc<dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Access> + Send + Sync>;
pub type RecordCheck<U, R> = Arc<dyn for<'a> Fn(&'a U, &'a R) -> BoxFuture<'a, Access> + Send + Sync>;

/// Erases a `#[policy]` function without a record, such as `PostPolicy::create`.
pub fn class_check<U, F, M>(ability: F) -> ClassCheck<U>
where
    U: Send + Sync + 'static,
    F: PolicyFn<U, (), M> + 'static,
    M: 'static,
{
    Arc::new(move |user| Box::pin(ability.check(Some(user), ())))
}

/// Erases a `#[policy]` function that takes a record, such as `PostPolicy::update`.
pub fn record_check<U, R, F, M>(ability: F) -> RecordCheck<U, R>
where
    U: Send + Sync + 'static,
    R: Send + Sync + 'static,
    F: for<'a> PolicyFn<U, &'a R, M> + 'static,
    M: 'static,
{
    Arc::new(move |user, record| Box::pin(ability.check(Some(user), record)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_query_strings() {
        let spec = QuerySpec::from_query("search=ann&sort=-name&page=2&per_page=&filter%5Bverified%5D=1&x=y");
        assert_eq!(spec.search.as_deref(), Some("ann"));
        assert_eq!(spec.sort.as_deref(), Some("name"));
        assert!(spec.descending);
        assert_eq!(spec.page, Some(2));
        assert_eq!(spec.per_page, None);
        assert_eq!(spec.filters.get("verified").map(String::as_str), Some("1"));
    }
}
