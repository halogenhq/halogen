//! The bridge between builders and typed model columns and relations.
//!
//! `halogen` builds without a database driver, so it can't name `laravel::model::Column` or
//! `laravel::model::Relation`. The host implements [`ModelColumn`] for its models' columns and
//! [`HasRelation`] for their relations with one [`columns!`](crate::columns) line per model. Fields
//! such as `TextInput::new(Post::title)` bound the column's value type, and relation columns such as
//! `TextColumn::count(Post::comments)` reach the related model through [`HasRelation`].

use std::any::TypeId;
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::hash::PasswordHash;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil};
use laravel::validation::Rule;
use serde_json::Value;
use sqlx::types::Json;

use crate::resource::BoxFuture;

/// A typed column of the model `M`, such as `Post::title`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of `{M}`",
    label = "expected a column of `{M}`",
    note = "a model's columns reach Halogen's builders through one `halogen::columns!(Post);` line next to the model",
    note = "a relationship's column is a column of its related model, as in `TextColumn::relationship(Post::user, User::name)`"
)]
pub trait ModelColumn<M> {
    /// The column's Rust type, for example `String` or `Option<Timestamp>`.
    type Value;

    /// The column's name, without the table.
    fn name(&self) -> &'static str;

    /// Whether the column is one of a resource's extra inputs, which no column of the model holds,
    /// such as `PostInput::notify_subscribers`: a form field validates it and hands it to the
    /// resource's hooks, and never writes it. `#[halogen::resource(.., input = PostInput)]` makes
    /// the input's keys such columns of the resource's model.
    fn is_extra_input(&self) -> bool {
        false
    }
}

/// Columns of the model `M`, which [`Table::searchable`](crate::table::Table::searchable) and
/// `halogen::testing`'s `assert_has_form_errors` take: a tuple of up to 32 columns, or an array or
/// `Vec` of one column type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of columns of `{M}`",
    label = "expected a tuple, array or `Vec` of `{M}`'s columns",
    note = "write the columns as a tuple to mix types: `(Post::title, Post::published)`",
    note = "a tuple holds up to 32 columns"
)]
pub trait IntoModelColumns<M> {
    /// The columns' names.
    fn into_names(self) -> Vec<&'static str>;
}

impl<M, C: ModelColumn<M>, const N: usize> IntoModelColumns<M> for [C; N] {
    fn into_names(self) -> Vec<&'static str> {
        self.iter().map(ModelColumn::name).collect()
    }
}

impl<M, C: ModelColumn<M>> IntoModelColumns<M> for Vec<C> {
    fn into_names(self) -> Vec<&'static str> {
        self.iter().map(ModelColumn::name).collect()
    }
}

macro_rules! tuple_columns {
    ($($c:ident),+) => {
        impl<M, $($c: ModelColumn<M>),+> IntoModelColumns<M> for ($($c,)+) {
            fn into_names(self) -> Vec<&'static str> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$($c.name()),+]
            }
        }
    };
}

crate::form::tuples!(tuple_columns);

