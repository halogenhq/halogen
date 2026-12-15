//! The table under a schema page's form, of a resource's records or a [`TableSource`]'s rows.

use std::any::TypeId;
use std::marker::PhantomData;

use laravel::pagination::Paginator;
use serde_json::{Value, json};

use crate::ModelResource;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::relation_manager::scoped_query;
use crate::resource::{BoxFuture, Labels, TableQuery};
use crate::schema::{self, Version};
use crate::table::{Row, SourceQuery, Table, TableSource, source_problems};
use crate::widgets::{TableDefaults, TableWidget, can_list, table_page};

/// The table under a schema page's form, which [`Page::table`](super::Page::table) gives: a
/// resource's records or a [`TableSource`]'s rows. Its state lives under `table` in the page's query
/// string, as `table[page]=2`, and its visits reload it alone.
pub struct PageTable<U> {
    content: TableContent<U>,
}

impl<U> std::fmt::Debug for PageTable<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageTable").finish_non_exhaustive()
    }
}

enum TableContent<U> {
    Resource(TableDefaults),
    Source(Box<dyn SourceTable<U>>),
}

impl<U: PanelUser> PageTable<U> {
    /// The records of the resource `R` in `R`'s own table, as the [`TableWidget`] narrows them, for
    /// the users whom `R`'s policy lets list them, as in
    /// `PageTable::resource(TableWidget::<CommentResource>::new().limit(10))`.
    pub fn resource<R: ModelResource>(table: TableWidget<R>) -> Self {
        Self {
            content: TableContent::Resource(table.into_defaults()),
        }
    }

    /// The rows that `source` reads for the user, in `table`. The panel refuses to boot when the
    /// table sorts, searches or filters in a way that the source doesn't offer (see
    /// [`source_problems`]). Its rows have no record pages or actions.
    pub fn source<S: TableSource<U>>(source: S, table: Table<S::Row>) -> Self {
        Self {
            content: TableContent::Source(Box::new(Sourced {
                source,
                table,
                user: PhantomData,
            })),
        }
    }

    /// What `owner`'s table claims that its source can't do.
    pub(super) fn problems(&self, owner: &str) -> Vec<String> {
        match &self.content {
            TableContent::Resource(_) => Vec::new(),
            TableContent::Source(source) => source.problems(owner),
        }
    }

    /// The model whose resource lists the table's records, for a resource's table.
    pub(super) fn model(&self) -> Option<TypeId> {
        match &self.content {
            TableContent::Resource(defaults) => Some(defaults.model()),
            TableContent::Source(_) => None,
        }
    }

    /// Whether `user` sees the table: a resource's table shows to the users whom the resource lets
    /// list its records, as a table widget does, and a source's to everyone who opens the page.
    pub(crate) async fn can_view(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        match &self.content {
            TableContent::Resource(defaults) => can_list(panel, user, defaults.model()).await,
            TableContent::Source(_) => Ok(true),
        }
    }

    /// The table's data for `user` on the page at `slug`, from its own query in `query_string`.
    pub(crate) async fn data(
        self,
        panel: &AnyPanel<U>,
        user: &U,
        slug: &str,
        query_string: &str,
    ) -> laravel::Result<Value> {
        let query = scoped_query(query_string, TABLE);
        match self.content {
            TableContent::Resource(defaults) => {
                Ok(serde_json::to_value(table_page(panel, user, defaults, &query).await?)?)
            }
            TableContent::Source(source) => source.data(user, slug, &query).await,
        }
    }
}

/// The namespace of a page's table in the query string, and its prop.
pub(crate) const TABLE: &str = "table";

/// A [`TableSource`] with its table, its type erased.
trait SourceTable<U>: Send + Sync {
    fn problems(&self, owner: &str) -> Vec<String>;

    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value>;
}

struct Sourced<U, S: TableSource<U>> {
    source: S,
    table: Table<S::Row>,
    user: PhantomData<fn(&U)>,
}

impl<U: PanelUser, S: TableSource<U>> SourceTable<U> for Sourced<U, S> {
    fn problems(&self, owner: &str) -> Vec<String> {
        source_problems::<U, S>(owner, &self.table)
    }

    /// The page of rows that the query asks for, as a table widget's data: a numbered page when the
    /// source counts its rows, or else one that offers the next page while this one is full.
    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let table = self.table.to_schema();
            let query = TableQuery::parse(query_string).apply_defaults(&table, query_string);
            let asked = SourceQuery::new(&self.table, &query);
            let page = self.source.records(&asked, user).await?;
            let full = page.rows.len() as u64 >= asked.per_page;
            let rows = page
                .rows
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()?;
            let records = match page.total {
                Some(total) => serde_json::to_value(Paginator::new(rows, total, asked.per_page, asked.page))?,
                // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here.
                None => {
                    let from = (!rows.is_empty()).then(|| asked.offset() + 1);
                    let to = from.map(|from| from + rows.len() as u64 - 1);
                    json!({
                        "current_page": asked.page,
                        "data": rows,
                        "from": from,
                        "to": to,
                        "per_page": asked.per_page,
                        "next_page_url": full.then(|| format!("?{TABLE}[page]={}", asked.page + 1)),
                        "prev_page_url": (asked.page > 1).then(|| format!("?{TABLE}[page]={}", asked.page - 1)),
                    })
                }
            };
            let labels = Labels::new(<S::Row as Row>::NAME);
            let resource = schema::Resource {
                v: Version,
                slug: slug.to_owned(),
                model_label: labels.model_label.text(),
                plural_model_label: labels.plural_model_label.text(),
                navigation_label: labels.navigation_label.text(),
                record_route_key_name: <S::Row as Row>::KEY.to_owned(),
                table,
                ..schema::Resource::default()
            };
            Ok(json!({
                "resource": resource,
                "records": records,
                "can": {},
                "recordActions": {},
                "query": query,
                "paginated": self.table.is_paginated(),
            }))
        })
    }
}
