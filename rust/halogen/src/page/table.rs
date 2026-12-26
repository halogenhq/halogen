use std::any::TypeId;
use std::collections::BTreeMap;
use std::marker::PhantomData;

use serde_json::{Value, json};

use crate::macro_support::table_for;
use crate::panel::AnyPanel;
use crate::relation_manager::scoped_query;
use crate::resource::{BoxFuture, ErasedRecord, Labels, TableQuery};
use crate::schema::{self, Version};
use crate::table::{RecordUrl, Row, SourceOffer, SourceQuery, Table, TableSource, TableSpec, records_of};
use crate::widgets::{TableDefaults, TableWidget, can_list, table_page};
use crate::{ModelResource, PanelUser};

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
    /// [`source_problems`](crate::table::source_problems)). Its rows have no record pages or actions.
    /// The page receives their key and what the columns that the user may see show of them, and of an
    /// image on a private disk nothing, since no policy says who may view a row.
    pub fn source<S: TableSource<U>>(source: S, table: Table<S::Row>) -> Self {
        Self {
            content: TableContent::Source(Box::new(Sourced {
                source,
                table: table.into(),
                user: PhantomData,
            })),
        }
    }

    pub(super) fn problems(&self, owner: &str) -> Vec<String> {
        match &self.content {
            TableContent::Resource(_) => Vec::new(),
            TableContent::Source(source) => source.problems(owner),
        }
    }

    pub(super) fn model(&self) -> Option<TypeId> {
        match &self.content {
            TableContent::Resource(defaults) => Some(defaults.model()),
            TableContent::Source(_) => None,
        }
    }

    pub(crate) async fn can_view(&self, panel: &AnyPanel<U>, user: &U) -> laravel::Result<bool> {
        match &self.content {
            TableContent::Resource(defaults) => can_list(panel, user, defaults.model()).await,
            TableContent::Source(_) => Ok(true),
        }
    }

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
                let resource = panel.resource_of(defaults.model()).ok_or_else(|| laravel::abort(404))?;
                Ok(serde_json::to_value(
                    table_page(panel, user, &**resource, defaults, &query).await?,
                )?)
            }
            TableContent::Source(source) => source.data(user, slug, &query).await,
        }
    }
}

pub(crate) const TABLE: &str = "table";

// Where `record_url_with` leads the rows, which have no page of their own.
fn record_urls<R: Row>(table: &TableSpec, slug: &str, rows: &[R]) -> laravel::Result<BTreeMap<String, Option<String>>> {
    let mut urls = BTreeMap::new();
    for row in rows {
        let url = match table.record_url_of(&ErasedRecord::new(slug, row)) {
            RecordUrl::Page => continue,
            RecordUrl::Url(url) => Some(url),
            RecordUrl::Disabled => None,
        };
        let key = match serde_json::to_value(row)?[R::KEY].take() {
            Value::String(key) => key,
            key => key.to_string(),
        };
        urls.insert(key, url);
    }
    Ok(urls)
}

trait SourceTable<U>: Send + Sync {
    fn problems(&self, owner: &str) -> Vec<String>;

    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value>;
}

struct Sourced<U, S: TableSource<U>> {
    source: S,
    table: TableSpec,
    user: PhantomData<fn(&U)>,
}

impl<U: PanelUser, S: TableSource<U>> SourceTable<U> for Sourced<U, S> {
    fn problems(&self, owner: &str) -> Vec<String> {
        let mut problems = SourceOffer::of::<U, S>().source_table_problems(owner, &self.table);
        if self.table.is_expandable() {
            problems.push(format!(
                "{owner} expands its rows, which a page's source table has no endpoint to read, so remove `expand`"
            ));
        }
        problems
    }

    /// The page of rows that the query asks for, as a table widget's data: a numbered page when the
    /// source counts its rows, or else one that offers the next page while this one is full.
    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let table = table_for(&self.table, Some(user)).await?;
            let labels = Labels::new(<S::Row as Row>::NAME);
            let resource = schema::Resource {
                v: Version,
                slug: slug.to_owned(),
                model_label: labels.model_label.text(),
                plural_model_label: labels.plural_model_label.text(),
                navigation_label: labels.navigation_label.text(),
                record_route_key_name: <S::Row as Row>::KEY.to_owned(),
                table: table.to_schema(),
                ..schema::Resource::default()
            };
            let query = TableQuery::parse(query_string).apply_defaults(&resource.table, query_string);
            let asked = SourceQuery::new(&table, <S::Row as Row>::KEY, &query);
            let page = self.source.records(&asked, user).await?;
            let page_name = format!("{TABLE}[page]");
            let summaries = table
                .has_summaries()
                .then(|| page.summaries(&table, &asked))
                .transpose()?;
            let records = records_of(&table, &resource, &page, &asked, &page_name, &BTreeMap::new(), None).await?;
            let icon_nodes = table.record_icon_nodes(&records, &BTreeMap::new());
            let mut data = json!({
                "resource": resource,
                "records": records,
                "can": {},
                "recordActions": {},
                "query": query,
                "paginated": table.is_paginated(),
            });
            if !icon_nodes.is_empty() {
                data["recordIconNodes"] = serde_json::to_value(icon_nodes)?;
            }
            let record_urls = record_urls(&table, slug, &page.rows)?;
            if !record_urls.is_empty() {
                data["recordUrls"] = serde_json::to_value(record_urls)?;
            }
            if let Some(summaries) = summaries {
                data["summaries"] = serde_json::to_value(summaries)?;
            }
            Ok(data)
        })
    }
}