/// Binds the typed columns and the relations of one or more models to Halogen's builders. Write it
/// next to the model:
///
/// ```ignore
/// #[model]
/// pub struct Post { /* .. */ }
///
/// halogen::columns!(Post);
/// ```
#[macro_export]
macro_rules! columns {
    ($($model:ty),+ $(,)?) => {
        $(
            impl<T: 'static> $crate::ModelColumn<$model> for ::laravel::model::Column<$model, T> {
                type Value = T;

                fn name(&self) -> &'static str {
                    ::laravel::model::Column::name(self)
                }
            }

            impl<R: ::laravel::model::Relation<$model>> $crate::HasRelation<R> for $model {
                type Related = <R as ::laravel::model::Relation<$model>>::Related;
            }

            impl $crate::macro_support::HasUniqueRule for $model {
                type Unique = ::laravel::validation::Unique;
            }

            impl<T> $crate::macro_support::HasExistsRule<$model> for ::laravel::model::Column<$model, T>
            where
                T: $crate::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>> + 'static,
            {
                type Exists = ::laravel::validation::Exists;

                fn exists_rule(self) -> ::laravel::validation::Exists {
                    <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::exists(self)
                }
            }

            impl $crate::macro_support::HasQuery for $model {
                type Query = ::laravel::db::Builder<$model>;
            }

            impl $crate::macro_support::HasKey for $model {
                type Key = <$model as ::laravel::model::Model>::Key;

                const KEY_COLUMN: &'static str = ::laravel::model::Column::name(&<$model as ::laravel::model::Model>::META.key);
            }

            impl $crate::macro_support::StoredRecords for $model {
                fn stored(
                    key: $crate::json::Value,
                ) -> $crate::macro_support::BoxFuture<'static, ::core::option::Option<$crate::json::Value>> {
                    ::std::boxed::Box::pin(async move {
                        let key: <$model as ::laravel::model::Model>::Key = $crate::json::from_value(key)?;
                        let record = <$model>::query().find(key).await?;
                        ::core::result::Result::Ok(record.map($crate::json::to_value).transpose()?)
                    })
                }

                fn stored_count() -> $crate::macro_support::BoxFuture<'static, u64> {
                    ::std::boxed::Box::pin(async move { <$model>::query().count().await })
                }
            }

            impl $crate::widgets::Aggregates for $model {
                fn model_name() -> &'static str {
                    <$model as ::laravel::model::Model>::META.name
                }

                fn table() -> &'static str {
                    <$model as ::laravel::model::Model>::META.table
                }

                fn key() -> &'static str {
                    ::laravel::model::Column::name(&<$model as ::laravel::model::Model>::META.key)
                }

                fn query() -> ::laravel::db::Builder<$model> {
                    <$model>::query()
                }

                fn within(
                    query: ::laravel::db::Builder<$model>,
                    date: &'static str,
                    from: ::laravel::time::Timestamp,
                    to: ::laravel::time::Timestamp,
                ) -> ::laravel::db::Builder<$model> {
                    let table = <$model as ::laravel::model::Model>::META.table;
                    let date = ::laravel::db::col(::std::format!("{table}.{date}"));
                    query.filter(date.clone().ge(from)).filter(date.lt(to))
                }

                fn aggregate(
                    query: ::laravel::db::Builder<$model>,
                    aggregate: $crate::widgets::Aggregate,
                ) -> $crate::macro_support::BoxFuture<'static, $crate::json::Value> {
                    use ::laravel::numeric::Decimal;
                    use $crate::widgets::{Function, Number};
                    let table = <$model as ::laravel::model::Model>::META.table;
                    let column = ::laravel::db::col(::std::format!("{table}.{}", aggregate.column));
                    // Whole numbers and decimals read as a `Decimal`, which holds the sum of `u64`s
                    // and the digits of a `DECIMAL` exactly on every driver.
                    ::std::boxed::Box::pin(async move {
                        let number = aggregate.number;
                        let value = match (aggregate.function, number) {
                            (Function::Count, _) => $crate::json::to_value(query.count().await?)?,
                            (Function::Avg, _) => $crate::json::to_value(query.avg(column).await?)?,
                            (Function::Sum, Number::Float) => $crate::json::to_value(query.sum::<f64>(column).await?)?,
                            (Function::Min, Number::Float) => $crate::json::to_value(query.min::<f64>(column).await?)?,
                            (Function::Max, Number::Float) => $crate::json::to_value(query.max::<f64>(column).await?)?,
                            (Function::Sum, _) => number.to_json(query.sum::<Decimal>(column).await?),
                            (Function::Min, _) => number.to_json(query.min::<Decimal>(column).await?),
                            (Function::Max, _) => number.to_json(query.max::<Decimal>(column).await?),
                        };
                        ::core::result::Result::Ok(value)
                    })
                }

                fn trend(
                    query: ::laravel::db::Builder<$model>,
                    aggregate: $crate::widgets::Aggregate,
                    date: &'static str,
                    interval: $crate::widgets::Interval,
                    from: ::laravel::time::Timestamp,
                    to: ::laravel::time::Timestamp,
                ) -> $crate::macro_support::BoxFuture<'static, ::std::vec::Vec<$crate::widgets::TrendRow>> {
                    use ::laravel::db::{Builder, Decode, Driver, Expr, col};
                    use ::laravel::numeric::Decimal;
                    use ::laravel::time::civil::Date;
                    use $crate::widgets::{Function, Interval, Number, TrendRow};

                    // The hour or the minute of `date`, the column `column` of `table`, as an
                    // integer: `Expr` reads a date's calendar parts alone, so the driver's own
                    // function reads a time's.
                    fn part(driver: Driver, table: &str, column: &str, part: &str) -> Expr {
                        use ::laravel::db::sqlx::AssertSqlSafe;
                        let sql = match driver {
                            Driver::Postgres => ::std::format!("extract({part} from \"{table}\".\"{column}\")::integer"),
                            Driver::MySql | Driver::MariaDb => ::std::format!("{part}(`{table}`.`{column}`)"),
                            Driver::Sqlite => {
                                let format = if part == "hour" { "%H" } else { "%M" };
                                ::std::format!("cast(strftime('{format}', \"{table}\".\"{column}\") as integer)")
                            }
                        };
                        ::laravel::db::expr(::laravel::db::raw!(AssertSqlSafe(sql)))
                    }

                    // Each bucket by its first moment: the calendar date, its hour and minute, or its
                    // year and month, which `Expr::date`, `year` and `month` read alike on every
                    // driver.
                    async fn buckets<T: Decode + ::core::marker::Send + 'static>(
                        query: Builder,
                        interval: Interval,
                        time: [Expr; 2],
                        date: Expr,
                        value: Expr,
                        count: Expr,
                        number: fn(T) -> f64,
                    ) -> ::laravel::Result<::std::vec::Vec<TrendRow>> {
                        type Rows<K, T> = ::std::vec::Vec<(K, ::core::option::Option<T>, ::core::option::Option<i64>)>;
                        let (value, count) = (value.alias("aggregate"), count.alias("rows"));
                        let [hour, minute] = time;
                        let rows: ::std::vec::Vec<(::laravel::time::civil::DateTime, ::core::option::Option<T>, ::core::option::Option<i64>)> = match interval {
                            Interval::Minute => {
                                let day = date.date();
                                let rows: ::std::vec::Vec<(Date, i64, i64, ::core::option::Option<T>, ::core::option::Option<i64>)> = query
                                    .select((day.clone().alias("bucket"), hour.clone().alias("hour"), minute.clone().alias("minute"), value, count))
                                    .group_by([day, hour, minute])
                                    .get()
                                    .await?;
                                rows.into_iter()
                                    .map(|(day, hour, minute, value, count)| {
                                        ::core::result::Result::Ok((day.at(hour.try_into()?, minute.try_into()?, 0, 0), value, count))
                                    })
                                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?
                            }
                            Interval::Hour => {
                                let day = date.date();
                                let rows: ::std::vec::Vec<(Date, i64, ::core::option::Option<T>, ::core::option::Option<i64>)> = query
                                    .select((day.clone().alias("bucket"), hour.clone().alias("hour"), value, count))
                                    .group_by([day, hour])
                                    .get()
                                    .await?;
                                rows.into_iter()
                                    .map(|(day, hour, value, count)| ::core::result::Result::Ok((day.at(hour.try_into()?, 0, 0, 0), value, count)))
                                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?
                            }
                            Interval::Day | Interval::Week => {
                                let day = date.date();
                                let rows: Rows<Date, T> =
                                    query.select((day.clone().alias("bucket"), value, count)).group_by([day]).get().await?;
                                rows.into_iter().map(|(day, value, count)| (day.at(0, 0, 0, 0), value, count)).collect()
                            }
                            Interval::Month => {
                                let (year, month) = (date.clone().year(), date.month());
                                let rows: ::std::vec::Vec<(i64, i64, ::core::option::Option<T>, ::core::option::Option<i64>)> = query
                                    .select((year.clone().alias("year"), month.clone().alias("month"), value, count))
                                    .group_by([year, month])
                                    .get()
                                    .await?;
                                rows.into_iter()
                                    .map(|(year, month, value, count)| {
                                        let day = Date::new(year.try_into()?, month.try_into()?, 1)?;
                                        ::core::result::Result::Ok((day.at(0, 0, 0, 0), value, count))
                                    })
                                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?
                            }
                            Interval::Year => {
                                let year = date.year();
                                let rows: Rows<i64, T> =
                                    query.select((year.clone().alias("year"), value, count)).group_by([year]).get().await?;
                                rows.into_iter()
                                    .map(|(year, value, count)| {
                                        ::core::result::Result::Ok((Date::new(year.try_into()?, 1, 1)?.at(0, 0, 0, 0), value, count))
                                    })
                                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?
                            }
                        };
                        ::core::result::Result::Ok(
                            rows.into_iter()
                                .map(|(start, value, count)| TrendRow {
                                    start,
                                    value: value.map_or(0.0, number),
                                    count: count.unwrap_or_default() as f64,
                                })
                                .collect(),
                        )
                    }

                    let meta = <$model as ::laravel::model::Model>::META;
                    let (table, connection) = (meta.table, meta.connection);
                    let date_column = date;
                    let date = col(::std::format!("{table}.{date}"));
                    let column = col(::std::format!("{table}.{}", aggregate.column));
                    let (value, count) = match aggregate.function {
                        Function::Count => (col("*").count(), col("*").count()),
                        Function::Sum => (column.clone().sum(), column.count()),
                        Function::Avg => (column.clone().avg(), column.count()),
                        Function::Min => (column.clone().min(), column.count()),
                        Function::Max => (column.clone().max(), column.count()),
                    };
                    ::std::boxed::Box::pin(async move {
                        let driver = match connection {
                            ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
                            ::core::option::Option::None => ::laravel::db::default_connection()?,
                        }
                        .driver();
                        let time = [part(driver, table, date_column, "hour"), part(driver, table, date_column, "minute")];
                        // From the first bucket's start up to, and without, the end of the last, in UTC
                        // as Laravel stores times and its connections compare them, so that an index on
                        // the column finds the rows: the functions read only the buckets.
                        let query = query
                            .unordered()
                            .filter(date.clone().ge(from))
                            .filter(date.clone().lt(to))
                            .select_column(date.clone());
                        match aggregate.number {
                            Number::Float => buckets::<f64>(query, interval, time, date, value, count, |value| value).await,
                            Number::Integer | Number::Decimal => {
                                let number = |value: Decimal| value.to_f64().unwrap_or_default();
                                buckets::<Decimal>(query, interval, time, date, value, count, number).await
                            }
                        }
                    })
                }

                fn partition(
                    query: ::laravel::db::Builder<$model>,
                    aggregate: $crate::widgets::Aggregate,
                    column: &'static str,
                    labels: $crate::widgets::PartitionLabels,
                ) -> $crate::macro_support::BoxFuture<'static, ::std::vec::Vec<(::std::string::String, f64)>> {
                    use ::laravel::db::{Builder, Decode, Expr, col};
                    use ::laravel::numeric::Decimal;
                    use $crate::widgets::{Function, Number};

                    async fn groups<T: Decode + ::core::marker::Send + 'static>(
                        query: Builder,
                        label: Expr,
                        value: Expr,
                        number: fn(T) -> f64,
                    ) -> ::laravel::Result<::std::vec::Vec<(::std::string::String, f64)>> {
                        let rows: ::std::vec::Vec<(::core::option::Option<::std::string::String>, ::core::option::Option<T>)> =
                            query.select((label.alias("label"), value.alias("aggregate"))).get().await?;
                        ::core::result::Result::Ok(
                            rows.into_iter()
                                .map(|(label, value)| (label.unwrap_or_default(), value.map_or(0.0, number)))
                                .collect(),
                        )
                    }

                    let table = <$model as ::laravel::model::Model>::META.table;
                    let key = col(::std::format!("{table}.{column}"));
                    let label = col(::std::format!("{}.{}", labels.table, labels.column));
                    let related = col(::std::format!("{}.{}", labels.table, labels.key));
                    let target = col(::std::format!("{table}.{}", aggregate.column));
                    let value = match aggregate.function {
                        Function::Count => col("*").count(),
                        Function::Sum => target.sum(),
                        Function::Avg => target.avg(),
                        Function::Min => target.min(),
                        Function::Max => target.max(),
                    };
                    ::std::boxed::Box::pin(async move {
                        let query = query
                            .unordered()
                            .select_column(key.clone())
                            .join(labels.table, related.eq(key.clone()))
                            .group_by([key, label.clone()])
                            .order_by(label.clone().asc());
                        match aggregate.number {
                            Number::Float => groups::<f64>(query, label, value, |value| value).await,
                            Number::Integer | Number::Decimal => {
                                let number = |value: Decimal| value.to_f64().unwrap_or_default();
                                groups::<Decimal>(query, label, value, number).await
                            }
                        }
                    })
                }
            }
        )+
    };
}

