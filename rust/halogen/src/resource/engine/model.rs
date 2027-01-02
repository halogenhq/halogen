use std::any::TypeId;
use std::collections::HashSet;
use std::fmt;

use laravel::db::{
    self, Builder, Condition, Connection, Decode, Direction, Expr, FromRow, IntoExpr, Row, Values, col, raw,
};
use laravel::model::{Column, Model};
use laravel::pagination::{CursorPaginator, SimplePaginator};
use laravel::routing::RouteModel;
use laravel::stream::{BoxStream, StreamExt};
use laravel::time::Timestamp;
use schemars::Schema;
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::columns::{ColumnFact, ColumnKind, Decoded, DescribedAs, Literal, Searched};
use super::conditions::untyped;
use super::facts::RecordFacts;
use super::order::{ROW_KEY, ShownRelated, Term, collated_translation};
use super::query::ModelQuery;
use super::record_files::Table;
use super::records::Records;
use super::relations::{ForeignKey, RelationColumn, RelationFact};
use crate::form::input::to_wire;
use crate::form::json_schema;
use crate::form::translatable::{searched_locales, title_locale};
use crate::model_column::RelationValue;
use crate::model_database::{connection_of, text_matches, translation};
use crate::resource::attributes::attribute_of;
use crate::resource::{BoxFuture, ErasedRecord, decode_key, parse_key};
use crate::table::search::Place;
use crate::table::{Collation, MAX_RELATED_MATCHES, Nulls, SearchMode};
use crate::tenancy::TenantOwnership;
use crate::widgets::{Aggregate, Aggregates, Buckets, GroupRow, TrendRow, Within, grouped};

/// What the engine knows of a resource's model: its records, its table, the columns and the relations
/// that the resource's declarations name, and how its keys read in a query. `#[halogen::resource]`
/// gathers them once per resource.
pub struct ModelFacts {
    record: RecordFacts,
    pub(crate) table: &'static str,
    pub(crate) connection: Option<&'static str>,
    pub(crate) deleted_at: Option<&'static str>,
    pub(crate) tenant_ownership: TenantOwnership,
    fields: Vec<FieldFact>,
    queries: Box<dyn TypedModel>,
    columns: Vec<ColumnFact>,
    pub(super) relations: Vec<RelationFact>,
    pub(crate) relation_columns: Vec<RelationColumn>,
    // The related columns that the global search looks in, by relation.
    searched_related: Vec<(&'static str, ColumnFact)>,
    described: Vec<DescribedAs>,
}

struct FieldFact {
    name: &'static str,
    required: bool,
    relations: &'static [&'static str],
}

trait TypedModel: Send + Sync {
    fn model(&self) -> TypeId;

    fn query(&self) -> ModelQuery;

    fn route_key(&self, text: &str) -> Option<Expr>;

    fn parse_key(&self, text: &str) -> Option<Expr>;

    fn key(&self, value: &Value) -> Option<Expr>;

    fn row_key_text(&self, row: &Row, column: &str) -> laravel::Result<String>;

    fn keys(&self, texts: &[String]) -> Option<Vec<Expr>>;

    fn get_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>>;

    fn stream_keys(&self, keys: &Builder) -> BoxStream<'static, laravel::Result<Value>>;

    fn simple_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        page: u64,
    ) -> BoxFuture<'static, (Vec<Value>, SimplePaginator<()>)>;

    fn cursor_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        cursor: String,
    ) -> BoxFuture<'static, (Vec<Value>, CursorPaginator<()>)>;

    fn get_route_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>>;

    fn column_value<'a>(&self, record: &'a ErasedRecord<'_>, name: &str) -> laravel::Result<Option<db::Value<'a>>>;

    fn touch<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        before: &'a ErasedRecord<'a>,
        precision: u8,
    ) -> BoxFuture<'a, ()>;

    fn aggregate(&self, query: ModelQuery, aggregate: Aggregate, within: Option<Within>) -> BoxFuture<'static, Value>;

    fn trend(&self, query: ModelQuery, aggregate: Aggregate, buckets: Buckets) -> BoxFuture<'static, Vec<TrendRow>>;

    fn group(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        column: &'static str,
        key: Decoded,
    ) -> BoxFuture<'static, Vec<GroupRow<Value>>>;
}

// A row of `Sort::cursor_keys`, whose other columns are the cursor's.
struct KeyedRow<K>(K);

