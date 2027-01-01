use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::db::{Json, col};
use laravel::hash::PasswordHash;
use laravel::model::{Column, CreateBuilder, Model, Morph, MorphType, Relation};
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::{Timestamp, civil};
use laravel::validation::{DatabaseRules, Exists, Rule, Unique};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::form::{Secret, relation_name};
use crate::resource::BoxFuture;
use crate::tenancy::ownership::owner_of;

// The types that a builder's setters check, which its value doesn't hold.
pub(crate) type Marker<T> = PhantomData<fn() -> T>;

/// A typed column of the model `M`, such as `Post::title`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of `{M}`",
    label = "expected a column of `{M}`",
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

// A join row's columns are `Column`s too, which a manager's `join_row_form` names.
impl<M: 'static, T: 'static> ModelColumn<M> for Column<M, T> {
    type Value = T;

    fn name(&self) -> &'static str {
        Column::name(self)
    }
}

/// Columns of the model `M`, which `halogen::testing`'s `assert_has_form_errors` and a field's
/// `derive_from_template` take: a tuple of up to 32 columns, or an array or `Vec` of one column
/// type.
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

impl<M> IntoModelColumns<M> for () {
    fn into_names(self) -> Vec<&'static str> {
        Vec::new()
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

/// A relation of the model `Self`, such as `Post::comments` for `Post`, where `R` is the type of the
/// relation method.
///
/// Builders also bound `R: Fn(&M) -> Q`. `Table::columns` takes an `impl IntoColumns<M>`, so the
/// table's `M` is still unknown when a column's constructor is checked. The `Fn` bound infers `M`
/// from the relation method's signature, so that `Related` is known before the related model's
/// column is checked against it, and a column of the wrong model is an error at that column.
pub trait HasRelation<R> {
    /// The related model: `<R as laravel::model::Relation<Self>>::Related`.
    type Related: 'static;
}

impl<M: Model, R: Relation<M>> HasRelation<R> for M {
    type Related = R::Related;
}

/// A model whose columns' `unique` rule is laravel-rust's `Unique` builder, which a field's
/// `unique_where` takes.
pub trait HasUniqueRule {
    /// `laravel::validation::Unique`.
    type Unique: 'static;
}

impl<M: Model> HasUniqueRule for M {
    type Unique = Unique;
}

/// A column of the model `M` whose `exists` rule is laravel-rust's `Exists` builder, which a field's
/// `exists_in` and `exists_in_where` take.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column that Halogen's `exists_in` can look a value up in",
    label = "a column of a model, such as `Category::id`"
)]
pub trait HasExistsRule<M> {
    /// `laravel::validation::Exists`.
    type Exists: Into<laravel::validation::Rule> + 'static;

    /// The column's `exists` rule.
    fn exists_rule(self) -> Self::Exists;

    /// `rule`, which reports `message` when no matching row exists.
    fn exists_message(rule: Self::Exists, message: String) -> Self::Exists;
}

impl<M: Model, T> HasExistsRule<M> for Column<M, T>
where
    T: DeserializeOwned + Into<laravel::db::Value<'static>> + 'static,
{
    type Exists = Exists;

    fn exists_rule(self) -> Exists {
        Rule::exists(self)
    }

    fn exists_message(rule: Exists, message: String) -> Exists {
        rule.message(message)
    }
}

/// A column of the model `M` whose `unique` rule is laravel-rust's `Unique` builder, which a field's
/// `unique_in` and `unique_in_where` take.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column that Halogen's `unique_in` can check a value against",
    label = "a column of a model, such as `User::email`"
)]
pub trait HasUniqueInRule<M> {
    /// `laravel::validation::Unique`.
    type Unique: Into<Rule> + 'static;

    /// The column's `unique` rule on its model's table and connection, which ignores `record` when it
    /// is a record of the column's model, so that the record can keep its own value. In a panel with
    /// tenants, it checks the request's tenant's records alone when a tenant-owned resource owns the
    /// model, as that resource's own `unique` rule does.
    fn unique_in_rule(&self, record: Option<&(dyn Any + Send + Sync)>) -> Self::Unique;
}