/// A relation of the model `Self`, such as `Post::comments` for `Post`, where `R` is the type of the
/// relation method. [`columns!`](crate::columns) implements it for every relation of the model.
///
/// The bridge is on the model rather than on the relation: the orphan rule rejects
/// `impl<R: Relation<Post>> HasRelation<Post> for R` in the host (E0210), because the uncovered `R`
/// would come before the local `Post`.
///
/// Builders also bound `R: Fn(&M) -> Q`. `Table::columns` takes an `impl IntoColumns<M>`, so the
/// table's `M` is still unknown when a column's constructor is checked. The `Fn` bound infers `M`
/// from the relation method's signature, so that `Related` is known before the related model's
/// column is checked against it, and a column of the wrong model is an error at that column.
pub trait HasRelation<R> {
    /// The related model: `<R as laravel::model::Relation<Self>>::Related`.
    type Related: 'static;
}

/// A model whose columns' `unique` rule is laravel-rust's `Unique` builder, which a field's
/// `unique_where` takes. `halogen` can't name it, as it builds without a database driver, so
/// [`columns!`](crate::columns) names it for each model.
pub trait HasUniqueRule {
    /// `laravel::validation::Unique`.
    type Unique: 'static;
}

/// A column of the model `M` whose `exists` rule is laravel-rust's `Exists` builder, which a field's
/// `exists_in` and `exists_in_where` take. `halogen` can't name it, as it builds without a database driver, so
/// [`columns!`](crate::columns) names it for each model's columns.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column that Halogen's `exists_in` can look a value up in",
    label = "a column of a model with a `halogen::columns!` line, such as `Category::id`",
    note = "a model's columns reach Halogen's builders through one `halogen::columns!(Category);` line next to the model"
)]
pub trait HasExistsRule<M> {
    /// `laravel::validation::Exists`.
    type Exists: Into<laravel::validation::Rule> + 'static;

