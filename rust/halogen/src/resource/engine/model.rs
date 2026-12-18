use std::any::TypeId;
use std::collections::HashSet;
use std::fmt;

use laravel::db::{self, Builder, Condition, Connection, Decode, Expr, FromRow, IntoExpr, Row, Values, col};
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
use super::order::{ROW_KEY, RelatedTrash};
use super::query::ModelQuery;
use super::records::Records;
use super::relations::{ForeignKey, RelationColumn, RelationFact};
use crate::form::input::to_wire;
use crate::form::json_schema;
use crate::model_column::RelationValue;
use crate::model_database::{text_matches, translation_matches, untranslated};
use crate::resource::attributes::{attribute_of, attributes_of};
use crate::resource::{BoxFuture, ErasedRecord, decode_key, parse_key};
use crate::schema::Interval;
use crate::table::{MAX_RELATED_MATCHES, SearchMode, option_text};
use crate::widgets::{Aggregate, Aggregates, GroupRow, TrendRow, Within, grouped};

/// What the engine knows of a resource's model: its table, the columns and the relations that the
/// resource's declarations name, and how its keys and its records read. `#[halogen::resource]`
/// gathers them once per resource.
pub struct ModelFacts {
    pub(crate) model: TypeId,
    pub(crate) name: &'static str,
    pub(crate) table: &'static str,
    pub(crate) key: &'static str,
    pub(crate) route_key: &'static str,
    pub(crate) connection: Option<&'static str>,
    pub(crate) deleted_at: Option<&'static str>,
    fields: Vec<FieldFact>,
    record: Box<dyn RecordFacts>,
    columns: Vec<ColumnFact>,
    relations: Vec<RelationFact>,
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

trait RecordFacts: Send + Sync {
    fn query(&self) -> ModelQuery;

    fn no_records(&self) -> Records;

    fn route_key(&self, text: &str) -> Option<Expr>;

    fn decode_route_key(&self, value: &Value) -> Option<Expr>;

    fn parse_key(&self, text: &str) -> Option<Expr>;

    fn key(&self, value: &Value) -> Option<Expr>;

    fn key_text(&self, value: &Value) -> Option<String>;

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

    fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value>;

    fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>>;

    fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value>;

    fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>>;

    fn column_value<'a>(&self, record: &'a ErasedRecord<'_>, name: &str) -> laravel::Result<Option<db::Value<'a>>>;

    fn touch<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        before: &'a ErasedRecord<'a>,
        precision: u8,
    ) -> BoxFuture<'a, ()>;

    fn aggregate(&self, query: ModelQuery, aggregate: Aggregate, within: Option<Within>) -> BoxFuture<'static, Value>;

    fn trend(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: Timestamp,
        to: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>>;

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

impl<M: Model + Serialize + RouteModel<Key: IntoExpr + Decode + Serialize>> RecordFacts for Of<M> {
    fn query(&self) -> ModelQuery {
        ModelQuery::new((self.0)())
    }

    fn no_records(&self) -> Records {
        Records::new(Vec::<M>::new())
    }

    fn route_key(&self, text: &str) -> Option<Expr> {
        parse_key::<<M as RouteModel>::Key>(text).ok().map(db::expr)
    }

    fn decode_route_key(&self, value: &Value) -> Option<Expr> {
        decode_key::<<M as RouteModel>::Key>(value).map(db::expr)
    }

    fn parse_key(&self, text: &str) -> Option<Expr> {
        parse_key::<<M as Model>::Key>(text).ok().map(db::expr)
    }

    fn key(&self, value: &Value) -> Option<Expr> {
        decode_key::<<M as Model>::Key>(value).map(db::expr)
    }

    fn key_text(&self, value: &Value) -> Option<String> {
        decode_key::<<M as Model>::Key>(value).map(|key| key.to_string())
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

    fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Ok(to_wire(serde_json::to_value(record.downcast_ref::<M>()?)?))
    }

    fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        attributes_of(record.downcast_ref::<M>()?, names, beside)
    }

    fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        attribute_of(record.downcast_ref::<M>()?, name)
    }

    fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        Ok(ErasedRecord::owned(
            record.resource(),
            record.downcast_ref::<M>()?.clone(),
        ))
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
            let Some(value) = self.key(&self.attribute(record, key)?) else {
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

    fn trend(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: Timestamp,
        to: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        M::trend(query.downcast::<M>(), aggregate, date, interval, from, to)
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
            model: TypeId::of::<M>(),
            name: meta.name,
            table: meta.table,
            key: meta.key.name(),
            route_key: meta.route_key,
            connection: meta.connection,
            deleted_at: None,
            fields: meta
                .columns
                .iter()
                .map(|field| FieldFact {
                    name: field.name,
                    required: field.required,
                    relations: field.relations,
                })
                .collect(),
            record: Box::new(Of(query)),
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
            // A decimal's is text, and one of no records `null`.
            RelationValue::Sum(_) | RelationValue::Avg(_) => {
                return json_schema::schema(json!({ "type": ["number", "string", "null"] }));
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

    // Every record, whatever the resource's query scope.
    pub(crate) fn query(&self) -> ModelQuery {
        self.record.query()
    }

    pub(crate) fn no_records(&self) -> Records {
        self.record.no_records()
    }

    pub(crate) fn connection(&self) -> laravel::Result<Connection> {
        match self.connection {
            Some(name) => db::connection(name),
            None => db::default_connection(),
        }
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
        self.column(self.key)
    }

    /// The column of the key that URLs name a record by.
    pub fn route_key_column(&self) -> Expr {
        self.column(self.route_key)
    }

    pub(crate) fn deletion_time(&self) -> Option<Expr> {
        self.deleted_at.map(|name| self.column(name))
    }

    // `None` for a text that isn't a route key of the model's.
    pub(crate) fn parse_route_key(&self, text: &str) -> Option<Expr> {
        self.record.route_key(text)
    }

    // `None` for a JSON value that isn't a route key of the model's.
    pub(crate) fn decode_route_key(&self, value: &Value) -> Option<Expr> {
        self.record.decode_route_key(value)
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
        self.record.parse_key(text)
    }

    // `None` for a value that isn't a key of the model's.
    pub(crate) fn decode_key(&self, value: &Value) -> Option<Expr> {
        self.record.key(value)
    }

    // The key of `value` as a text that tells it from every other key, or `None` for a value that isn't one.
    pub(crate) fn key_text(&self, value: &Value) -> Option<String> {
        self.record.key_text(value)
    }

    // As `key_text`, of the key in the `column` of `row`.
    pub(crate) fn row_key_text(&self, row: &Row, column: &str) -> laravel::Result<String> {
        self.record.row_key_text(row, column)
    }

    // Each key once, or `None` when one of `texts` isn't a key of the model's.
    pub(crate) fn parse_keys(&self, texts: &[String]) -> Option<Vec<Expr>> {
        self.record.keys(texts)
    }

    // The keys that `keys`, a query that selects the model's key alone, finds.
    pub(crate) fn get_keys(&self, keys: &Builder) -> BoxFuture<'static, Vec<Value>> {
        self.record.get_keys(keys)
    }

    // As `get_keys`, one after the other.
    pub(crate) fn stream_keys(&self, keys: &Builder) -> BoxStream<'static, laravel::Result<Value>> {
        self.record.stream_keys(keys)
    }

    // As `get_keys`, of a page of them, or of the first without one.
    pub(crate) fn simple_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        page: Option<u64>,
    ) -> BoxFuture<'static, (Vec<Value>, SimplePaginator<()>)> {
        self.record.simple_key_page(keys, per_page, page.unwrap_or(1))
    }

    // As `get_keys`, of the page of `Sort::cursor_keys` after `cursor`, or of the first without one.
    pub(crate) fn cursor_key_page(
        &self,
        keys: &Builder,
        per_page: u64,
        cursor: Option<String>,
    ) -> BoxFuture<'static, (Vec<Value>, CursorPaginator<()>)> {
        self.record.cursor_key_page(keys, per_page, cursor.unwrap_or_default())
    }

    // `record` as the wire holds it.
    pub(crate) fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.record.json(record)
    }

    pub(crate) fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        self.record.attributes(record, names, beside)
    }

    pub(crate) fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        self.record.attribute(record, name)
    }

    pub(crate) fn is_trashed(&self, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        match self.deleted_at {
            Some(name) => Ok(!self.attribute(record, name)?.is_null()),
            None => Ok(false),
        }
    }

    pub(crate) fn key_of(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.attribute(record, self.key)
    }

    // A copy of `record` that the engine keeps.
    pub(crate) fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        self.record.copy(record)
    }

    // The value that `record` holds in the model's column `name`, as the database takes it.
    pub(crate) fn column_value<'a>(
        &self,
        record: &'a ErasedRecord<'_>,
        name: &str,
    ) -> laravel::Result<Option<db::Value<'a>>> {
        self.record.column_value(record, name)
    }

    // Moves the `updated_at` of `record`, if its model has one that a write of its columns hasn't moved since `before`. The
    // record holds the time as the connection's precision stores it.
    pub(crate) async fn touch(
        &self,
        record: &mut ErasedRecord<'static>,
        before: &ErasedRecord<'_>,
    ) -> laravel::Result<()> {
        let precision = self.connection()?.configuration().time_precision;
        self.record.touch(record, before, precision).await
    }

    // The key of `record`, which a `unique` rule ignores on edit.
    pub(crate) fn key_value(&self, record: &ErasedRecord<'_>) -> laravel::Result<db::Value<'static>> {
        let value = self.column_value(record, self.key)?;
        value.map(db::Value::into_owned).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the columns of `{}` don't include its key `{}`",
                self.name, self.key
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

    // The text that URLs and a bulk action's selection name `record` by.
    pub(crate) fn route_key_of(&self, record: &ErasedRecord<'_>) -> laravel::Result<String> {
        self.route_key_text(&self.attribute(record, self.route_key)?)
    }

    // Those of the records that `query` finds, in its order, which reads nothing else of them.
    pub(crate) async fn route_keys_of(&self, query: ModelQuery) -> laravel::Result<Vec<String>> {
        let keys = query.select_column(self.route_key_column());
        let keys = self.record.get_route_keys(&keys).await?;
        keys.into_iter().map(|key| self.route_key_text(&to_wire(key))).collect()
    }

    // As `route_key_of`, of a record's attributes.
    pub(crate) fn route_key_in(&self, record: &Value) -> laravel::Result<String> {
        self.route_key_text(&record[self.route_key])
    }

    fn route_key_text(&self, key: &Value) -> laravel::Result<String> {
        option_text(key).ok_or_else(|| {
            let (name, route_key) = (self.name, self.route_key);
            laravel::Error::msg(format!("a `{name}` record serializes no route key `{route_key}`"))
        })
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

    // `query` with the relations of the relation columns that `shown` names, or their aggregates, without the related
    // records in `trash`.
    pub(crate) fn with_relations(&self, query: ModelQuery, shown: &[&str], trash: &RelatedTrash) -> ModelQuery {
        self.relation_columns
            .iter()
            .filter(|column| shown.contains(&column.key()))
            .fold(query, |query, column| column.load(query, trash.of(column.relation())))
    }

    // The values of the relation columns that `shown` names, from the relations that `with_relations` loaded.
    pub(crate) fn relation_values(
        &self,
        record: &ErasedRecord<'_>,
        shown: &[&str],
    ) -> laravel::Result<Map<String, Value>> {
        self.relation_columns
            .iter()
            .filter(|column| shown.contains(&column.key()))
            .map(|column| Ok((column.key().to_owned(), column.read(record)?)))
            .collect()
    }

    // The attributes of `record` that `names` names, a relation column's among them.
    pub(crate) fn shown_attributes(&self, record: &ErasedRecord<'_>, names: &[&str]) -> laravel::Result<Value> {
        let relations = self.relation_values(record, names)?;
        Ok(Value::Object(self.attributes(record, names, relations)?))
    }

    // The relation column of the table that shows the column of a related record under `name`.
    pub(crate) fn related_column(&self, name: &str) -> Option<(&RelationColumn, &RelationFact, &ColumnFact)> {
        let shown = self.table_column(name)?;
        Some((shown, self.relation(shown.relation)?, shown.column.as_ref()?))
    }

    // The key of the record that the relation column `name` relates to `record`, or `null`: the foreign key that a
    // `#[belongs_to]` relation's record holds, whether the relation loaded or not, or else the loaded record's.
    pub(crate) fn related_key(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        let Some(shown) = self.table_column(name) else {
            return Ok(Value::Null);
        };
        match self.foreign_key(shown.relation) {
            Some(foreign_key) => self.attribute(record, foreign_key.name),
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
        self.record.aggregate(query, aggregate, within)
    }

    // The rows of each bucket of `interval` of `date` between `from` and `to`, as a typed `Trend` reads them.
    pub(crate) fn trend(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        date: &'static str,
        interval: Interval,
        from: Timestamp,
        to: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        self.record.trend(query, aggregate, date, interval, from, to)
    }

    // The rows of each value of `column`, which `key` reads, as a typed `Partition` by the column's values reads them.
    pub(crate) fn group(
        &self,
        query: ModelQuery,
        aggregate: Aggregate,
        column: &'static str,
        key: Decoded,
    ) -> BoxFuture<'static, Vec<GroupRow<Value>>> {
        self.record.group(query, aggregate, column, key)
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
        self.related_column(name).is_some_and(|(_, relation, column)| {
            column.is_nullable
                || self
                    .foreign_key(relation.name())
                    .is_none_or(|foreign| !foreign.required)
        })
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
        column: &str,
        term: &str,
        folded: bool,
        mode: SearchMode,
    ) -> laravel::Result<Condition> {
        text_matches(&self.connection()?, column, term, folded, mode)
    }

    // The condition that the translatable column `name` holds text that contains `term` in one of `locales`.
    pub(crate) fn translation_matches(
        &self,
        name: &str,
        locales: &[String],
        term: &str,
        folded: bool,
    ) -> laravel::Result<Condition> {
        let connection = self.connection()?;
        let matches = locales
            .iter()
            .map(|locale| translation_matches(&connection, &self.qualified(name), locale, term, folded))
            .collect::<laravel::Result<Vec<_>>>()?;
        Ok(db::any(matches))
    }

    // The condition that the translatable column `name` holds no text in `locale`.
    pub(crate) fn untranslated(&self, name: &str, locale: &str) -> laravel::Result<Condition> {
        Ok(untranslated(self.connection()?.driver(), &self.qualified(name), locale))
    }

    // The condition that the term `term` of a search puts on the searchable column `name`, or `None` when no value of
    // the column can match it.
    pub(crate) async fn search_condition(
        &self,
        name: &str,
        term: &str,
        folded: bool,
        mode: SearchMode,
    ) -> laravel::Result<Option<Condition>> {
        if let Some((_, relation, column)) = self.related_column(name) {
            if !column.is_text() {
                return Ok(None);
            }
            // Named alone, which the related model's query reads from its own table, even when the relation relates the
            // model's table to itself.
            let matches = self.text_matches(column.name(), term, folded, mode)?;
            return self.related_matches(relation, matches).await;
        }
        let Some(column) = self.declared(name) else {
            return Ok(None);
        };
        Ok(match column.search {
            Searched::Text => Some(self.text_matches(&self.qualified(name), term, folded, mode)?),
            Searched::Value(decode) => decode(term).map(|value| self.column(name).eq(value)),
            Searched::Nothing => None,
        })
    }

    // The records whose related record through `relation` meets `matches`, or `None` when no related record does.
    // Through a `#[belongs_to]` relation, the related records' keys come first, so that the foreign key's index finds
    // the records, beside the search's other columns, as `fk in (keys)`; past `MAX_RELATED_MATCHES` of them, and
    // through any other relation, a subquery finds the records.
    pub(crate) async fn related_matches(
        &self,
        relation: &RelationFact,
        matches: Condition,
    ) -> laravel::Result<Option<Condition>> {
        if let (Some(foreign), Some(related)) = (self.foreign_key(relation.name()), relation.query()) {
            let keys = related
                .filter(matches.clone())
                .limit(MAX_RELATED_MATCHES + 1)
                .keys()
                .await?;
            if keys.len() as u64 <= MAX_RELATED_MATCHES {
                return Ok((!keys.is_empty()).then(|| self.column(foreign.name).is_in(keys)));
            }
        }
        Ok(Some(relation.relates(matches)))
    }
}

impl fmt::Debug for ModelFacts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ModelFacts")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}