impl<M: Model, T> HasUniqueInRule<M> for Column<M, T>
where
    T: DeserializeOwned + Into<laravel::db::Value<'static>> + 'static,
{
    type Unique = Unique;

    fn unique_in_rule(&self, record: Option<&(dyn Any + Send + Sync)>) -> Unique {
        let rule = Rule::unique(*self);
        let tenant =
            owner_of::<M, laravel::db::Condition, CreateBuilder<M>>(None).and_then(|owner| (owner.condition)());
        let rule = match tenant {
            Some(condition) => rule.filter(condition),
            None => rule,
        };
        let key = M::META.key.name();
        let ignored = record.and_then(|record| record.downcast_ref::<M>()).and_then(|record| {
            Some((M::META.columns.iter().find(|column| column.name == key)?.value)(
                record,
            ))
        });
        match ignored {
            Some(value) => rule.ignore(value).ignore_column(key),
            None => rule,
        }
    }
}

/// A model whose records' key is a `Key`, such as `i64`, which a relationship select's foreign key
/// holds.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a model, so Halogen's builders can't reach its columns",
    label = "expected a `#[model]` struct",
    note = "a resource's model is a struct with laravel-rust's `#[model]` attribute"
)]
pub trait HasKey: 'static {
    /// `<Self as laravel::model::Model>::Key`.
    type Key;

    /// The name of the key's column, such as `id`, under which a record's JSON holds its key.
    const KEY_COLUMN: &'static str;
}

impl<M: Model> HasKey for M {
    type Key = M::Key;

    const KEY_COLUMN: &'static str = M::META.key.name();
}

/// A model whose records a test reads as they are stored, past every query scope and tenant:
/// [`assert_tenant_isolation`](crate::testing::assert_tenant_isolation) checks with it that the
/// requests under another tenant wrote nothing.
pub trait StoredRecords: HasKey {
    /// The record whose primary key is `key`, as it serializes, or none when no record has it.
    fn stored(key: Value) -> BoxFuture<'static, Option<Value>>;

    /// How many records the model's table holds.
    fn stored_count() -> BoxFuture<'static, u64>;
}

impl<M: Model + Serialize> StoredRecords for M {
    fn stored(key: Value) -> BoxFuture<'static, Option<Value>> {
        Box::pin(async move {
            let key: M::Key = serde_json::from_value(key)?;
            let record: Option<M> = table_rows::<M>().filter(col(Self::KEY_COLUMN).eq(key)).first().await?;
            Ok(record.map(serde_json::to_value).transpose()?)
        })
    }

    fn stored_count() -> BoxFuture<'static, u64> {
        let count = table_rows::<M>().count();
        Box::pin(count)
    }
}

pub(crate) fn table_rows<M: Model>() -> laravel::db::Builder {
    let rows = laravel::db::table(M::META.table);
    match M::META.connection {
        Some(connection) => rows.connection(connection),
        None => rows,
    }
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

/// A select's value that chooses one related record, by its key of type `K`, or with an `Option`,
/// none: what [`Select::edit_option_form`](crate::form::Select::edit_option_form) edits.
#[diagnostic::on_unimplemented(
    message = "`edit_option_form` edits the one record that a select chooses, and a `{Self}` select chooses several",
    label = "this select chooses several records",
    note = "a select of several records can't tell which one to edit: drop `edit_option_form`, and keep `create_option_form` to add a record"
)]
pub trait ChoosesOne<K> {}

impl<K> ChoosesOne<K> for K {}

impl<K> ChoosesOne<K> for Option<K> {}

/// A column type that holds a custom field's, column's or entry's `Value` `V`, or with an `Option`,
/// may hold none, as [`CustomField::Value`](crate::custom::CustomField::Value) says.
#[diagnostic::on_unimplemented(
    message = "a component whose `Value` is `{V}` can't bind to a column of type `{Self}`",
    label = "this column doesn't hold the component's `Value`",
    note = "a custom field, column or entry binds to a column of its `Value` or an `Option` of it: bind it to another column, or change its `type Value`"
)]
pub trait HoldsValue<V> {}

