use std::any::TypeId;
use std::fmt;
use std::sync::Arc;

use laravel::db::{self, Builder, Condition, Decode, Expr, raw};
use laravel::model::{
    BelongsTo, Column, HasOne, HasOneThrough, IntoAggregate, IntoCount, IntoEager, Model, MorphOne, Numeric, Ordered,
    Relation,
};
use serde_json::Value;

use super::columns::{ColumnFact, Decoded, DescribedAs};
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::records::Records;
use super::required::{FindsRecord, load_found};
use crate::entries::PeekSpec;
use crate::form::input::to_wire;
use crate::model_type::ModelType;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn, decode_key};
use crate::table::{RelationValue, TableSpec};

#[derive(Clone, Copy)]
pub(crate) struct ForeignKey {
    pub(crate) name: &'static str,
    pub(super) required: bool,
}

/// A relation of a resource's model that its table goes through.
pub struct RelationFact {
    name: &'static str,
    pub(crate) related: ModelType,
    pub(crate) related_table: &'static str,
    pub(crate) related_key: &'static str,
    pub(crate) related_connection: Option<&'static str>,
    exists: Box<dyn Fn(Option<Condition>) -> Condition + Send + Sync>,
    count: Box<dyn Fn(Option<Condition>) -> Expr + Send + Sync>,
    keys: fn(&[Value]) -> Vec<Expr>,
    row_key: Decoded,
    query: Option<Box<dyn Fn() -> ModelQuery + Send + Sync>>,
}

impl RelationFact {
    /// The relation `relation`, whose method is `name`, with a query of its related model where the
    /// table searches its records or a filter narrows them.
    pub fn new<M: Model, R: Relation<M>>(
        name: &'static str,
        relation: R,
        query: Option<fn() -> Builder<R::Related>>,
    ) -> Self {
        let related = <R::Related as Model>::META;
        Self {
            name,
            related: ModelType::of::<R::Related>(),
            related_table: related.table,
            related_key: related.key.name(),
            related_connection: related.connection,
            exists: Box::new(move |condition| match condition {
                Some(condition) => relation.exists_where(condition),
                None => relation.exists(),
            }),
            count: Box::new(move |condition| match condition {
                Some(condition) => db::expr(relation.count_where(condition)),
                None => db::expr(relation.count()),
            }),
            keys: |values| {
                values
                    .iter()
                    .filter_map(decode_key::<<R::Related as Model>::Key>)
                    .map(db::expr)
                    .collect()
            },
            row_key: |row, index| {
                let key = Option::<<R::Related as Model>::Key>::decode(row, index)?;
                Ok(serde_json::to_value(key)?)
            },
            query: query.map(|query| Box::new(move || ModelQuery::new(query())) as Box<_>),
        }
    }

    // How a row's foreign key of the relation reads as JSON.
    pub(crate) fn row_key(&self) -> Decoded {
        self.row_key
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    // That no related record meets `condition`, or that none exists.
    pub(crate) fn is_unrelated(&self, condition: Option<Condition>) -> Condition {
        !(self.exists)(condition)
    }

    pub(crate) fn relates(&self, condition: Condition) -> Condition {
        (self.exists)(Some(condition))
    }

    pub(crate) fn key(&self) -> Expr {
        db::col(format!("{}.{}", self.related_table, self.related_key))
    }

    // Those of `values` that are keys of the related model's.
    pub(crate) fn decode_keys(&self, values: &[Value]) -> Vec<Expr> {
        (self.keys)(values)
    }

    pub(crate) fn query(&self) -> Option<ModelQuery> {
        self.query.as_ref().map(|query| query())
    }

    // The related records that meet `untrashed`, or all of them.
    pub(crate) fn count(&self, untrashed: Option<Condition>) -> Expr {
        (self.count)(untrashed)
    }

    // The total that `value` names over the related records that meet `condition`. The framework's own totals take none,
    // so the rows are those that a relation limited to them holds.
    fn total(&self, value: RelationValue, condition: Condition) -> Option<Expr> {
        let (RelationValue::Sum(column)
        | RelationValue::Avg(column)
        | RelationValue::Max(column)
        | RelationValue::Min(column)) = value
        else {
            return None;
        };
        let column = db::col(format!("{TOTALLED}.{column}"));
        let total = match value {
            RelationValue::Sum(_) => {
                let sum = column.sum();
                db::expr(raw!("coalesce({sum}, 0)"))
            }
            RelationValue::Avg(_) => column.avg(),
            RelationValue::Max(_) => column.max(),
            _ => column.min(),
        };
        let is_related = self.relates(condition & self.key().eq(db::col(format!("{TOTALLED}.{}", self.related_key))));
        Some(db::expr(
            db::table(format!("{} as {TOTALLED}", self.related_table))
                .filter(is_related)
                .select([total]),
        ))
    }
}

// The alias of the related rows that a total adds up, apart from those that tell whether they relate.
const TOTALLED: &str = "halogen_totalled";

impl fmt::Debug for RelationFact {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("RelationFact").field(&self.name).finish()
    }
}

