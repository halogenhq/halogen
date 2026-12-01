use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::schema;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A model managed by a panel. `#[halogen::resource]` will implement it.
pub trait Resource<U>: Send + Sync + 'static {
    fn slug(&self) -> &'static str;
    fn schema(&self) -> schema::Resource;
    fn can_view_any<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    fn can_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    fn index<'a>(&'a self, user: &'a U, query: TableQuery) -> BoxFuture<'a, Value>;
    fn show<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Value>;
    fn store<'a>(&'a self, user: &'a U, input: Map<String, Value>) -> BoxFuture<'a, Value>;
    fn update<'a>(&'a self, user: &'a U, key: &'a str, input: Map<String, Value>) -> BoxFuture<'a, Value>;
    fn destroy<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ()>;
}

/// A table's search, sort, filters and page, read from a query string such as
/// `?search=ann&sort=-name&filter[verified]=1&page=2`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableQuery {
    pub search: Option<String>,
    pub sort: Option<String>,
    pub descending: bool,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub filters: BTreeMap<String, String>,
}

impl TableQuery {
    pub fn parse(query: &str) -> Self {
        let mut table = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match &*key {
                "search" => table.search = Some(value.to_owned()),
                "sort" => {
                    table.descending = value.starts_with('-');
                    table.sort = Some(value.trim_start_matches('-').to_owned());
                }
                "page" => table.page = value.parse().ok(),
                "per_page" => table.per_page = value.parse().ok(),
                key => {
                    if let Some(column) = key.strip_prefix("filter[").and_then(|k| k.strip_suffix(']')) {
                        table.filters.insert(column.to_owned(), value.to_owned());
                    }
                }
            }
        }
        table
    }
}

type CheckFn<U> = dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Access> + Send + Sync;
type CheckRecordFn<U, R> = dyn for<'a> Fn(&'a U, &'a R) -> BoxFuture<'a, Access> + Send + Sync;

/// A boxed `#[policy]` method without a record, such as `PostPolicy::create`.
pub struct BoxAbility<U>(Arc<CheckFn<U>>);

impl<U: Send + Sync + 'static> BoxAbility<U> {
    pub fn new<F, M>(ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self(Arc::new(move |user| Box::pin(ability.check(Some(user), ()))))
    }

    pub fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        (self.0)(user)
    }
}

impl<U> Clone for BoxAbility<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// A boxed `#[policy]` method that takes a record, such as `PostPolicy::update`.
pub struct BoxRecordAbility<U, R>(Arc<CheckRecordFn<U, R>>);

impl<U: Send + Sync + 'static, R: Send + Sync + 'static> BoxRecordAbility<U, R> {
    pub fn new<F, M>(ability: F) -> Self
    where
        F: for<'a> Ability<U, &'a R, M> + 'static,
        M: 'static,
    {
        Self(Arc::new(move |user, record| {
            Box::pin(ability.check(Some(user), record))
        }))
    }

    pub fn check<'a>(&'a self, user: &'a U, record: &'a R) -> BoxFuture<'a, Access> {
        (self.0)(user, record)
    }
}

impl<U, R> Clone for BoxRecordAbility<U, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_table_query_string() {
        let query = TableQuery::parse("search=ann&sort=-name&page=2&per_page=&filter%5Bverified%5D=1&x=y");
        assert_eq!(query.search.as_deref(), Some("ann"));
        assert_eq!(query.sort.as_deref(), Some("name"));
        assert!(query.descending);
        assert_eq!(query.page, Some(2));
        assert_eq!(query.per_page, None);
        assert_eq!(query.filters.get("verified").map(String::as_str), Some("1"));
    }
}