impl<V> HoldsValue<V> for V {}

impl<V> HoldsValue<V> for Option<V> {}

/// A model whose queries are laravel-rust's `Builder<Self>`, which a relationship select's
/// [`scope`](crate::form::Select::scope) takes.
pub trait HasQuery: 'static {
    /// `laravel::db::Builder<Self>`.
    type Query: Send + 'static;
}

impl<M: Model> HasQuery for M {
    type Query = laravel::db::Builder<M>;
}

/// What a relation column shows of the records that its relation relates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
    /// The largest value of their column with this name.
    Max(&'static str),
    /// The smallest value of their column with this name.
    Min(&'static str),
    /// The trend of them by their date column with this name.
    Trend(&'static str),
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
    pub(crate) fn relation(&self) -> &'static str {
        self.source.name()
    }

    pub(crate) fn key(&self) -> &'static str {
        self.key
    }

    /// Names `key` the column that shows `value` of `relation`, a relation method such as
    /// `Post::user`.
    pub fn new<R: 'static>(_relation: R, value: RelationValue, key: &'static str) -> Self {
        Self {
            source: RelationSource::of::<R>(value),
            key,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RelationSource {
    relation: TypeId,
    name: &'static str,
    value: RelationValue,
}

impl RelationSource {
    pub(crate) fn of<R: 'static>(value: RelationValue) -> Self {
        Self {
            relation: TypeId::of::<R>(),
            name: relation_name::<R>(),
            value,
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn value(&self) -> RelationValue {
        self.value
    }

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
    note = "`TextInput` takes a `String`, `PasswordHash`, `Secret`, integer, `f32`, `f64`, `Decimal` or `IpAddr` column, or an `Option` of one but a `PasswordHash`; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait TextInputValue: sealed::Sealed {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;

    /// Whether the column holds a number, which the input asks for as one.
    const NUMBER: bool;

    /// Whether the column holds whole numbers only.
    const INTEGER: bool;

    /// Whether the column holds a password hash or a [`Secret`](crate::form::Secret), which the input
    /// masks and never fills.
    const PASSWORD: bool;

    /// Whether the column holds a `Decimal`, which the input asks for as text that reads as a
    /// number, so that its digits reach the server exactly.
    const DECIMAL: bool = false;

    /// The rule that the column's IP address needs, `ip`, `ipv4` or `ipv6`, which the input then
    /// requires, or `None` for a column of another type.
    const IP: Option<Rule> = None;

    /// Whether the column is JSON, which holds a [`translatable`](crate::form::TextInput::translatable)
    /// field's text for each content locale.
    const LOCALE_MAP: bool = false;
}

mod sealed {
    pub trait Sealed {}
}

impl sealed::Sealed for Json<Value> {}

// A translatable field's column, which no other text input takes, so a misuse isn't pointed to it.
#[diagnostic::do_not_recommend]
impl TextInputValue for Json<Value> {
    const NULLABLE: bool = false;
    const NUMBER: bool = false;
    const INTEGER: bool = false;
    const PASSWORD: bool = false;
    const LOCALE_MAP: bool = true;
}

impl sealed::Sealed for Option<Json<Value>> {}

#[diagnostic::do_not_recommend]
impl TextInputValue for Option<Json<Value>> {
    const NULLABLE: bool = true;
    const NUMBER: bool = false;
    const INTEGER: bool = false;
    const PASSWORD: bool = false;
    const LOCALE_MAP: bool = true;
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

impl sealed::Sealed for Secret {}

// A key or a token, which no other column needs, so a misuse isn't pointed to it.
#[diagnostic::do_not_recommend]
impl TextInputValue for Secret {
    const NULLABLE: bool = false;
    const NUMBER: bool = false;
    const INTEGER: bool = false;
    const PASSWORD: bool = true;
}

impl sealed::Sealed for Option<Secret> {}

#[diagnostic::do_not_recommend]
impl TextInputValue for Option<Secret> {
    const NULLABLE: bool = true;
    const NUMBER: bool = false;
    const INTEGER: bool = false;
    const PASSWORD: bool = true;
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

    /// Whether the column is JSON, which holds a [`translatable`](crate::form::TextInput::translatable)
    /// field's text for each content locale.
    const LOCALE_MAP: bool = false;
}

impl Text for String {
    const NULLABLE: bool = false;
}

impl Text for Option<String> {
    const NULLABLE: bool = true;
}

/// A JSON column, whose text a translatable field keeps for each content locale.
#[diagnostic::do_not_recommend]
impl Text for Json<Value> {
    const NULLABLE: bool = false;
    const LOCALE_MAP: bool = true;
}

#[diagnostic::do_not_recommend]
impl Text for Option<Json<Value>> {
    const NULLABLE: bool = true;
    const LOCALE_MAP: bool = true;
}

impl Text for PasswordHash {
    const NULLABLE: bool = false;
}

#[diagnostic::do_not_recommend]
impl Text for Secret {
    const NULLABLE: bool = false;
}

#[diagnostic::do_not_recommend]
impl Text for Option<Secret> {
    const NULLABLE: bool = true;
}

/// A column type that a search can look in: a table's searchable column, or the title of a
/// relationship select. The search matches with `LIKE`, which a database only runs on text.
#[diagnostic::on_unimplemented(
    message = "a search can't look in a column of type `{Self}`",
    label = "this column isn't text",
    note = "search matches text with `LIKE`, so only `String` and `Option<String>` columns are searchable"
)]
pub trait Searchable {
    /// Whether the column is JSON, which only a [`translatable`](crate::table::TextColumn::translatable)
    /// column searches, in its content locales.
    const LOCALE_MAP: bool = false;
}

impl Searchable for String {}
impl Searchable for Option<String> {}

#[diagnostic::do_not_recommend]
impl Searchable for Json<Value> {
    const LOCALE_MAP: bool = true;
}

#[diagnostic::do_not_recommend]
impl Searchable for Option<Json<Value>> {
    const LOCALE_MAP: bool = true;
}

/// A column type that a [`translatable`](crate::table::TextColumn::translatable) column or entry
/// shows: a JSON map from content locale to value.
#[diagnostic::on_unimplemented(
    message = "a column of type `{Self}` holds no translations",
    label = "this column isn't a JSON map of locales",
    note = "a translatable column holds a JSON object from content locale to value: declare it as `Json<Value>` or `Option<Json<Value>>`"
)]
pub trait LocaleMap {}