/// A column that shows the records of a [`RelationFact`], or an aggregate over them.
pub struct RelationColumn {
    pub(super) key: &'static str,
    pub(super) relation: &'static str,
    pub(crate) value: RelationValue,
    pub(super) column: Option<ColumnFact>,
    // The type of the related column that an aggregate picks its value from.
    pub(super) described: Option<DescribedAs>,
    // The table doesn't show it, so it neither sorts by it nor searches in it.
    pub(super) only_exported: bool,
    load: Box<dyn Fn(ModelQuery, Option<Condition>) -> ModelQuery + Send + Sync>,
    load_found: Option<LoadFound>,
    // A sum, average, maximum or minimum of the related records, by which the list sorts.
    total: Option<Box<dyn Fn() -> Expr + Send + Sync>>,
    is_text: bool,
    read: RecordFn<laravel::Result<Value>>,
    // The loaded related record's key, of a relation to one record.
    related_key: Option<RecordFn<laravel::Result<Value>>>,
    // Whether a record's related record met the condition that the relation loaded under.
    is_shown: Option<RecordFn<bool>>,
}

// Loads the related records that meet a condition into the records whose query found one, for a relation that must find
// its record and which the query so leaves unloaded.
type LoadFound = Box<dyn for<'a> Fn(&'a mut Records, Condition) -> BoxFuture<'a, ()> + Send + Sync>;