    /// The column's `exists` rule.
    fn exists_rule(self) -> Self::Exists;
}

/// A model whose records' key is a `Key`, such as `i64`, which a relationship select's foreign key
/// holds. `halogen` can't name `laravel::model::Model::Key`, as it builds without a database driver,
/// so [`columns!`](crate::columns) names it for each model, and only it: a resource checks that
/// its model has the line with this trait.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no `halogen::columns!` line, so Halogen's builders can't reach its columns",
    label = "this model needs `halogen::columns!({Self});`",
    note = "a model's columns and relations reach Halogen's builders through one `halogen::columns!(Post);` line next \
            to the model"
)]
pub trait HasKey: 'static {
    /// `<Self as laravel::model::Model>::Key`.
    type Key;

    /// The name of the key's column, such as `id`, under which a record's JSON holds its key.
    const KEY_COLUMN: &'static str;
}

/// A model whose records a test reads as they are stored, past every query scope and tenant:
/// [`assert_tenant_isolation`](crate::testing::assert_tenant_isolation) checks with it that the
/// requests under another tenant wrote nothing. [`columns!`](crate::columns) implements it for each
/// model.
pub trait StoredRecords: HasKey {
    /// The record whose primary key is `key`, as it serializes, or none when no record has it.
    fn stored(key: Value) -> BoxFuture<'static, Option<Value>>;

    /// How many records the model's table holds.
    fn stored_count() -> BoxFuture<'static, u64>;
}

/// A column's value that holds a key of type `K`, or with an `Option`, may hold none: the foreign key
/// of a relationship select, such as `Post::user_id` for `User::name`.
#[diagnostic::on_unimplemented(
    message = "a `{Self}` column can't hold the related model's key, a `{K}`",
    label = "expected the foreign key column that holds the related record's key",
    note = "a relationship select writes the related record's key, as `Select::relationship(Post::user_id, User::name)` does"
)]
pub trait KeyOf<K> {}

impl<K> KeyOf<K> for K {}

impl<K> KeyOf<K> for Option<K> {}

/// A model whose queries are laravel-rust's `Builder<Self>`, which a relationship select's
/// [`modify_query`](crate::form::Select::modify_query) takes. `halogen` can't name it, as it builds
/// without a database driver, so [`columns!`](crate::columns) names it for each model.
pub trait HasQuery: 'static {
    /// `laravel::db::Builder<Self>`.
    type Query: Send + 'static;
}