impl<K: Decode> FromRow for KeyedRow<K> {
    fn from_row(row: &Row) -> laravel::Result<Self> {
        row.try_get(ROW_KEY).map(Self)
    }
}

struct Of<M>(fn() -> Builder<M>);

impl<M: Model + Serialize + RouteModel<Key: IntoExpr + Decode + Serialize>> TypedModel for Of<M> {
    fn model(&self) -> TypeId {
        TypeId::of::<M>()
    }

    fn query(&self) -> ModelQuery {
        ModelQuery::new((self.0)())
    }

    fn route_key(&self, text: &str) -> Option<Expr> {
        parse_key::<<M as RouteModel>::Key>(text).ok().map(db::expr)
    }

    fn parse_key(&self, text: &str) -> Option<Expr> {
        parse_key::<<M as Model>::Key>(text).ok().map(db::expr)
    }

    fn key(&self, value: &Value) -> Option<Expr> {
        decode_key::<<M as Model>::Key>(value).map(db::expr)
    }

    fn row_key_text(&self, row: &Row, column: &str) -> laravel::Result<String> {
        let key: <M as Model>::Key = row.try_get(column)?;
        Ok(key.to_string())
    }

    fn keys(&self, texts: &[String]) -> Option<Vec<Expr>> {
        let keys = texts
            .iter()
            .map(|text| parse_key::<<M as Model>::Key>(text).ok())
            .collect::<Option<HashSet<_>>>()?;
        Some(keys.into_iter().map(db::expr).collect())
    }

    fn get_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>> {
        let keys = keys.get::<<M as Model>::Key>();
        Box::pin(async move { Ok(keys.await?.iter().map(serde_json::to_value).collect::<Result<_, _>>()?) })
    }

    fn stream_keys(&self, keys: &Builder) -> BoxStream<'static, laravel::Result<Value>> {
        let keys = keys.cursor::<<M as Model>::Key>();
        Box::pin(keys.map(|key| Ok(serde_json::to_value(key?)?)))
    }

    fn simple_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        page: u64,
    ) -> BoxFuture<'static, (Vec<Value>, SimplePaginator<()>)> {
        let page = keys.simple_paginate::<<M as Model>::Key>(per_page).page(page);
        Box::pin(async move {
            let mut keys = Vec::new();
            let page = page.await?.map(|key| keys.push(serde_json::to_value(key)));
            Ok((keys.into_iter().collect::<Result<_, _>>()?, page))
        })
    }

    fn cursor_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        cursor: String,
    ) -> BoxFuture<'static, (Vec<Value>, CursorPaginator<()>)> {
        let page = keys
            .cursor_paginate::<KeyedRow<<M as Model>::Key>>(per_page)
            .cursor(cursor);
        Box::pin(async move {
            let mut keys = Vec::new();
            let page = page.await?.map(|KeyedRow(key)| keys.push(serde_json::to_value(key)));
            Ok((keys.into_iter().collect::<Result<_, _>>()?, page))
        })
    }

    fn get_route_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>> {
        let column = col(format!("{}.{}", M::META.table, M::META.route_key));
        let keys = keys.pluck::<<M as RouteModel>::Key>(column);
        Box::pin(async move { Ok(keys.await?.iter().map(serde_json::to_value).collect::<Result<_, _>>()?) })
    }

    fn column_value<'a>(&self, record: &'a ErasedRecord<'_>, name: &str) -> laravel::Result<Option<db::Value<'a>>> {
        let record = record.downcast_ref::<M>()?;
        Ok(M::META
            .columns
            .iter()
            .find(|column| column.name == name)
            .map(|column| (column.value)(record)))
    }

    fn touch<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        before: &'a ErasedRecord<'a>,
        precision: u8,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let Some(stamp) = M::META.updated_at else {
                return Ok(());
            };
            if self.column_value(record, stamp.name)? != self.column_value(before, stamp.name)? {
                return Ok(());
            }
            let key = M::META.key.name();
            let Some(value) = self.key(&attribute_of(record.downcast_ref::<M>()?, key)?) else {
                return Ok(());
            };
            let step = 10_i128.pow(9 - u32::from(precision.min(9)));
            let now = laravel::now().timestamp().as_nanosecond();
            let now = Timestamp::from_nanosecond(now - now.rem_euclid(step))?;
            (self.0)()
                .filter(col(key).eq(value))
                .update_values(Values::new().set(stamp.name, now))
                .await?;
            (stamp.set)(record.downcast_mut::<M>()?, now);
            Ok(())
        })
    }

    fn aggregate(&self, query: ModelQuery, aggregate: Aggregate, within: Option<Within>) -> BoxFuture<'static, Value> {
        M::aggregate(query.downcast::<M>(), aggregate, within)
    }

    fn trend(&self, query: ModelQuery, aggregate: Aggregate, buckets: Buckets) -> BoxFuture<'static, Vec<TrendRow>> {
        M::trend(query.downcast::<M>(), aggregate, buckets)
    }

    fn group(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        column: &'static str,
        key: Decoded,
    ) -> BoxFuture<'static, Vec<GroupRow<Value>>> {
        grouped(query.downcast::<M>(), aggregate, column, key)
    }
}