impl LocaleMap for Json<Value> {}
impl LocaleMap for Option<Json<Value>> {}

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
    /// The moment that the column holds, without its `Option`.
    type Moment: Serialize + DeserializeOwned + Send + 'static;

    /// Whether the column takes `null`.
    const NULLABLE: bool;

    /// Whether the column holds a calendar date, which has no time of day and no time zone.
    const WITHOUT_TIME: bool;

    /// Whether the column holds a wall time, a date and a time of day that no time zone shifts.
    const WITHOUT_TIMEZONE: bool;
}

impl DateTime for Timestamp {
    type Moment = Self;

    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = false;
    const WITHOUT_TIMEZONE: bool = false;
}

impl DateTime for civil::Date {
    type Moment = Self;

    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = true;
    const WITHOUT_TIMEZONE: bool = true;
}

impl DateTime for civil::DateTime {
    type Moment = Self;

    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = false;
    const WITHOUT_TIMEZONE: bool = true;
}

impl<T: DateTime> DateTime for Option<T> {
    type Moment = T::Moment;

    const NULLABLE: bool = true;
    const WITHOUT_TIME: bool = T::WITHOUT_TIME;
    const WITHOUT_TIMEZONE: bool = T::WITHOUT_TIMEZONE;
}

/// A column type whose time `TextColumn::time` and `TextEntry::time` can show: an instant, a date
/// and a time of day, or a time of day alone, such as an agenda's start.
#[diagnostic::on_unimplemented(
    message = "`time` can't show the time of a column of type `{Self}`",
    label = "this column isn't a `Timestamp`, a `DateTime` or a `Time`",
    note = "`time` takes a `Timestamp`, `civil::DateTime` or `civil::Time` column, or an `Option` of one; a `civil::Date` has no time of day, so `date` shows it"
)]
pub trait TimeOfDay {}