/// What a relation column shows of the records that its relation relates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationValue {
    /// The value of the related record's column with this name.
    Column(&'static str),
    /// How many related records there are.
    Count,
    /// Whether there is any.
    Exists,
    /// The sum of their column with this name.
    Sum(&'static str),
    /// The average of their column with this name.
    Avg(&'static str),
}

/// The name of a relation column, such as `user__name` for
/// `TextColumn::relationship(Post::user, User::name)` or `comments_count` for
/// `TextColumn::count(Post::comments)`.
///
/// No public laravel-rust item gives a relation's name, so `#[halogen::resource]` reads it from the
/// relation's path in `table()`, and builds the resource's table with
/// [`Table::with_relation_keys`](crate::table::Table::with_relation_keys).
#[derive(Debug, Clone, Copy)]
pub struct RelationKey {
    source: RelationSource,
    key: &'static str,
}

impl RelationKey {
    /// Names `key` the column that shows `value` of `relation`, a relation method such as
    /// `Post::user`.
    pub fn new<R: 'static>(_relation: R, value: RelationValue, key: &'static str) -> Self {
        Self {
            source: RelationSource::of::<R>(value),
            key,
        }
    }
}

/// The relation and the value that a relation column shows. Each relation method has a type of its
/// own, whose `TypeId` tells the relation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RelationSource {
    relation: TypeId,
    value: RelationValue,
}

impl RelationSource {
    pub(crate) fn of<R: 'static>(value: RelationValue) -> Self {
        Self {
            relation: TypeId::of::<R>(),
            value,
        }
    }

    pub(crate) fn value(&self) -> RelationValue {
        self.value
    }

    /// The name that `keys` give the column of this source.
    pub(crate) fn key(&self, keys: &[RelationKey]) -> Option<&'static str> {
        keys.iter().find(|key| key.source == *self).map(|key| key.key)
    }
}

/// A column type that `TextInput` can edit: text, a password hash, a number, a `Decimal` or an IP
/// address, or an `Option` of one but a password hash. The trait is sealed: Halogen knows how each
/// one is typed, checked and written.
#[diagnostic::on_unimplemented(
    message = "a text input can't edit a column of type `{Self}`",
    label = "this column isn't text, a number or an IP address",
    note = "`TextInput` takes a `String`, `PasswordHash`, integer, `f32`, `f64`, `Decimal` or `IpAddr` column, or an `Option` of one but a `PasswordHash`; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait TextInputValue: sealed::Sealed {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;

    /// Whether the column holds a number, which the input asks for as one.
    const NUMBER: bool;

    /// Whether the column holds whole numbers only.
    const INTEGER: bool;

    /// Whether the column holds a password hash, which the input masks and never fills.
    const PASSWORD: bool;

    /// Whether the column holds a `Decimal`, which the input asks for as text that reads as a
    /// number, so that its digits reach the server exactly.
    const DECIMAL: bool = false;

    /// The rule that the column's IP address needs, `ip`, `ipv4` or `ipv6`, which the input then
    /// requires, or `None` for a column of another type.
    const IP: Option<Rule> = None;
}

mod sealed {
    pub trait Sealed {}
}

macro_rules! text_input_value {
    ($($ty:ty => $nullable:literal, $number:literal, $integer:literal, $password:literal;)*) => {
        $(
            impl sealed::Sealed for $ty {}

            impl TextInputValue for $ty {
                const NULLABLE: bool = $nullable;
                const NUMBER: bool = $number;
                const INTEGER: bool = $integer;
                const PASSWORD: bool = $password;
            }
        )*
    };
}

text_input_value! {
    String => false, false, false, false;
    Option<String> => true, false, false, false;
    PasswordHash => false, false, false, true;
    f32 => false, true, false, false;
    f64 => false, true, false, false;
    Option<f32> => true, true, false, false;
    Option<f64> => true, true, false, false;
}

macro_rules! integer_text_input_value {
    ($($ty:ty),*) => {
        text_input_value! {
            $(
                $ty => false, true, true, false;
                Option<$ty> => true, true, true, false;
            )*
        }
    };
}

integer_text_input_value!(i8, i16, i32, i64, u8, u16, u32, u64, usize);

/// Text input values that read as text of their own: a `Decimal`'s digits, or an IP address.
macro_rules! typed_text_input_value {
    ($($ty:ty => $kind:ident: $kind_ty:ty = $value:expr;)*) => {
        $(
            impl sealed::Sealed for $ty {}

            impl TextInputValue for $ty {
                const NULLABLE: bool = false;
                const NUMBER: bool = false;
                const INTEGER: bool = false;
                const PASSWORD: bool = false;
                const $kind: $kind_ty = $value;
            }

            impl sealed::Sealed for Option<$ty> {}

            impl TextInputValue for Option<$ty> {
                const NULLABLE: bool = true;
                const NUMBER: bool = false;
                const INTEGER: bool = false;
                const PASSWORD: bool = false;
                const $kind: $kind_ty = $value;
            }
        )*
    };
}

typed_text_input_value! {
    Decimal => DECIMAL: bool = true;
    IpAddr => IP: Option<Rule> = Some(Rule::ip());
    Ipv4Addr => IP: Option<Rule> = Some(Rule::ipv4());
    Ipv6Addr => IP: Option<Rule> = Some(Rule::ipv6());
}

/// A column type that text fields can edit, and that text modifiers such as `max_length` and
/// `email` apply to. A `PasswordHash` is edited as a password: the form sends the plaintext, and the
/// model's setter hashes it.
#[diagnostic::on_unimplemented(
    message = "a text field can't edit a column of type `{Self}`",
    label = "this column isn't text",
    note = "text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait Text {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;
}

impl Text for String {
    const NULLABLE: bool = false;
}

impl Text for Option<String> {
    const NULLABLE: bool = true;
}

impl Text for PasswordHash {
    const NULLABLE: bool = false;
}