impl RelationColumn {
    /// The `column` of the related records, under `key`. `related` gives a record's related record
    /// once the relation has loaded, or its list of them, as JSON, `alone` reads the column of a
    /// `#[belongs_to]` relation without its record, `relates_one` tells a relation to one record, and `finds` is that of
    /// one that must be there.
    #[expect(clippy::too_many_arguments, reason = "the macro alone calls it")]
    pub fn column<M: Model, R: Relation<M> + IntoEager<M>>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        column: ColumnFact,
        alone: Option<TitleAlone<M>>,
        relates_one: bool,
        finds: Option<FindsRecord<M>>,
        related: fn(&M) -> serde_json::Result<Value>,
    ) -> Self {
        let related_key = <R::Related as Model>::META.key.name();
        let name = column.name();
        let belongs_to = M::META
            .columns
            .iter()
            .any(|field| field.relations.contains(&relation_name));
        let (load_alone, read_alone) = alone
            .filter(|_| belongs_to)
            .map(|alone| (alone.load, alone.read))
            .unzip();
        let finds = finds.filter(|_| !belongs_to).map(Arc::new);
        let is_required = finds.is_some();
        Self {
            key,
            relation: relation_name,
            value: RelationValue::Column(name),
            column: Some(column),
            described: None,
            only_exported: false,
            total: None,
            is_text: false,
            load: Box::new(move |query, shown| {
                let mut query = query.downcast::<M>();
                // A required relation fails to load without its record, so the query tells apart the record that the list
                // leaves out.
                if (belongs_to || is_required)
                    && let Some(shown) = shown.clone()
                {
                    query = query.with_exists(Relation::query(relation, |related| related.filter(shown)));
                }
                ModelQuery::new(match (&load_alone, shown) {
                    (Some(load), shown) => load(query, shown),
                    (None, Some(_)) if is_required => query,
                    (None, Some(shown)) if !belongs_to => {
                        query.with(Relation::query(relation, |related| related.filter(shown)))
                    }
                    (None, _) => query.with(relation),
                })
            }),
            load_found: finds.map(|finds| -> LoadFound {
                Box::new(move |records, shown| {
                    let finds = Arc::clone(&finds);
                    Box::pin(async move {
                        let Some(records) = records.of_mut::<M>() else {
                            return Ok(());
                        };
                        let related = Relation::query(relation, |related| related.filter(shown));
                        load_found(records, &**finds, related).await
                    })
                })
            }),
            read: RecordFn::new(move |record: &M| {
                Ok(to_wire(match &read_alone {
                    Some(read) => read(record),
                    None => titles(related(record)?, name),
                }))
            }),
            related_key: relates_one
                .then(|| RecordFn::new(move |record: &M| Ok(to_wire(titles(related(record)?, related_key))))),
            is_shown: None,
        }
    }

    /// Shows the related record of a record that `is_shown` accepts alone: whether the record's query
    /// found one that meets the relation's condition.
    #[must_use]
    pub fn shown_if<M: Model>(mut self, is_shown: fn(&M) -> bool) -> Self {
        self.is_shown = Some(RecordFn::new(is_shown));
        self
    }

    /// How many records `relation` relates, under `key`.
    pub fn count<M: Model, R: Relation<M> + IntoCount<M>>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self {
        Self::aggregate(
            key,
            relation_name,
            RelationValue::Count,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => query.with_count(Relation::query(relation, |related| related.filter(untrashed))),
                None => query.with_count(relation),
            },
        )
    }

    /// Whether `relation` relates any record, under `key`.
    pub fn exists<M: Model, R: Relation<M> + IntoCount<M>>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self {
        Self::aggregate(
            key,
            relation_name,
            RelationValue::Exists,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => query.with_exists(Relation::query(relation, |related| related.filter(untrashed))),
                None => query.with_exists(relation),
            },
        )
    }

    /// The sum of `column` over the records that `relation` relates, under `key`.
    pub fn sum<M, N, T, R>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        column: Column<N, T>,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self
    where
        M: Model,
        N: Model,
        T: Numeric + 'static,
        R: Relation<M, Related = N> + IntoAggregate<M, Related = N>,
    {
        let value = RelationValue::Sum(column.name());
        Self::aggregate(
            key,
            relation_name,
            value,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => {
                    query.with_sum(Relation::query(relation, |related| related.filter(untrashed)), column)
                }
                None => query.with_sum(relation, column),
            },
        )
        .sorted_by(move || db::expr(relation.sum(column)))
    }

    /// The average of `column` over the records that `relation` relates, under `key`.
    pub fn avg<M, N, T, R>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        column: Column<N, T>,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self
    where
        M: Model,
        N: Model,
        T: Numeric + 'static,
        R: Relation<M, Related = N> + IntoAggregate<M, Related = N>,
    {
        let value = RelationValue::Avg(column.name());
        Self::aggregate(
            key,
            relation_name,
            value,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => {
                    query.with_avg(Relation::query(relation, |related| related.filter(untrashed)), column)
                }
                None => query.with_avg(relation, column),
            },
        )
        .sorted_by(move || db::expr(relation.avg(column)))
    }

    /// The largest value of `column` over the records that `relation` relates, under `key`, with the JSON Schema of the
    /// column's type.
    pub fn max<M, N, T, R>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        column: Column<N, T>,
        described: Option<DescribedAs>,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self
    where
        M: Model,
        N: Model,
        T: Ordered + 'static,
        R: Relation<M, Related = N> + IntoAggregate<M, Related = N>,
    {
        let value = RelationValue::Max(column.name());
        let aggregate = Self::aggregate(
            key,
            relation_name,
            value,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => {
                    query.with_max(Relation::query(relation, |related| related.filter(untrashed)), column)
                }
                None => query.with_max(relation, column),
            },
        );
        Self {
            described,
            is_text: is_text::<T>(),
            ..aggregate.sorted_by(move || db::expr(relation.max(column)))
        }
    }

    /// The smallest value of `column` over the records that `relation` relates, under `key`, with the JSON Schema of the
    /// column's type.
    pub fn min<M, N, T, R>(
        key: &'static str,
        relation_name: &'static str,
        relation: R,
        column: Column<N, T>,
        described: Option<DescribedAs>,
        read: fn(&M) -> serde_json::Result<Value>,
    ) -> Self
    where
        M: Model,
        N: Model,
        T: Ordered + 'static,
        R: Relation<M, Related = N> + IntoAggregate<M, Related = N>,
    {
        let value = RelationValue::Min(column.name());
        let aggregate = Self::aggregate(
            key,
            relation_name,
            value,
            read,
            move |query, untrashed| match untrashed {
                Some(untrashed) => {
                    query.with_min(Relation::query(relation, |related| related.filter(untrashed)), column)
                }
                None => query.with_min(relation, column),
            },
        );
        Self {
            described,
            is_text: is_text::<T>(),
            ..aggregate.sorted_by(move || db::expr(relation.min(column)))
        }
    }

    fn aggregate<M: Model>(
        key: &'static str,
        relation: &'static str,
        value: RelationValue,
        read: fn(&M) -> serde_json::Result<Value>,
        load: impl Fn(Builder<M>, Option<Condition>) -> Builder<M> + Send + Sync + 'static,
    ) -> Self {
        Self {
            key,
            relation,
            value,
            column: None,
            described: None,
            only_exported: false,
            total: None,
            is_text: false,
            load: Box::new(move |query, untrashed| ModelQuery::new(load(query.downcast(), untrashed))),
            load_found: None,
            read: RecordFn::new(move |record: &M| Ok(to_wire(read(record)?))),
            related_key: None,
            is_shown: None,
        }
    }

    fn sorted_by(mut self, total: impl Fn() -> Expr + Send + Sync + 'static) -> Self {
        self.total = Some(Box::new(total));
        self
    }

    /// Of the export alone.
    #[must_use]
    pub fn only_exported(mut self) -> Self {
        self.only_exported = true;
        self
    }

    pub(crate) fn key(&self) -> &'static str {
        self.key
    }

    pub(crate) fn relation(&self) -> &'static str {
        self.relation
    }

    pub(crate) fn load(&self, query: ModelQuery, condition: Option<Condition>) -> ModelQuery {
        (self.load)(query, condition)
    }

    // Loads into `records`, which the query of `load` with `condition` read, what that query leaves.
    pub(crate) async fn load_found(&self, records: &mut Records, condition: Condition) -> laravel::Result<()> {
        match &self.load_found {
            Some(load) => load(records, condition).await,
            None => Ok(()),
        }
    }

    // Whether `record`'s related record met the condition that its relation loaded under.
    pub(crate) fn is_shown(&self, record: &ErasedRecord<'_>) -> bool {
        self.is_shown.as_ref().is_none_or(|is_shown| is_shown.call(record))
    }

    pub(crate) fn read(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.read.call(record)
    }

    pub(crate) fn relates_one(&self) -> bool {
        self.related_key.is_some()
    }

    // The value of a total of `relation`'s records that meet `untrashed`, as a sort reads it.
    pub(super) fn total(&self, relation: &RelationFact, untrashed: Option<Condition>) -> Option<Expr> {
        let total = self.total.as_ref()?;
        match untrashed {
            Some(untrashed) => relation.total(self.value, untrashed),
            None => Some(total()),
        }
    }

    // Whether the column counts, adds up or compares related records.
    pub(super) const fn is_total(&self) -> bool {
        self.total.is_some() || matches!(self.value, RelationValue::Count)
    }

    // Whether the total has no value for a record that relates none, unlike a count and a sum, which are 0.
    pub(super) const fn is_total_nullable(&self) -> bool {
        self.total.is_some() && !matches!(self.value, RelationValue::Sum(_))
    }

    pub(super) const fn is_total_text(&self) -> bool {
        self.is_text
    }

    // The key of the related record that the relation loaded into `record`, or `null`.
    pub(crate) fn related_key(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.related_key
            .as_ref()
            .map_or(Ok(Value::Null), |key| key.call(record))
    }
}