impl ModelFacts {
    /// Those of the model that `query` reads.
    pub fn of<M: Model + Serialize + RouteModel<Key: IntoExpr + Decode + Serialize>>(
        query: fn() -> Builder<M>,
    ) -> Self {
        let meta = M::META;
        Self {
            record: RecordFacts::model::<M>(),
            table: meta.table,
            connection: meta.connection,
            deleted_at: None,
            tenant_ownership: TenantOwnership::Undeclared,
            fields: meta
                .columns
                .iter()
                .map(|field| FieldFact {
                    name: field.name,
                    required: field.required,
                    relations: field.relations,
                })
                .collect(),
            queries: Box::new(Of(query)),
            columns: Vec::new(),
            relations: Vec::new(),
            relation_columns: Vec::new(),
            searched_related: Vec::new(),
            described: Vec::new(),
        }
    }

    /// With the column of the deletion time that a resource that soft-deletes its records sets.
    #[must_use]
    pub fn deleted_at<M: Model>(mut self, column: Column<M, Option<Timestamp>>) -> Self {
        self.deleted_at = Some(column.name());
        self
    }

    /// With how a tenant owns the resource's records.
    #[must_use]
    pub fn tenant_ownership(mut self, ownership: TenantOwnership) -> Self {
        self.tenant_ownership = ownership;
        self
    }

    /// With the model's columns that the declarations name.
    #[must_use]
    pub fn columns(mut self, columns: Vec<ColumnFact>) -> Self {
        self.columns = columns;
        self
    }

    /// With the model's relations that the table's columns, filters and constraints go through.
    #[must_use]
    pub fn relations(mut self, relations: Vec<RelationFact>) -> Self {
        self.relations = relations;
        self
    }

    /// With the columns that show the records of those relations.
    #[must_use]
    pub fn relation_columns(mut self, columns: Vec<RelationColumn>) -> Self {
        self.relation_columns = columns;
        self
    }