/// A column type that a search can look in: a table's searchable column, or the title of a
/// relationship select. The search matches with `LIKE`, which a database only runs on text.
#[diagnostic::on_unimplemented(
    message = "a search can't look in a column of type `{Self}`",
    label = "this column isn't text",
    note = "search matches text with `LIKE`, so only `String` and `Option<String>` columns are searchable"
)]
pub trait Searchable {}

impl Searchable for String {}
impl Searchable for Option<String> {}

/// A column type that `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and
/// `IconColumn::boolean` can show.
#[diagnostic::on_unimplemented(
    message = "a boolean component can't show a column of type `{Self}`",
    label = "this column isn't `bool`",
    note = "`Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column"
)]
pub trait Boolean {}

impl Boolean for bool {}

/// A column type that `DateTimePicker` and `TextColumn::date_time` can show: an instant, a calendar
/// date, or a date and a time of day.
#[diagnostic::on_unimplemented(
    message = "a date component can't show a column of type `{Self}`",
    label = "this column isn't a `Timestamp`, a `Date` or a `DateTime`",
    note = "date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one"
)]
pub trait DateTime {
    /// Whether the column takes `null`.
    const NULLABLE: bool;

    /// Whether the column holds a calendar date, which has no time of day and no time zone.
    const WITHOUT_TIME: bool;

    /// Whether the column holds a wall time, a date and a time of day that no time zone shifts.
    const WITHOUT_TIMEZONE: bool;
}

impl DateTime for Timestamp {
    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = false;
    const WITHOUT_TIMEZONE: bool = false;
}

impl DateTime for civil::Date {
    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = true;
    const WITHOUT_TIMEZONE: bool = true;
}

impl DateTime for civil::DateTime {
    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = false;
    const WITHOUT_TIMEZONE: bool = true;
}

impl<T: DateTime> DateTime for Option<T> {
    const NULLABLE: bool = true;
    const WITHOUT_TIME: bool = T::WITHOUT_TIME;
    const WITHOUT_TIMEZONE: bool = T::WITHOUT_TIMEZONE;
}

/// A column type that `TimePicker` can edit: a time of day, without a date or a time zone.
#[diagnostic::on_unimplemented(
    message = "a time picker can't edit a column of type `{Self}`",
    label = "this column isn't a `civil::Time`",
    note = "`TimePicker` takes a `civil::Time` or `Option<civil::Time>` column; use `DateTimePicker` for `Timestamp` and `civil::Date`"
)]
pub trait Time {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;
}

impl Time for civil::Time {
    const NULLABLE: bool = false;
}

impl Time for Option<civil::Time> {
    const NULLABLE: bool = true;
}

/// A column type that holds a list of text, such as `Json<Vec<String>>`, which `TagsInput::new`
/// writes a tag per item into.
#[diagnostic::on_unimplemented(
    message = "a tags input can't write a column of type `{Self}`",
    label = "this column isn't a list of text",
    note = "`TagsInput::new` takes a `Json<Vec<String>>` or `Vec<String>` column, or an `Option` of one; on a text column, `TagsInput::separated(column, \",\")` joins the tags"
)]
pub trait TextList {}

impl TextList for Json<Vec<String>> {}
impl TextList for Vec<String> {}
impl<T: TextList> TextList for Option<T> {}

/// A column type that holds text by key in a JSON object, which `KeyValue` edits a row per key of.
#[diagnostic::on_unimplemented(
    message = "a key-value field can't edit a column of type `{Self}`",
    label = "this column isn't a JSON object of text",
    note = "`KeyValue` takes a `Json<BTreeMap<String, String>>` column, or an `Option` of one"
)]
pub trait TextMap {
    /// Whether the column takes `null`.
    const NULLABLE: bool;
}

impl TextMap for Json<BTreeMap<String, String>> {
    const NULLABLE: bool = false;
}

impl TextMap for Option<Json<BTreeMap<String, String>>> {
    const NULLABLE: bool = true;
}

/// A number column, an integer, a float or a `Decimal`, or an `Option` of one, which number
/// modifiers such as `TextInput::min_value` and a query builder's `NumberConstraint` apply to.
#[diagnostic::on_unimplemented(
    message = "a number modifier or constraint can't apply to a column of type `{Self}`",
    label = "this column isn't a number",
    note = "`min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number"
)]
pub trait Numeric {
    /// The type that bounds are written in: the column's number type, without its `Option`, or `f64`
    /// for a `Decimal`, whose bounds compare by the text the float prints, so that `0.01` is exactly
    /// one hundredth.
    type Number: Copy + Into<laravel::validation::Number> + Into<serde_json::Value> + 'static;
}

macro_rules! numeric {
    ($($ty:ty),*) => {
        $(impl Numeric for $ty {
            type Number = $ty;
        })*
    };
}

numeric!(i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64);

impl Numeric for Decimal {
    type Number = f64;
}

impl<T: Numeric> Numeric for Option<T> {
    type Number = T::Number;
}

/// A column type that holds a file's path or URL, a JSON array of them, or an `Option` of either:
/// what `FileUpload` writes and `ImageColumn` shows.
#[diagnostic::on_unimplemented(
    message = "a file component can't take a column of type `{Self}`",
    label = "this column doesn't hold file paths",
    note = "`FileUpload` and `ImageColumn` take a `String` or `Json<Vec<String>>` column of paths or URLs, or an `Option` of one"
)]
pub trait FilePath {}