impl fmt::Debug for RelationColumn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("RelationColumn").field(&self.key).finish()
    }
}

fn is_text<T: 'static>() -> bool {
    [TypeId::of::<String>(), TypeId::of::<Option<String>>()].contains(&TypeId::of::<T>())
}

/// The columns of `table` that link to their one related record, each with the related model, whose
/// resource in the panel opens the record.
pub fn related_links(table: &TableSpec, model: &ModelFacts) -> Vec<(&'static str, ModelType)> {
    table
        .related_link_columns()
        .filter_map(|name| {
            let (shown, relation, _) = model.related_column(name)?;
            shown.relates_one().then_some((name, relation.related))
        })
        .collect()
}

/// A column or an entry that peeks at its related record, with the related model.
#[derive(Debug)]
pub struct RelatedPeek<'a> {
    pub(crate) name: &'static str,
    pub(crate) relates_one: bool,
    pub(crate) model: ModelType,
    pub(crate) peek: &'a PeekSpec,
}

/// The columns of `table` that peek at their related record.
pub fn related_peeks<'a>(table: &'a TableSpec, model: &ModelFacts) -> Vec<RelatedPeek<'a>> {
    table
        .peek_columns()
        .filter_map(|(name, peek)| {
            let (shown, relation, _) = model.related_column(name)?;
            Some(RelatedPeek {
                name,
                relates_one: shown.relates_one(),
                model: relation.related,
                peek,
            })
        })
        .collect()
}

// A relation to many records, such as tags, holds the column of each that has a value.
fn titles(related: Value, column: &str) -> Value {
    let title = |mut record: Value| record.get_mut(column).map_or(Value::Null, Value::take);
    match related {
        Value::Array(records) => records
            .into_iter()
            .map(title)
            .filter(|title| !title.is_null())
            .collect(),
        record => title(record),
    }
}

type LoadAlone<M> = Box<dyn Fn(Builder<M>, Option<Condition>) -> Builder<M> + Send + Sync>;