impl TimeOfDay for Timestamp {}
impl TimeOfDay for civil::DateTime {}
impl TimeOfDay for civil::Time {}
impl<T: TimeOfDay> TimeOfDay for Option<T> {}

/// The type column of a `#[morph_to]` relation, which [`MorphToSelect`](crate::form::MorphToSelect)
/// writes: laravel-rust's `MorphType` of the relation's `#[morph]` enum, or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a `{Self}` column doesn't hold the type of a polymorphic relation",
    label = "expected the type column of a `#[morph_to]` relation",
    note = "`MorphToSelect` takes the relation's two columns, a `MorphType<Commentable>` and its key, as `MorphToSelect::new(Comment::commentable_type, Comment::commentable_id, ..)` does"
)]
pub trait MorphColumn {
    /// The `#[morph]` enum, which lists the models that the relation may hold.
    type Morph: Morph;
}

impl<E: Morph> MorphColumn for MorphType<E> {
    type Morph = E;
}

impl<T: MorphColumn> MorphColumn for Option<T> {
    type Morph = T::Morph;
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
pub trait TextList {
    /// Whether the column takes `null`.
    const NULLABLE: bool;
}

impl TextList for Json<Vec<String>> {
    const NULLABLE: bool = false;
}

impl TextList for Vec<String> {
    const NULLABLE: bool = false;
}

impl<T: TextList> TextList for Option<T> {
    const NULLABLE: bool = true;
}

/// A value that `icons`, `colors` and `labels` map for a value of type `V`: one that converts into
/// `V`, or into an item of the list that `V` holds, such as `"rust"` for a `Json<Vec<String>>`. The
/// compiler picks `Kind`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a value of the type `{V}`",
    label = "this is neither the value's type nor an item of its list"
)]
pub trait MappedValue<V, Kind> {
    /// What the value converts into.
    type Value: Serialize;

    /// Converts the value.
    fn into_mapped(self) -> Self::Value;
}

/// A [`MappedValue`] of the value's own type.
#[derive(Debug)]
pub enum Whole {}

/// A [`MappedValue`] of the type of the list's items.
#[derive(Debug)]
pub enum Item {}

impl<K: Into<V>, V: Serialize> MappedValue<V, Whole> for K {
    type Value = V;

    fn into_mapped(self) -> V {
        self.into()
    }
}

macro_rules! map_items {
    ($($list:ty),*) => {$(
        impl<K: Into<T>, T: Serialize> MappedValue<$list, Item> for K {
            type Value = T;

            fn into_mapped(self) -> T {
                self.into()
            }
        }
    )*};
}

map_items!(Json<Vec<T>>, Vec<T>, Option<Json<Vec<T>>>, Option<Vec<T>>);

/// A column type that holds codes of a standard, such as a country's, which `Select::time_zone`,
/// `Select::country`, `Select::currency` and `Select::language` write, and a text column's
/// `country_name` and its like name: text, or a list of it.
#[diagnostic::on_unimplemented(
    message = "a column of type `{Self}` holds no codes of a standard",
    label = "this column isn't text or a list of text",
    note = "a code is the text of a `String` or `Json<Vec<String>>` column, or of an `Option` of one"
)]
pub trait StandardCode {}

impl StandardCode for String {}
impl StandardCode for Vec<String> {}
impl StandardCode for Json<Vec<String>> {}
impl<T: StandardCode> StandardCode for Option<T> {}