/// A column type that holds the names that a file field's files had on the user's computer, which
/// `FileUpload::store_file_names_in` writes: the name of one file in an `Option<String>`, or the
/// names of a list's files by path in a JSON object.
#[diagnostic::on_unimplemented(
    message = "`store_file_names_in` can't write the file names into a column of type `{Self}`",
    label = "this column holds neither a file's name nor the names of a list's files",
    note = "take an `Option<String>` column for one file, or a `Json<BTreeMap<String, String>>` column, by path, for a list"
)]
pub trait FileNames {
    /// Whether the column holds the names of a list's files.
    const LIST: bool;
}

impl FileNames for Option<String> {
    const LIST: bool = false;
}
impl FileNames for Json<BTreeMap<String, String>> {
    const LIST: bool = true;
}
impl FileNames for Option<Json<BTreeMap<String, String>>> {
    const LIST: bool = true;
}

impl FilePath for String {}
impl FilePath for Option<String> {}
impl FilePath for Json<Vec<String>> {}
impl FilePath for Option<Json<Vec<String>>> {}

/// A column type that `RichEditor` can write: HTML in a text column, or TipTap's JSON document in a
/// `Json<Value>` column, or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a rich editor can't write a column of type `{Self}`",
    label = "this column holds neither HTML nor a JSON document",
    note = "`RichEditor` takes a `String` column, which it writes HTML into, or a `Json<serde_json::Value>` column, which it writes TipTap's JSON document into, or an `Option` of one"
)]
pub trait RichContent {
    /// Whether the column takes `null`, which an empty editor then writes.
    const NULLABLE: bool;

    /// Whether the column holds TipTap's JSON document rather than HTML.
    const JSON: bool;
}

impl RichContent for String {
    const NULLABLE: bool = false;
    const JSON: bool = false;
}

impl RichContent for Option<String> {
    const NULLABLE: bool = true;
    const JSON: bool = false;
}

impl RichContent for Json<serde_json::Value> {
    const NULLABLE: bool = false;
    const JSON: bool = true;
}

impl RichContent for Option<Json<serde_json::Value>> {
    const NULLABLE: bool = true;
    const JSON: bool = true;
}

/// A column type that `TernaryFilter` can split three ways: a `bool` or `Option<bool>` on its value,
/// or any other nullable column, whose "true" means "not null".
#[diagnostic::on_unimplemented(
    message = "a ternary filter can't split a column of type `{Self}`",
    label = "this column is neither `bool` nor an `Option`",
    note = "`TernaryFilter` takes a `bool` column, or an `Option<_>` column to filter on null"
)]
pub trait Ternary {
    /// Whether "true" means "not null" rather than the value `true`.
    fn should_check_null() -> bool;
}

impl Ternary for bool {
    fn should_check_null() -> bool {
        false
    }
}

impl<T: 'static> Ternary for Option<T> {
    // A nullable `bool` is split on its value, so that "false" finds `false` rather than null.
    // Without specialization, `TypeId` is what tells it apart from other `Option`s.
    fn should_check_null() -> bool {
        TypeId::of::<T>() != TypeId::of::<bool>()
    }
}

/// A column type that `Slider` can write: a number, or a pair of them in a JSON array, a low end
/// and a high end, or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a slider can't write a column of type `{Self}`",
    label = "this column is neither a number nor a pair of numbers",
    note = "`Slider` takes an integer, `f32`, `f64` or `Decimal` column, a `Json<[T; 2]>` of one for a range, or an `Option` of either"
)]
pub trait SliderValue {
    /// The type that the bounds and the step are written in, as [`Numeric::Number`].
    type Number: Copy + Into<laravel::validation::Number> + Into<serde_json::Value> + 'static;

    /// Whether the column takes `null`.
    const NULLABLE: bool;

    /// Whether the column holds a pair, a low end and a high end.
    const RANGE: bool;
}

macro_rules! slider_value {
    ($($ty:ty),*) => {
        $(
            impl SliderValue for $ty {
                type Number = <$ty as Numeric>::Number;
                const NULLABLE: bool = false;
                const RANGE: bool = false;
            }

            impl SliderValue for Option<$ty> {
                type Number = <$ty as Numeric>::Number;
                const NULLABLE: bool = true;
                const RANGE: bool = false;
            }

            impl SliderValue for Json<[$ty; 2]> {
                type Number = <$ty as Numeric>::Number;
                const NULLABLE: bool = false;
                const RANGE: bool = true;
            }

            impl SliderValue for Option<Json<[$ty; 2]>> {
                type Number = <$ty as Numeric>::Number;
                const NULLABLE: bool = true;
                const RANGE: bool = true;
            }
        )*
    };
}

slider_value!(i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, Decimal);

/// A column type that `CodeEditor` can write: the code as text, or JSON in a `Json<Value>` column,
/// or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a code editor can't write a column of type `{Self}`",
    label = "this column holds neither text nor JSON",
    note = "`CodeEditor` takes a `String` column, which it writes the code into as written, or a `Json<serde_json::Value>` column, which it parses JSON into, or an `Option` of one"
)]
pub trait Code {
    /// Whether the column takes `null`, which an empty editor then writes.
    const NULLABLE: bool;

    /// Whether the column holds JSON, which the server parses the code into.
    const JSON: bool;
}

impl Code for String {
    const NULLABLE: bool = false;
    const JSON: bool = false;
}

impl Code for Option<String> {
    const NULLABLE: bool = true;
    const JSON: bool = false;
}

impl Code for Json<serde_json::Value> {
    const NULLABLE: bool = false;
    const JSON: bool = true;
}

