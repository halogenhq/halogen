use laravel::db::Connection;

use super::ResourceEngine;
use super::facts::RecordFacts;
use super::list::{Listed, model_page};
use super::model::ModelFacts;
use super::pages::counts;
use super::query::ModelQuery;
use super::records::Records;
use super::search::{filtered, without_keys};
use crate::resource::{BoxFuture, ErasedRecord, Narrowing, TableQuery};
use crate::schema::props::ColumnSummaries;
use crate::table::TableSpec;

/// Where a resource's records come from, as one request's viewer reaches them: they find, list and count
/// themselves, and name the connection whose transaction a write runs in.
pub trait RecordSource: Send + Sync {
    /// How its records read.
    fn record(&self) -> &RecordFacts;

    /// The model's query that the records come from, for what only a query does, such as a search, a group or
    /// an export.
    fn query(&self) -> Option<&ModelSource<'_>>;

    /// The record of the viewer's scope whose route key is `key`, locked until the write's transaction ends when
    /// `locked`, or `None` when no record of the scope has it.
    fn find<'a>(&'a self, key: &'a str, locked: bool) -> BoxFuture<'a, Option<ErasedRecord<'static>>>;

    /// The records of the viewer's scope whose route keys are among `keys`, in no particular order.
    fn find_all<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Records>;

    /// The page of the records of `table`, as the viewer sees it, that `query` selects within `narrowing`.
    fn list<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        narrowing: &'a Narrowing,
    ) -> BoxFuture<'a, Listed>;

    /// The route keys of at most `limit` records of `table` that `query` selects, but those of `except`, in the
    /// order of their keys.
    fn keys<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        except: &'a [String],
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>>;

    /// The summaries of the columns of `table` over every record that `query` selects, or `None` where the
    /// records come from a source whose page holds only some of them.
    fn summaries<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
    ) -> BoxFuture<'a, Option<ColumnSummaries>>;

    /// How many records of `table` each of `queries` selects, in their order, up to one past `limit`.
    fn counts<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        queries: &'a [TableQuery],
        limit: Option<u64>,
    ) -> BoxFuture<'a, Vec<u64>>;

    /// The connection whose transaction a write of the records runs in, or `None` for records without one.
    ///
    /// # Errors
    ///
    /// When the connection isn't configured.
    fn connection(&self) -> laravel::Result<Option<Connection>>;
}

/// The records of a model that one request's viewer reaches through its resource's query scope.
pub struct ModelSource<'a> {
    model: &'static ModelFacts,
    slug: &'a str,
    scoped: Box<dyn Fn() -> ModelQuery + Send + Sync + 'a>,
}

impl<'a> ModelSource<'a> {
    /// The records of `model` that `scoped` reaches, as records of the resource at `slug`.
    pub fn new(model: &'static ModelFacts, slug: &'a str, scoped: impl Fn() -> ModelQuery + Send + Sync + 'a) -> Self {
        Self {
            model,
            slug,
            scoped: Box::new(scoped),
        }
    }

    pub(crate) fn model(&self) -> &'static ModelFacts {
        self.model
    }

    // The records that the viewer may reach, those in the trash included.
    pub(crate) fn scoped(&self) -> ModelQuery {
        (self.scoped)()
    }
}

impl std::fmt::Debug for ModelSource<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ModelSource")
            .field("model", &self.model)
            .field("slug", &self.slug)
            .finish_non_exhaustive()
    }
}

impl RecordSource for ModelSource<'_> {
    fn record(&self) -> &RecordFacts {
        self.model.record()
    }

    fn query(&self) -> Option<&ModelSource<'_>> {
        Some(self)
    }

    fn find<'a>(&'a self, key: &'a str, locked: bool) -> BoxFuture<'a, Option<ErasedRecord<'static>>> {
        Box::pin(async move {
            let model = self.model;
            let Some(key) = model.parse_route_key(key) else {
                return Ok(None);
            };
            let found = self.scoped().filter(model.route_key_column().eq(key));
            // Outside a transaction a lock ends with its own statement, and still asks the database user for UPDATE.
            let locked = locked && model.connection()?.in_transaction();
            let found = if locked { found.lock_for_update() } else { found };
            found.first(self.slug).await
        })
    }

    fn find_all<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Records> {
        Box::pin(async move {
            let model = self.model;
            let wanted = model.parse_route_keys(keys);
            if wanted.is_empty() {
                return Ok(model.record().no_records());
            }
            self.scoped().filter(model.route_key_column().is_in(wanted)).get().await
        })
    }

    fn list<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        narrowing: &'a Narrowing,
    ) -> BoxFuture<'a, Listed> {
        Box::pin(model_page(engine, self, table, query, narrowing))
    }

    fn keys<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        except: &'a [String],
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let model = self.model;
            let (matching, _) = filtered(engine, table, query).await?;
            let keys = without_keys(model, matching, except)
                .order_by(model.key_column().order(laravel::db::Direction::Asc))
                .limit(limit);
            model.route_keys_of(keys).await
        })
    }

    fn summaries<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
    ) -> BoxFuture<'a, Option<ColumnSummaries>> {
        Box::pin(async move {
            let (matching, _) = filtered(engine, table, query).await?;
            Ok(Some(table.summarize(self.model, matching).await?))
        })
    }

    fn counts<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        queries: &'a [TableQuery],
        limit: Option<u64>,
    ) -> BoxFuture<'a, Vec<u64>> {
        Box::pin(async move {
            let mut kept = Vec::with_capacity(queries.len());
            for query in queries {
                kept.push(filtered(engine, table, query).await?.0);
            }
            counts(self.model, kept, limit).await
        })
    }

    fn connection(&self) -> laravel::Result<Option<Connection>> {
        self.model.connection().map(Some)
    }
}