/// A column type that holds text by key, which `KeyValue` edits a row per key of: a JSON object, whose
/// keys keep no order, or a JSON list of `(key, value)` pairs, which keeps the order that the user gives
/// them.
#[diagnostic::on_unimplemented(
    message = "a key-value field can't edit a column of type `{Self}`",
    label = "this column isn't a JSON object of text or a list of pairs of text",
    note = "`KeyValue` takes a `Json<BTreeMap<String, String>>` column, a `Json<Vec<(String, String)>>` that keeps the pairs' order, or an `Option` of one"
)]
pub trait TextMap {
    /// Whether the column takes `null`.
    const NULLABLE: bool;
    /// Whether the column keeps the pairs in order, as a list.
    const ORDERED: bool;
}

impl TextMap for Json<BTreeMap<String, String>> {
    const NULLABLE: bool = false;
    const ORDERED: bool = false;
}

impl TextMap for Json<Vec<(String, String)>> {
    const NULLABLE: bool = false;
    const ORDERED: bool = true;
}

impl TextMap for Option<Json<BTreeMap<String, String>>> {
    const NULLABLE: bool = true;
    const ORDERED: bool = false;
}

impl TextMap for Option<Json<Vec<(String, String)>>> {
    const NULLABLE: bool = true;
    const ORDERED: bool = true;
}

/// A column type that keeps a `KeyValue`'s pairs in the order that the user gives them, a JSON list of
/// `(key, value)` pairs, whose rows `KeyValue::without_reordering_buttons` leaves to their handles.
#[diagnostic::on_unimplemented(
    message = "the pairs of a column of type `{Self}` keep no order",
    label = "this column isn't a list of pairs of text",
    note = "a JSON object keeps its keys in an order of its own; bind the field to a `Json<Vec<(String, String)>>`, or an `Option` of one, to let the user reorder its pairs"
)]
pub trait TextPairs: TextMap {}

impl TextPairs for Json<Vec<(String, String)>> {}

impl TextPairs for Option<Json<Vec<(String, String)>>> {}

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

/// An integer column that keeps an order, `i16`, `i32` or `i64`, or an `Option` of one, which a write
/// fills, as Spatie's `order_column`: what a has-many repeater's
/// [`order_column`](crate::form::Repeater::order_column) writes each item's position to, and a
/// [`reorderable`](crate::table::Table::reorderable) table each record's.
#[diagnostic::on_unimplemented(
    message = "can't keep an order in a column of type `{Self}`",
    label = "this column isn't an integer",
    note = "`order_column` and `reorderable` take an `i16`, `i32` or `i64` column, or an `Option` of one, which holds each record's position"
)]
pub trait Position: position_sealed::Sealed + Sized {
    /// The column's value at `position`, from 1, or none when the position doesn't fit the column.
    fn at(position: usize) -> Option<Self>;
}

mod position_sealed {
    pub trait Sealed {}
}

macro_rules! position {
    ($($ty:ty),*) => {
        $(
            impl position_sealed::Sealed for $ty {}
            impl Position for $ty {
                fn at(position: usize) -> Option<Self> {
                    Self::try_from(position).ok()
                }
            }
        )*
    };
}

position!(i16, i32, i64);

impl<T: Position> position_sealed::Sealed for Option<T> {}

impl<T: Position> Position for Option<T> {
    fn at(position: usize) -> Option<Self> {
        T::at(position).map(Some)
    }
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
/// `serde_json::Value` column, or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a rich editor can't write a column of type `{Self}`",
    label = "this column holds neither HTML nor a JSON document",
    note = "`RichEditor` takes a `String` column, which it writes HTML into, or a `serde_json::Value` column, which it writes TipTap's JSON document into, or an `Option` of one"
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

impl RichContent for serde_json::Value {
    const NULLABLE: bool = false;
    const JSON: bool = true;
}

impl RichContent for Option<serde_json::Value> {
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

/// A column type that `CodeEditor` can write: the code as text, or JSON in a `serde_json::Value` column,
/// or an `Option` of either.
#[diagnostic::on_unimplemented(
    message = "a code editor can't write a column of type `{Self}`",
    label = "this column holds neither text nor JSON",
    note = "`CodeEditor` takes a `String` column, which it writes the code into as written, or a `serde_json::Value` column, which it parses JSON into, or an `Option` of one"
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

impl Code for serde_json::Value {
    const NULLABLE: bool = false;
    const JSON: bool = true;
}

impl Code for Option<serde_json::Value> {
    const NULLABLE: bool = true;
    const JSON: bool = true;
}

pub(crate) fn label_for(name: &str) -> String {
    name.split('_')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .upper_first()
}

#[cfg(test)]
pub(crate) mod fixtures {
    use std::collections::BTreeMap;
    use std::marker::PhantomData;
    use std::net::IpAddr;