impl Code for Option<Json<serde_json::Value>> {
    const NULLABLE: bool = true;
    const JSON: bool = true;
}

/// "created_at" becomes "Created at", and "user__name" "User name", as Filament derives labels.
pub(crate) fn label_for(name: &str) -> String {
    let words = name
        .split('_')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Stand-in models for unit tests, since `halogen` can't use `#[model]`: a `Post` with its `user`
/// and its `comments`.
#[cfg(test)]
pub(crate) mod fixtures {
    use std::collections::BTreeMap;
    use std::marker::PhantomData;
    use std::net::IpAddr;

    use laravel::hash::PasswordHash;
    use laravel::numeric::Decimal;
    use laravel::time::{Timestamp, civil};
    use sqlx::types::Json;

    use super::{HasExistsRule, HasKey, HasQuery, HasRelation, HasUniqueRule, ModelColumn};

    pub struct Post;

    pub struct User;

    #[derive(serde::Serialize)]
    pub struct Comment;

    pub struct Tag;

    pub struct Column<T, M = Post>(&'static str, PhantomData<fn() -> (T, M)>);

    impl<T, M> ModelColumn<M> for Column<T, M> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    /// The `unique` rule that a test's `unique_where` changes: its conditions, as text.
    impl HasUniqueRule for Post {
        type Unique = String;
    }

    /// The `exists` rule of a post's id, which a test's `exists_in` takes: the ids 1 and 2, in
    /// place of the database's lookup.
    impl HasExistsRule<Post> for Column<i64> {
        type Exists = laravel::validation::Rule;

        fn exists_rule(self) -> Self::Exists {
            laravel::validation::Rule::one_of(["1", "2"])
        }
    }

    /// What a relation method returns, as laravel-rust's `Builder<N>` does.
    pub struct Query<N>(PhantomData<N>);

    impl<R: Fn(&Post) -> Query<N>, N: 'static> HasRelation<R> for Post {
        type Related = N;
    }

    impl Post {
        pub fn user(&self) -> Query<User> {
            Query(PhantomData)
        }

        pub fn comments(&self) -> Query<Comment> {
            Query(PhantomData)
        }

        pub fn tags(&self) -> Query<Tag> {
            Query(PhantomData)
        }
    }

    impl User {
        pub const NAME: Column<String, User> = Column("name", PhantomData);
        pub const EMAIL: Column<String, User> = Column("email", PhantomData);
    }

    /// A query of the users, as the conditions that narrow it.
    impl HasQuery for User {
        type Query = Vec<String>;
    }

    impl HasQuery for Post {
        type Query = Vec<String>;
    }

    impl HasKey for User {
        type Key = i64;

        const KEY_COLUMN: &'static str = "id";
    }

    impl HasKey for Post {
        type Key = i64;

        const KEY_COLUMN: &'static str = "id";
    }

    impl Tag {
        pub const NAME: Column<String, Tag> = Column("name", PhantomData);
    }

    impl Comment {
        pub const VOTES: Column<i32, Comment> = Column("votes", PhantomData);
        pub const RATING: Column<Option<f64>, Comment> = Column("rating", PhantomData);
        pub const PIN: Column<String, Comment> = Column("pin", PhantomData);
    }

    impl Post {
        pub const ID: Column<i64> = Column("id", PhantomData);
        pub const TITLE: Column<String> = Column("title", PhantomData);
        pub const VIEWS: Column<i32> = Column("views", PhantomData);
        pub const RATING: Column<Option<f64>> = Column("rating", PhantomData);
        pub const BODY: Column<Option<String>> = Column("body", PhantomData);
        pub const SECRET: Column<PasswordHash> = Column("secret", PhantomData);
        pub const PUBLISHED: Column<bool> = Column("published", PhantomData);
        pub const FEATURED: Column<Option<bool>> = Column("featured", PhantomData);
        pub const PUBLISHED_AT: Column<Option<Timestamp>> = Column("published_at", PhantomData);
        pub const CREATED_AT: Column<Timestamp> = Column("created_at", PhantomData);
        pub const EXPIRES_ON: Column<Option<civil::Date>> = Column("expires_on", PhantomData);
        pub const TAGS: Column<Json<Vec<String>>> = Column("tags", PhantomData);
        pub const STARTS_AT: Column<civil::Time> = Column("starts_at", PhantomData);
        pub const ENDS_AT: Column<Option<civil::Time>> = Column("ends_at", PhantomData);
        pub const DETAILS: Column<Json<BTreeMap<String, String>>> = Column("details", PhantomData);
        pub const CONTENT: Column<Option<Json<serde_json::Value>>> = Column("content", PhantomData);
        pub const REMIND_AT: Column<Option<civil::DateTime>> = Column("remind_at", PhantomData);
        pub const PRICE: Column<Decimal> = Column("price", PhantomData);
        pub const SHARES: Column<u64> = Column("shares", PhantomData);
        pub const IP_ADDRESS: Column<Option<IpAddr>> = Column("ip_address", PhantomData);
        pub const PRICES: Column<Json<[f64; 2]>> = Column("prices", PhantomData);
        pub const PUBLISHED_UNTIL: Column<Option<Timestamp>> = Column("published_until", PhantomData);
        pub const SCHEMA: Column<Json<serde_json::Value>> = Column("schema", PhantomData);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_come_from_column_names() {
        assert_eq!(label_for("created_at"), "Created at");
        assert_eq!(label_for("email"), "Email");
        assert_eq!(label_for("user__name"), "User name");
        assert_eq!(label_for(""), "");
    }
}