/// How a `#[belongs_to]` relation's column reads without its record: as a subquery of the list's own
/// query.
pub struct TitleAlone<M> {
    load: LoadAlone<M>,
    read: Box<dyn Fn(&M) -> Value + Send + Sync>,
}

impl<M> fmt::Debug for TitleAlone<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("TitleAlone").finish_non_exhaustive()
    }
}

/// A related record's column with the relation that a record's field of the type `F` holds, whose title the macro
/// reads with the traits below in scope.
pub struct RelatedTitle<M, R, F, N, T> {
    relation: R,
    field: fn(&M) -> &F,
    column: Column<N, T>,
}

impl<M, R, F, N, T> RelatedTitle<M, R, F, N, T> {
    /// The `column` of the record that `relation` relates and `field` holds.
    pub fn new(relation: R, field: fn(&M) -> &F, column: Column<N, T>) -> Self {
        Self {
            relation,
            field,
            column,
        }
    }
}

impl<M, R, F, N, T> fmt::Debug for RelatedTitle<M, R, F, N, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("RelatedTitle").field(&self.column).finish()
    }
}

/// Of a `#[belongs_to]` relation and a column whose type orders.
pub trait ReadsTitleAlone<M> {
    /// The column read without its record.
    fn alone(&self) -> Option<TitleAlone<M>>;
}

impl<M, R, N, T> ReadsTitleAlone<M> for &RelatedTitle<M, R, BelongsTo<N>, N, T>
where
    M: Model,
    R: Relation<M, Related = N> + IntoAggregate<M, Related = N> + Copy + Send + Sync + 'static,
    N: Model,
    T: Ordered + 'static,
{
    fn alone(&self) -> Option<TitleAlone<M>> {
        let (relation, field, column) = (self.relation, self.field, self.column);
        Some(TitleAlone {
            load: Box::new(move |query, shown| match shown {
                Some(shown) => query.with_max(Relation::query(relation, |related| related.filter(shown)), column),
                None => query.with_max(relation, column),
            }),
            read: Box::new(move |record| serde_json::to_value(field(record).max(column)).unwrap_or(Value::Null)),
        })
    }
}

impl<M, R, N, T> ReadsTitleAlone<M> for &RelatedTitle<M, R, BelongsTo<Option<N>>, N, T>
where
    M: Model,
    R: Relation<M, Related = N> + IntoAggregate<M, Related = N> + Copy + Send + Sync + 'static,
    N: Model,
    T: Ordered + 'static,
{
    fn alone(&self) -> Option<TitleAlone<M>> {
        let (relation, field, column) = (self.relation, self.field, self.column);
        Some(TitleAlone {
            load: Box::new(move |query, shown| match shown {
                Some(shown) => query.with_max(Relation::query(relation, |related| related.filter(shown)), column),
                None => query.with_max(relation, column),
            }),
            read: Box::new(move |record| serde_json::to_value(field(record).max(column)).unwrap_or(Value::Null)),
        })
    }
}

/// Of any other.
pub trait ReadsRelatedTitle<M> {
    /// `None`.
    fn alone(&self) -> Option<TitleAlone<M>> {
        None
    }
}

impl<M, R, F, N, T> ReadsRelatedTitle<M> for RelatedTitle<M, R, F, N, T> {}

/// Of a relation to one record: a `#[belongs_to]`, `#[has_one]`, `#[has_one_through]` or `#[morph_one]` one.
pub trait RelatesOne {
    /// `true`.
    fn relates_one(&self) -> bool {
        true
    }
}

impl<M, R, X, N, T> RelatesOne for &RelatedTitle<M, R, BelongsTo<X>, N, T> {}

impl<M, R, X, N, T> RelatesOne for &RelatedTitle<M, R, HasOne<X>, N, T> {}

impl<M, R, X, N, T> RelatesOne for &RelatedTitle<M, R, HasOneThrough<X>, N, T> {}

impl<M, R, X, N, T> RelatesOne for &RelatedTitle<M, R, MorphOne<X>, N, T> {}

/// Of a relation to several records.
pub trait RelatesSeveral {
    /// `false`.
    fn relates_one(&self) -> bool {
        false
    }
}

impl<M, R, F, N, T> RelatesSeveral for RelatedTitle<M, R, F, N, T> {}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_list_of_related_records_leaves_out_those_without_a_value() {
        let related = json!([{ "phone": "0238" }, { "phone": null }, {}]);
        assert_eq!(titles(related, "phone"), json!(["0238"]));
        assert_eq!(titles(json!({ "phone": null }), "phone"), Value::Null);
    }
}