    /// With the related columns that the global search looks in, each with the name of its relation.
    #[must_use]
    pub fn searched_related(mut self, columns: Vec<(&'static str, ColumnFact)>) -> Self {
        self.searched_related = columns;
        self
    }

    /// With the JSON Schemas of the columns that the form, the table and the infolist show, where their
    /// types have one.
    #[must_use]
    pub fn described(mut self, columns: Vec<Option<DescribedAs>>) -> Self {
        self.described = columns.into_iter().flatten().collect();
        self
    }

    // The JSON Schema of what a client reads under `name`: any value for a column whose type has none, and `None` for a
    // name that is neither a column of the model's nor one of a relation's that the table shows.
    pub(crate) fn attribute_schema(&self, name: &str) -> Option<Schema> {
        if let Some(shown) = self.table_column(name) {
            return Some(self.relation_schema(shown));
        }
        self.has_column(name).then(|| {
            self.described
                .iter()
                .find(|(described, _)| *described == name)
                .map_or_else(json_schema::any, |(_, schema)| json_schema::as_read(schema()))
        })
    }

    fn relation_schema(&self, shown: &RelationColumn) -> Schema {
        let (values, relates_one) = match shown.value {
            RelationValue::Count => return json_schema::schema(json!({ "type": "integer", "minimum": 0 })),
            RelationValue::Exists => return json_schema::schema(json!({ "type": "boolean" })),
            RelationValue::Trend(_) => return json_schema::array_of(json_schema::schema(json!({ "type": "number" }))),
            // A decimal's is text, and one of no records `null`.
            RelationValue::Sum(_) | RelationValue::Avg(_) => {
                return json_schema::schema(json!({ "type": ["number", "string", "null"] }));
            }
            RelationValue::Max(_) | RelationValue::Min(_) => {
                let values = shown
                    .described
                    .map_or_else(json_schema::any, |(_, schema)| json_schema::as_read(schema()));
                return json_schema::nullable(values);
            }
            RelationValue::Column(_) => (
                shown
                    .column
                    .as_ref()
                    .and_then(|column| column.json_schema)
                    .map_or_else(json_schema::any, |schema| json_schema::as_read(schema())),
                shown.relates_one(),
            ),
        };
        // A record may relate none, or one that the user may not see.
        if relates_one {
            json_schema::nullable(values)
        } else {
            json_schema::array_of(values)
        }
    }

    // Whether the global search's column `column` of the records that `relation` relates holds text.
    pub(crate) fn is_related_text(&self, relation: &str, column: &str) -> bool {
        self.searched_related
            .iter()
            .any(|(name, fact)| *name == relation && fact.name() == column && fact.is_text())
    }

    /// The columns of related records among `names`, which a table searches, and among those of the global search that
    /// hold a text for each content locale: each with its name, the related model and the related column's name.
    pub fn searched_translations(&self, names: &[&str]) -> Vec<(String, TypeId, &'static str)> {
        let listed = names.iter().filter_map(|name| {
            let (_, relation, column) = self.related_column(name)?;
            Some((relation, column))
        });
        let global = self
            .searched_related
            .iter()
            .filter_map(|(relation, column)| Some((self.relation(relation)?, column)));
        let mut found: Vec<(String, TypeId, &'static str)> = listed
            .chain(global)
            .filter(|(_, column)| column.holds_translations())
            .map(|(relation, column)| {
                let name = format!("{}__{}", relation.name(), column.name());
                (name, relation.related.into(), column.name())
            })
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    // The related columns that the global search looks in, each with its relation.
    pub(super) fn searched_related_names(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.searched_related
            .iter()
            .map(|(relation, fact)| (*relation, fact.name()))
    }

    /// What the engine knows of its records, whatever its query.
    pub fn record(&self) -> &RecordFacts {
        &self.record
    }

    // Whether the records are those of `other`, as two resources over one model's are.
    pub(super) fn is_of(&self, other: &Self) -> bool {
        self.queries.model() == other.queries.model()
    }

    // Every record, whatever the resource's query scope.
    pub(crate) fn query(&self) -> ModelQuery {
        self.queries.query()
    }

    pub(super) fn table(&self) -> Table {
        Table {
            connection: self.connection,
            name: self.table,
            columns: self.fields.iter().map(|field| field.name).collect(),
        }
    }

    // The condition of the row of `record` alone.
    pub(super) fn is_record(&self, record: &ErasedRecord<'_>) -> laravel::Result<Condition> {
        let key = self.record.key_of(record)?;
        let value = self
            .queries
            .key(&key)
            .ok_or_else(|| laravel::Error::msg(format!("`{key}` is no key of `{}`", self.table)))?;
        Ok(self.key_column().eq(value))
    }

    pub(crate) fn connection(&self) -> laravel::Result<Connection> {
        connection_of(self.connection)
    }

    pub(crate) async fn holds_rows(&self, rows: u64) -> laravel::Result<bool> {
        let connection = self.connection()?;
        let first = connection.table(self.table).select([self.key_column()]).limit(rows);
        Ok(connection.table(db::sub(first, "counted")).count().await? == rows)
    }

    /// The name of `column` with its table's, as the list's joins need it.
    pub fn qualified(&self, column: &str) -> String {
        format!("{}.{column}", self.table)
    }

    /// The column `name` of the model's table.
    pub fn column(&self, name: &str) -> Expr {
        db::col(self.qualified(name))
    }

    /// The column of the model's key.
    pub fn key_column(&self) -> Expr {
        self.column(self.record.key)
    }

    /// The column of the key that URLs name a record by.
    pub fn route_key_column(&self) -> Expr {
        self.column(self.record.route_key)
    }

    pub(crate) fn deletion_time(&self) -> Option<Expr> {
        self.deleted_at.map(|name| self.column(name))
    }

    // `None` for a text that isn't a route key of the model's.
    pub(crate) fn parse_route_key(&self, text: &str) -> Option<Expr> {
        self.queries.route_key(text)
    }

    pub(crate) fn parse_route_keys<'k>(&self, texts: impl IntoIterator<Item = &'k String>) -> Vec<Expr> {
        texts
            .into_iter()
            .filter_map(|text| self.parse_route_key(text))
            .collect()
    }

    /// Of `texts`, those that are route keys of the model's, as its column holds them.
    pub fn route_keys(&self, texts: &[String]) -> Vec<Expr> {
        self.parse_route_keys(texts)
    }

    // As `parse_route_key`, for the model's key.
    pub(crate) fn parse_key(&self, text: &str) -> Option<Expr> {
        self.queries.parse_key(text)
    }

    // `None` for a value that isn't a key of the model's.
    pub(crate) fn decode_key(&self, value: &Value) -> Option<Expr> {
        self.queries.key(value)
    }

    // As `key_text`, of the key in the `column` of `row`.
    pub(crate) fn row_key_text(&self, row: &Row, column: &str) -> laravel::Result<String> {
        self.queries.row_key_text(row, column)
    }

    // Each key once, or `None` when one of `texts` isn't a key of the model's.
    pub(crate) fn parse_keys(&self, texts: &[String]) -> Option<Vec<Expr>> {
        self.queries.keys(texts)
    }

    // The keys that `keys`, a query that selects the model's key alone, finds.
    pub(crate) fn get_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>> {
        self.queries.get_keys(keys)
    }

    // As `get_keys`, one after the other.
    pub(crate) fn stream_keys(&self, keys: &Builder) -> BoxStream<'static, laravel::Result<Value>> {
        self.queries.stream_keys(keys)
    }

    // As `get_keys`, of a page of them, or of the first without one.
    pub(crate) fn simple_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        page: Option<u64>,
    ) -> BoxFuture<'static, (Vec<Value>, SimplePaginator<()>)> {
        self.queries.simple_key_page(keys, per_page, page.unwrap_or(1))
    }

    // As `get_keys`, of the page of `Sort::cursor_keys` after `cursor`, or of the first without one.
    pub(crate) fn cursor_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        cursor: Option<String>,
    ) -> BoxFuture<'static, (Vec<Value>, CursorPaginator<()>)> {
        self.queries.cursor_key_page(keys, per_page, cursor.unwrap_or_default())
    }

    pub(crate) fn is_trashed(&self, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        match self.deleted_at {
            Some(name) => Ok(!self.record.attribute(record, name)?.is_null()),
            None => Ok(false),
        }
    }

    // The value that `record` holds in the model's column `name`, as the database takes it.
    pub(crate) fn column_value<'a>(
        &self,
        record: &'a ErasedRecord<'_>,
        name: &str,
    ) -> laravel::Result<Option<db::Value<'a>>> {
        self.queries.column_value(record, name)
    }

    // What `record` holds in the JSON column `name`, which the model may leave out of its own JSON.
    pub(crate) fn json_value(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        match self.column_value(record, name)? {
            Some(db::Value::Json(Some(json))) => Ok(serde_json::to_value(json)?),
            _ => Ok(Value::Null),
        }
    }

    // Moves the `updated_at` of `record`, if its model has one that a write of its columns hasn't moved since `before`. The
    // record holds the time as the connection's precision stores it.
    pub(crate) async fn touch(
        &self,
        record: &mut ErasedRecord<'static>,
        before: &ErasedRecord<'_>,
    ) -> laravel::Result<()> {
        let precision = self.connection()?.configuration().time_precision;
        self.queries.touch(record, before, precision).await
    }

    // The key of `record`, which a `unique` rule ignores on edit.
    pub(crate) fn key_value(&self, record: &ErasedRecord<'_>) -> laravel::Result<db::Value<'static>> {
        let value = self.column_value(record, self.record.key)?;
        value.map(db::Value::into_owned).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the columns of `{}` don't include its key `{}`",
                self.record.name, self.record.key
            ))
        })
    }

    // The columns that a create must set.
    pub(crate) fn required_columns(&self) -> Vec<&'static str> {
        self.fields
            .iter()
            .filter(|field| field.required)
            .map(|field| field.name)
            .collect()
    }

    // Those of the records that `query` finds, in its order, which reads nothing else of them.
    pub(crate) async fn route_keys_of(&self, query: ModelQuery) -> laravel::Result<Vec<String>> {
        let keys = query.select_column(self.route_key_column());
        let keys = self.queries.get_route_keys(&keys).await?;
        keys.into_iter()
            .map(|key| self.record.route_key_text(&to_wire(key)))
            .collect()
    }

    pub(crate) fn has_column(&self, name: &str) -> bool {
        self.fields.iter().any(|field| field.name == name)
    }

    // Of the model's `#[belongs_to]` relation of that name.
    pub(crate) fn foreign_key(&self, relation: &str) -> Option<ForeignKey> {
        self.fields
            .iter()
            .find(|field| field.relations.contains(&relation))
            .map(|field| ForeignKey {
                name: field.name,
                required: field.required,
            })
    }

    // The model's `#[belongs_to]` relations, each with its foreign key.
    pub(crate) fn foreign_keys(&self) -> Vec<(&'static str, &'static str)> {
        self.fields
            .iter()
            .flat_map(|field| field.relations.iter().map(|&relation| (relation, field.name)))
            .collect()
    }

    pub(crate) fn relation(&self, name: &str) -> Option<&RelationFact> {
        self.relations.iter().find(|relation| relation.name() == name)
    }

    // `query` with the relations of the relation columns that `shown` names, or their aggregates, of the related records
    // that `related` leaves.
    pub(crate) fn with_relations(&self, query: ModelQuery, shown: &[&str], related: &ShownRelated) -> ModelQuery {
        self.relation_columns
            .iter()
            .filter(|column| shown.contains(&column.key()))
            .fold(query, |query, column| {
                let condition = match column.value {
                    RelationValue::Column(_) => related.shown(column.relation()),
                    _ => related.counted(column.relation()),
                };
                column.load(query, condition)
            })
    }

    // Loads into `records`, which the query of `with_relations` read, the relations that it can't load there.
    pub(crate) async fn load_relations(
        &self,
        records: &mut Records,
        shown: &[&str],
        related: &ShownRelated,
    ) -> laravel::Result<()> {
        for column in &self.relation_columns {
            if shown.contains(&column.key())
                && let Some(condition) = related.shown(column.relation())
            {
                column.load_found(records, condition).await?;
            }
        }
        Ok(())
    }

    // The values of the relation columns that `shown` names, from the relations that `with_relations` loaded with
    // `related`.
    pub(crate) fn relation_values(
        &self,
        record: &ErasedRecord<'_>,
        shown: &[&str],
        related: &ShownRelated,
    ) -> laravel::Result<Map<String, Value>> {
        self.relation_columns
            .iter()
            .filter(|column| shown.contains(&column.key()))
            .map(|column| {
                let value = if Self::hides(record, column, related) {
                    Value::Null
                } else {
                    related.text(column.key(), column.read(record)?)
                };
                Ok((column.key().to_owned(), value))
            })
            .collect()
    }

    // Whether `column` shows a related record's column and `related` leaves out the one that `record` belongs to.
    fn hides(record: &ErasedRecord<'_>, column: &RelationColumn, related: &ShownRelated) -> bool {
        matches!(column.value, RelationValue::Column(_))
            && related.may_hide(column.relation())
            && !column.is_shown(record)
    }

    // The attributes that `related` leaves out of a whole record, which holds the related records that loaded.
    pub(crate) fn hidden_relations(
        &self,
        record: &ErasedRecord<'_>,
        shown: &[&str],
        related: &ShownRelated,
    ) -> impl Iterator<Item = &'static str> {
        self.relation_columns
            .iter()
            .filter(move |column| shown.contains(&column.key()) && Self::hides(record, column, related))
            .map(RelationColumn::relation)
    }

    // The attributes of `record` that `names` names, a relation column's among them.
    pub(crate) fn shown_attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        related: &ShownRelated,
    ) -> laravel::Result<Value> {
        let relations = self.relation_values(record, names, related)?;
        Ok(Value::Object(self.record.attributes(record, names, relations)?))
    }

    // The relation column of the table that shows the column of a related record under `name`.
    pub(crate) fn related_column(&self, name: &str) -> Option<(&RelationColumn, &RelationFact, &ColumnFact)> {
        let shown = self.table_column(name)?;
        Some((shown, self.relation(shown.relation)?, shown.column.as_ref()?))
    }

    // The key of the record that the relation column `name` relates to `record` and `related` leaves, or `null`: the
    // foreign key that a `#[belongs_to]` relation's record holds, whether the relation loaded or not, or else the loaded
    // record's.
    pub(crate) fn related_key(
        &self,
        record: &ErasedRecord<'_>,
        name: &str,
        related: &ShownRelated,
    ) -> laravel::Result<Value> {
        let Some(shown) = self.table_column(name) else {
            return Ok(Value::Null);
        };
        if Self::hides(record, shown, related) {
            return Ok(Value::Null);
        }
        match self.foreign_key(shown.relation) {
            Some(foreign_key) => self.record.attribute(record, foreign_key.name),
            None => shown.related_key(record),
        }
    }

    pub(crate) fn table_column(&self, name: &str) -> Option<&RelationColumn> {
        self.relation_columns
            .iter()
            .find(|column| column.key == name && !column.only_exported)
    }

    fn declared(&self, name: &str) -> Option<&ColumnFact> {
        self.columns.iter().find(|column| column.name() == name)
    }

    // The model's column `name` that the declarations name, with what an aggregate reads of it.
    pub(crate) fn aggregated_column(&self, name: &str) -> Option<(&'static str, ColumnKind)> {
        self.declared(name).map(|column| (column.name(), column.kind))
    }

    // The value of `aggregate` over `query`'s records, within `within`'s dates when it has them, as a typed `Stat` reads
    // it.
    pub(crate) fn aggregate(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        within: Option<Within>,
    ) -> BoxFuture<'static, Value> {
        self.queries.aggregate(query, aggregate, within)
    }

    // The rows of each of `buckets`, as a typed `Trend` reads them.
    pub(crate) fn trend(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        buckets: Buckets,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        self.queries.trend(query, aggregate, buckets)
    }

    // The rows of each value of `column`, which `key` reads, as a typed `Partition` by the column's values reads them.
    pub(crate) fn group(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        column: &'static str,
        key: Decoded,
    ) -> BoxFuture<'static, Vec<GroupRow<Value>>> {
        self.queries.group(query, aggregate, column, key)
    }

    /// `value` bound as the type of the model's column `name`, so that a date compares as one rather
    /// than as text. `None` for a value that doesn't decode as that type, or that is `null`.
    pub fn literal(&self, name: &str, value: Value) -> Option<Expr> {
        self.declared(name).map_or(untyped as Literal, |column| column.literal)(value)
    }

    // Whether the table's column `name` can hold NULL. A record without a related record has NULL in a relationship's
    // column.
    pub(crate) fn is_nullable(&self, name: &str) -> bool {
        if let Some(column) = self.declared(name) {
            return column.is_nullable;
        }
        self.table_column(name).is_some_and(RelationColumn::is_total_nullable)
            || self.related_column(name).is_some_and(|(_, relation, column)| {
                column.is_nullable
                    || self
                        .foreign_key(relation.name())
                        .is_none_or(|foreign| !foreign.required)
            })
    }

    // Whether `name` is a foreign key that can hold NULL and that the declarations don't name as a column.
    pub(crate) fn is_undeclared_optional_key(&self, name: &str) -> bool {
        self.declared(name).is_none()
            && self
                .fields
                .iter()
                .any(|field| field.name == name && !field.relations.is_empty() && !field.required)
    }

    // Whether the table's column `name` holds text, which a sort's collation orders.
    pub(crate) fn is_text(&self, name: &str) -> bool {
        self.declared(name)
            .or_else(|| self.related_column(name).map(|(_, _, column)| column))
            .is_some_and(ColumnFact::is_text)
    }

    // Whether `name` is one of the model's own text columns, which a full-text search looks in.
    pub(crate) fn is_text_column(&self, name: &str) -> bool {
        self.related_column(name).is_none() && self.declared(name).is_some_and(ColumnFact::is_text)
    }

    pub(crate) fn can_search(&self, name: &str) -> bool {
        self.related_column(name).is_some() || self.declared(name).is_some()
    }

    pub(crate) fn text_matches(
        &self,
        text: Expr,
        term: &str,
        folded: bool,
        mode: SearchMode,
        place: Place,
    ) -> laravel::Result<Condition> {
        Ok(text_matches(
            self.connection()?.driver(),
            text,
            term,
            folded,
            mode,
            place,
        ))
    }

    // Whether the panel's driver translates the column `name`.
    pub(crate) async fn is_translated(&self, name: &str) -> bool {
        title_locale(self.queries.model(), name).await.is_some()
    }

    // `query` in the order of the column `name`, which titles the records: that of a translated column of a list.
    pub(super) async fn order_by_title(&self, query: ModelQuery, name: &str) -> laravel::Result<ModelQuery> {
        let Some(locale) = title_locale(self.queries.model(), name).await else {
            return Ok(query.order_by(self.column(name).order(Direction::Asc)));
        };
        let driver = self.connection()?.driver();
        let term = Term {
            target: collated_translation(
                translation(&self.qualified(name), &locale),
                driver,
                Collation::default(),
            ),
            direction: Direction::Asc,
            nulls: Nulls::default(),
            is_nullable: true,
        };
        Ok(term.order(driver, query))
    }

    // The condition that the translatable column `column`, as a query names it, holds text with `term` at `place` in one
    // of `locales`.
    pub(crate) fn translation_matches(
        &self,
        column: &str,
        locales: &[String],
        term: &str,
        folded: bool,
        place: Place,
    ) -> laravel::Result<Condition> {
        let matches = locales
            .iter()
            .map(|locale| {
                let text = translation(column, locale);
                self.text_matches(text, term, folded, SearchMode::Contains, place)
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        Ok(db::any(matches))
    }

    // The condition that the translatable column `name` holds no text in `locale`.
    pub(crate) fn untranslated(&self, name: &str, locale: &str) -> Condition {
        let text = translation(&self.qualified(name), locale);
        raw!("coalesce(trim({text}), '') = ''").into()
    }

    // The condition that the term `term` of a search puts on the searchable column `name`, or `None` when no value of
    // the column can match it. A relationship's column matches the related records that its cell shows, those that
    // `related` leaves.
    pub(crate) async fn search_condition(
        &self,
        name: &str,
        term: &str,
        folded: bool,
        mode: SearchMode,
        related: &ShownRelated,
    ) -> laravel::Result<Option<Condition>> {
        if let Some((_, relation, column)) = self.related_column(name) {
            // Named alone, which the related model's query reads from its own table, even when the relation relates the
            // model's table to itself.
            let mut matches = if related.translates(name) {
                self.translation_matches(column.name(), &searched_locales().await, term, folded, Place::Within)?
            } else if column.is_text() {
                self.text_matches(col(column.name()), term, folded, mode, Place::Within)?
            } else {
                return Ok(None);
            };
            if let Some(shown) = related.shown(relation.name()) {
                matches &= shown;
            }
            return self.related_matches(relation, matches).await;
        }
        let Some(column) = self.declared(name) else {
            return Ok(None);
        };
        Ok(match column.search {
            Searched::Text => Some(self.text_matches(self.column(name), term, folded, mode, Place::Within)?),
            Searched::Value(decode) => decode(term).map(|value| self.column(name).eq(value)),
            Searched::Translations | Searched::Nothing => None,
        })
    }

    // The records whose related record through `relation` meets `matches`, or `None` when no related record does, which
    // the related records' keys tell first. Through a `#[belongs_to]` relation, the foreign key's index then finds the
    // records, beside the search's other columns, as `fk in (keys)`. Past `MAX_RELATED_MATCHES` of them, and through any
    // other relation, whose column that holds the record's key laravel-rust's `Relation` doesn't name, a subquery that
    // relates each record finds them.
    pub(crate) async fn related_matches(
        &self,
        relation: &RelationFact,
        matches: Condition,
    ) -> laravel::Result<Option<Condition>> {
        let Some(related) = relation.query() else {
            return Ok(Some(relation.relates(matches)));
        };
        let foreign = self.foreign_key(relation.name());
        let read = if foreign.is_some() { MAX_RELATED_MATCHES + 1 } else { 1 };
        let keys = related.filter(matches.clone()).limit(read).keys().await?;
        if keys.is_empty() {
            return Ok(None);
        }
        Ok(Some(match foreign {
            Some(foreign) if keys.len() as u64 <= MAX_RELATED_MATCHES => self.column(foreign.name).is_in(keys),
            _ => relation.relates(matches),
        }))
    }
}

impl fmt::Debug for ModelFacts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ModelFacts")
            .field("name", &self.record.name)
            .finish_non_exhaustive()
    }
}