    use laravel::db::Json;
    use laravel::hash::PasswordHash;
    use laravel::numeric::Decimal;
    use laravel::time::{Timestamp, civil};

    use super::{HasExistsRule, HasKey, HasQuery, HasRelation, HasUniqueInRule, HasUniqueRule, ModelColumn};

    #[derive(serde::Serialize, serde::Deserialize)]
    pub struct Post;

    pub struct User;

    #[derive(serde::Serialize)]
    pub struct Comment;

    pub struct Tag;

    pub struct Column<T, M = Post>(&'static str, PhantomData<fn() -> (T, M)>);

    impl<T, M> Clone for Column<T, M> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<T, M> Copy for Column<T, M> {}

    impl<T, M> ModelColumn<M> for Column<T, M> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    impl HasUniqueRule for Post {
        type Unique = String;
    }

    // The ids 1 and 2, in place of the database's lookup.
    impl HasExistsRule<Post> for Column<i64> {
        type Exists = laravel::validation::Rule;

        fn exists_rule(self) -> Self::Exists {
            laravel::validation::Rule::one_of(["1", "2"])
        }

        fn exists_message(rule: Self::Exists, message: String) -> Self::Exists {
            rule.message(message)
        }
    }

    // A taken address, in place of the database's lookup.
    impl HasUniqueInRule<User> for Column<String, User> {
        type Unique = laravel::validation::Rule;

        fn unique_in_rule(&self, _record: Option<&(dyn std::any::Any + Send + Sync)>) -> Self::Unique {
            laravel::validation::Rule::not_one_of(["ann@theforge.test"])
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

        pub fn original(&self) -> Query<Post> {
            Query(PhantomData)
        }
    }

    impl User {
        pub const NAME: Column<String, User> = Column("name", PhantomData);
        pub const EMAIL: Column<String, User> = Column("email", PhantomData);
    }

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
        pub const USER_ID: Column<i64> = Column("user_id", PhantomData);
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
        pub const LABELS: Column<Option<Json<Vec<String>>>> = Column("labels", PhantomData);
        pub const STARTS_AT: Column<civil::Time> = Column("starts_at", PhantomData);
        pub const ENDS_AT: Column<Option<civil::Time>> = Column("ends_at", PhantomData);
        pub const DETAILS: Column<Json<BTreeMap<String, String>>> = Column("details", PhantomData);
        pub const LINKS: Column<Json<Vec<(String, String)>>> = Column("links", PhantomData);
        pub const CONTENT: Column<Option<serde_json::Value>> = Column("content", PhantomData);
        pub const REMIND_AT: Column<Option<civil::DateTime>> = Column("remind_at", PhantomData);
        pub const PRICE: Column<Decimal> = Column("price", PhantomData);
        pub const SHARES: Column<u64> = Column("shares", PhantomData);
        pub const IP_ADDRESS: Column<Option<IpAddr>> = Column("ip_address", PhantomData);
        pub const PRICES: Column<Json<[f64; 2]>> = Column("prices", PhantomData);
        pub const PUBLISHED_UNTIL: Column<Option<Timestamp>> = Column("published_until", PhantomData);
        pub const SCHEMA: Column<serde_json::Value> = Column("schema", PhantomData);
        pub const HEADLINE: Column<Json<serde_json::Value>> = Column("headline", PhantomData);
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
