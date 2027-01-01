use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::{CellStates, Loader, keyed_loader, related_loader};
use crate::action::ActionName;
use crate::entries::{Peek, PeekSpec};
use crate::form::fields::rich_editor::DEFAULT_RULES;
use crate::form::{List, RelatedValue, Rendering};
use crate::i18n::{self, KeyLabels, Label};
use crate::model_column::{
    DateTime, HasRelation, LocaleMap, MappedValue, Marker, ModelColumn, Numeric, RelationSource, RelationValue,
    Searchable, StandardCode, Text, TimeOfDay,
};
use crate::options::{EnumColumn, HasColor, HasIcon, HasOptions};
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{
    self, Alignment, CellState, CodeKind, Color, DateFormat, DateStyle, FontFamily, FontWeight, Icon, PhoneFormat,
    SummaryKind, TextSize, ValueColor, ValueIcon, ValueLabel,
};
use crate::table::{Collation, Column, ColumnSpec, IntoSummarizers, Summary, TableColumn, column};
use laravel::model::Ordered;

/// Shows a column's value as text, or as a badge. `V` is the column's value type, which decides
/// whether the column is searchable, what its [`colors`](Self::colors) and [`labels`](Self::labels)
/// are keyed by, and whether it can show as a date, a number or a list.
///
/// `S` is where the value comes from, which decides how the table can sort and search the column:
///
/// - [`Stored`]: a model column, as in [`new`](TextColumn::new);
/// - [`Computed`]: what [`computed`](TextColumn::computed) computes from the record, which the
///   database can't search;
/// - [`Related`]: a column of the record that a relation relates, as in
///   [`relationship`](TextColumn::relationship);
/// - [`Aggregated`]: how many records a relation relates, or the sum, average, largest or smallest
///   value of a column of those it relates, as in [`count`](TextColumn::count),
///   [`sum`](TextColumn::sum), [`avg`](TextColumn::avg), [`max`](TextColumn::max) and
///   [`min`](TextColumn::min), which the table can sort but not search;
/// - [`Existence`]: whether a relation relates any record, as in [`exists`](TextColumn::exists),
///   which the table can neither sort nor search;
/// - [`Joined`]: a column of the join row that links each record to a relation manager's owner, as
///   in [`join_row`](TextColumn::join_row), which the table can neither sort nor search.
///
/// ```ignore
/// TextColumn::new(Post::status).badge().enum_labels().colors([(Status::Published, Color::Success)])
/// TextColumn::new(Post::price).money("EUR").sortable()
/// TextColumn::new(Post::created_at).date_time().sortable()
/// TextColumn::computed("full_name", |user: &User| format!("{} {}", user.first_name, user.last_name))
///     .sortable_by([User::last_name, User::first_name])
/// TextColumn::relationship(Post::user, User::name).label("Author").sortable().searchable()
/// TextColumn::count(Post::comments).sortable()
/// TextColumn::sum(Post::comments, Comment::votes).sortable()
/// TextColumn::max(Post::comments, Comment::created_at).date()
/// TextColumn::join_row(Beat::since).date()
/// ```
///
/// A relation column's relation is a relation method of the model, written as a path in the
/// `table()` of a `#[halogen::resource]`, which names the column after it, as in `user__name`,
/// `comments_count`, `comments_exists`, `comments_sum_votes` and `comments_avg_votes`. The list
/// loads each page's related records, or their aggregate, with one more query.
pub struct TextColumn<M, V, S = Stored> {
    spec: TextColumnSpec,
    model: Marker<(M, V, S)>,
}

struct TextColumnSpec {
    column: Column,
    builtin: schema::TextColumn,
    words: Words,
    state: Option<RecordFn<Value>>,
    loader: Option<Loader>,
    cells: CellStates,
    rendering: Option<Rendering>,
    summaries: Vec<Summary>,
}

impl<M, V, S> std::fmt::Debug for TextColumn<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TextColumn").finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Default)]
struct Words {
    prefix: Option<Label>,
    suffix: Option<Label>,
    placeholder: Option<Label>,
    tooltip: Option<Label>,
    labels: KeyLabels<Value>,
}

/// A [`TextColumn`] or an [`IconColumn`](crate::table::IconColumn) of a model column.
#[derive(Debug)]
pub enum Stored {}

/// A [`TextColumn`] of a value computed from the record.
#[derive(Debug)]
pub enum Computed {}

/// A [`TextColumn`] of values that one call reads for a page's records, from another service.
#[derive(Debug)]
pub enum Loaded {}

/// A [`TextColumn`] of a column of a related record.
#[derive(Debug)]
pub enum Related {}

/// A [`TextColumn`] of the number of related records, or of the sum, average, largest or smallest
/// value of their column.
#[derive(Debug)]
pub enum Aggregated {}

/// A [`TextColumn`] or an [`IconColumn`](crate::table::IconColumn) of whether there are related
/// records.
#[derive(Debug)]
pub enum Existence {}

/// A [`TextColumn`] or an [`IconColumn`](crate::table::IconColumn) of a column of the join row that
/// links each record to a relation manager's owner.
#[derive(Debug)]
pub enum Joined {}

/// A value that a [`TextColumn`] shows as a list: a list column's, a computed, loaded or join row's
/// list, or a relationship's, whose relation may relate many records.
#[diagnostic::on_unimplemented(
    message = "a text column of type `{Self}` isn't a list",
    label = "this column shows one value",
    note = "`list`, `bulleted`, `limit_list` and `expandable_limited_list` take a list column, such as `Json<Vec<String>>`, a computed list, or a relationship, as in `TextColumn::relationship(Post::tags, Tag::name)`"
)]
pub trait ColumnList<S> {}

impl<V: List> ColumnList<Stored> for V {}
impl<V: List> ColumnList<Computed> for V {}
impl<V: List> ColumnList<Loaded> for V {}
impl<V: List> ColumnList<Joined> for V {}
impl<V> ColumnList<Related> for V {}

impl<M, V> TextColumn<M, V> {
    /// A column of text that shows `column`, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(Column::new(column.name()), None)
    }

    /// Summarizes the column's values in the table's footer, over the page's records and over all
    /// the records that the list's search, filters and tab match, and in each group's row: one
    /// summary, or a tuple of up to four of different kinds, as `(Sum::new(), Average::new())`.
    /// Call it again to add more.
    ///
    /// # Panics
    ///
    /// When the column summarizes its values twice the same way, as with two `Sum`s, or counts its
    /// icons, which only an [`IconColumn`](crate::table::IconColumn) draws, or adds up amounts whose currency
    /// [`money_with`](Self::money_with) gives, so that the panel fails to boot.
    #[track_caller]
    pub fn summarize(mut self, summaries: impl IntoSummarizers<V>) -> Self {
        for summary in summaries.into_summaries() {
            assert!(
                !summary.counts_icons(),
                "the `{}` column counts its icons, which only an `IconColumn` draws: drop `Count::icons`",
                self.spec.column.name()
            );
            if self
                .spec
                .summaries
                .iter()
                .any(|known| known.kind() == summary.kind() && known.name() == summary.name())
            {
                panic!(
                    "the `{}` column summarizes its values with two {} summaries",
                    self.spec.column.name(),
                    summary.name().unwrap_or(summary.kind().as_str())
                );
            }
            self.spec.summaries.push(summary);
        }
        self.spec.check_currencies();
        self
    }

    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Shows a translatable column's value in the list's content locale, which a switcher above the
    /// table picks and the list keeps in its query as `?locale=vi`. The panel's
    /// [`translation_driver`](crate::Panel::translation_driver) reads the value, and a value that it
    /// fell back to another locale for is marked with that locale. A sort orders by the content
    /// locale's value, and a search looks in it and in the driver's fallback locale.
    ///
    /// The panel fails to boot without content locales or a driver, and when the driver doesn't
    /// translate the column.
    pub fn translatable(mut self) -> Self
    where
        V: LocaleMap,
    {
        self.spec.column.set_translatable();
        self
    }

    /// Includes this column in the table's search, which ignores case and accents, so that "pho"
    /// finds "Phở".
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        if V::LOCALE_MAP {
            self.spec.column.set_searches_locale_map();
        }
        self.spec.column.set_searchable();
        self
    }

    /// Searches the column for the exact text, telling case and accents apart, as for paths and
    /// codes.
    pub fn without_search_folding(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_search_folded(false);
        self
    }

    /// Gives the column a search of its own under its header, `search_columns[name]=..`, which
    /// keeps the records whose column contains each of its words, beside the table's search. It
    /// makes the column searchable.
    pub fn searchable_individually(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_searchable_individually();
        self
    }

    /// Leaves the column out of the table's search, which a column searched on its own may not need.
    pub fn without_global_search(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_without_global_search();
        self
    }

    /// Sets how a sort by the column orders its text, as in `Collation::Binary`. It sorts
    /// alphabetically, upper and lower case together, by default.
    pub fn sort_collation(mut self, collation: Collation) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_collation(collation);
        self
    }
}

impl<M, V> TextColumn<M, V, Computed> {
    /// Shows what `state` computes from each record, under `name`, which also gives the default
    /// label. Name it apart from the table's other columns and the model's attributes.
    #[track_caller]
    pub fn computed(name: &'static str, state: impl Fn(&M) -> V + Send + Sync + 'static) -> Self
    where
        M: 'static,
        V: Serialize,
    {
        // A state that doesn't serialize, such as a map with non-string keys, shows nothing.
        Self::of(
            Column::computed(name),
            Some(RecordFn::new(move |record: &M| {
                serde_json::to_value(state(record)).unwrap_or(Value::Null)
            })),
        )
    }

    /// Lets users sort the table by this column, which orders the records by `columns`, the model
    /// columns it is computed from, in turn. Call it again to add columns of another type.
    pub fn sortable_by<C: ModelColumn<M>>(mut self, columns: impl IntoIterator<Item = C>) -> Self {
        self.spec
            .column
            .add_sort_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Includes the column in the table's search, which looks in `columns`, the model columns it is
    /// computed from, as in a name computed from `first_name` and `last_name`. Call it again to add
    /// columns of another type.
    pub fn searchable_by<C: ModelColumn<M>>(mut self, columns: impl IntoIterator<Item = C>) -> Self {
        self.spec
            .column
            .add_search_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Gives the column a search of its own under its header, `search_columns[name]=..`, in the
    /// columns that [`searchable_by`](Self::searchable_by) names.
    pub fn searchable_individually(mut self) -> Self {
        self.spec.column.set_searchable_individually();
        self
    }

    /// Leaves the column out of the table's search, which a column searched on its own may not need.
    pub fn without_global_search(mut self) -> Self {
        self.spec.column.set_without_global_search();
        self
    }

    /// Computes the value once the list's table shows, for the rows of its page, rather than with the
    /// rows, as for a value that is slow to compute. The cell shows a placeholder until then. A
    /// relation manager's and a table widget's rows carry the value.
    pub fn lazy(mut self) -> Self {
        self.spec.builtin.lazy = true;
        self
    }
}

impl<M, V> TextColumn<M, V, Loaded> {
    /// Shows what `load` reads at once for the records of a page, under `name`, which also gives the
    /// default label: values that another service holds, such as a post's page views in an analytics
    /// API, as in `TextColumn::loaded("page_views", |post: &Post| post.id, analytics::page_views)`.
    /// `load` takes the keys that `key` gives the page's records and answers a map from each key to
    /// its value, and a record whose key the map lacks shows nothing.
    ///
    /// The column is [`lazy`](TextColumn::lazy): the cell shows a placeholder until the table shows
    /// and asks for its page's values, so the rows don't wait for the service. A relation manager's
    /// and a table widget's rows, which carry their lazy values with them, show none.
    #[track_caller]
    pub fn loaded<K, F, L, Fut>(name: &'static str, key: F, load: L) -> Self
    where
        M: 'static,
        V: Serialize + Send + 'static,
        K: Eq + Hash + Clone + Send + Sync + 'static,
        F: Fn(&M) -> K + Send + Sync + 'static,
        L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<HashMap<K, V>>> + Send + 'static,
    {
        let mut column = Self::of(Column::computed(name), None);
        column.spec.builtin.lazy = true;
        column.spec.loader = Some(keyed_loader(key, load));
        column
    }
}

impl<M, V> TextColumn<M, V, Loaded> {
    /// Shows what the related value `value` loads for the records of a page, under `name`, which also
    /// gives the default label, with one `load` for the page, as a plugin's field keeps it in rows of
    /// its own, such as a type of tags. The column is [`lazy`](TextColumn::lazy), as
    /// [`loaded`](TextColumn::loaded)'s is.
    #[track_caller]
    pub fn related<R>(name: &'static str, value: R) -> Self
    where
        M: Any + Clone + Send + Sync,
        V: Serialize + Send + 'static,
        R: RelatedValue<M, Value = V>,
    {
        let mut column = Self::of(Column::computed(name), None);
        column.spec.builtin.lazy = true;
        column.spec.loader = Some(related_loader(value, |value| value));
        column
    }
}

impl<M, V> TextColumn<M, V, Joined> {
    /// Shows `column` of the join row that links each record to the owner of the relation manager
    /// whose table holds the column, as in `TextColumn::join_row(Beat::since)`, for a
    /// `#[belongs_to_many]` relation whose join row is `J`, as `BelongsToMany<Category, Beat>`'s is.
    /// The manager reads each page's join rows with one more query, and the record carries the
    /// column under its name, which no column of the related model may share.
    #[track_caller]
    pub fn join_row<J: 'static>(column: laravel::model::Column<J, V>) -> Self {
        Self::of(Column::join_row::<J>(column.name()), None)
    }
}

impl<M, V> TextColumn<M, V, Related> {
    /// Shows `column` of the record that `relation` relates to each record, as in
    /// `TextColumn::relationship(Post::user, User::name)`, or nothing when there is none.
    #[track_caller]
    pub fn relationship<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related, Value = V>,
    {
        let mut shown = Self::of_relation::<R>(RelationValue::Column(column.name()));
        shown
            .spec
            .column
            .set_related(TypeId::of::<<M as HasRelation<R>>::Related>(), column.name());
        shown
    }

    /// Lets users sort the table by this column, which joins the related table. The relation must
    /// be a `#[belongs_to]` one, whose foreign key the record holds, which the panel checks at boot.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Links each record's cell to the page of its related record, in place of
    /// [`url_with`](Self::url_with)'s URL, through the related model's resource in the panel: its
    /// edit page when the policy's `update` lets the user edit that record, or else its View page
    /// when `view` lets them see it, as a row of the resource's list does, or no page, as for a
    /// record outside the resource's `query`. The URL names the record by the resource's route key. The relation must relate one record, and
    /// the panel must have a resource of the related model, which it checks at boot. A
    /// `#[belongs_to]` relation's foreign key must hold the related record's primary key. One
    /// `in (..)` query reads a page's related records.
    pub fn url_to_related(mut self) -> Self {
        self.spec.cells.url = None;
        self.spec.column.set_links_related(true);
        self
    }

    /// Shows more of the related record in a card, which hovering or focusing the cell's value opens,
    /// and pressing it: the entries of the infolist of its model's resource, outside its lazy sections.
    /// The card loads as it first opens, as that resource's View page would: under its `query` and its
    /// policy's `view`, without which the cell has no card, and with the entries that the infolist shows
    /// the user. The relation must relate one record, and the related model must have a resource with an
    /// infolist, which the panel checks at boot. One `in (..)` query reads a page's related records.
    pub fn peek(mut self) -> Self {
        self.spec.column.set_peek(PeekSpec::default());
        self
    }

    /// [`peek`](Self::peek), with the entries of the infolist that `choose` names, in its order, as in
    /// `peek_with(|peek| peek.entry(Post::title).relationship(Post::user, User::name))`.
    pub fn peek_with<N: 'static>(mut self, choose: impl FnOnce(Peek<N>) -> Peek<N>) -> Self {
        self.spec.column.set_peek(PeekSpec::choosing(choose));
        self
    }

    /// Includes this column in the table's search, which keeps the records whose related record's
    /// column contains the term, ignoring case and accents.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_searchable();
        self
    }

    /// Searches the related record's column for the exact text, telling case and accents apart.
    pub fn without_search_folding(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_search_folded(false);
        self
    }

    /// Sets how a sort by the column orders its text, as in `Collation::Binary`. It sorts
    /// alphabetically, upper and lower case together, by default.
    pub fn sort_collation(mut self, collation: Collation) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_collation(collation);
        self
    }

    /// Gives the column a search of its own under its header, `search_columns[name]=..`, which
    /// keeps the records whose column contains each of its words, beside the table's search. It
    /// makes the column searchable.
    pub fn searchable_individually(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_searchable_individually();
        self
    }

    /// Leaves the column out of the table's search, which a column searched on its own may not need.
    pub fn without_global_search(mut self) -> Self
    where
        V: Searchable,
    {
        self.spec.column.set_without_global_search();
        self
    }
}

impl<M> TextColumn<M, i64, Aggregated> {
    /// Shows how many records `relation` relates to each record, as in
    /// `TextColumn::count(Post::comments)`.
    #[track_caller]
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_relation::<R>(RelationValue::Count)
    }
}

impl<M> TextColumn<M, bool, Existence> {
    /// Shows whether `relation` relates any record to each record, as Yes or No in the viewer's
    /// language, as in `TextColumn::exists(Post::comments)`.
    /// [`IconColumn::exists`](crate::table::IconColumn::exists) shows it as a check or a cross.
    #[track_caller]
    pub fn exists<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_relation::<R>(RelationValue::Exists)
    }
}

impl<M, V> TextColumn<M, V, Aggregated> {
    /// Lets users sort the table by this column. The records without a value come last. A
    /// cursor-paginated table can't sort by it, which the panel checks at boot.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Shows the sum of `column` over the records that `relation` relates to each record, as in
    /// `TextColumn::sum(Post::comments, Comment::votes)`, which is 0 when there are none.
    #[track_caller]
    pub fn sum<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric<Number = V>,
    {
        Self::of_relation::<R>(RelationValue::Sum(column.name()))
    }
}

impl<M> TextColumn<M, Option<f64>, Aggregated> {
    /// Shows the average of `column` over the records that `relation` relates to each record, as in
    /// `TextColumn::avg(Post::comments, Comment::rating)`, or nothing when none has a value.
    #[track_caller]
    pub fn avg<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric,
    {
        Self::of_relation::<R>(RelationValue::Avg(column.name()))
    }
}

impl<M, V> TextColumn<M, Option<V>, Aggregated> {
    /// Shows the largest value of `column` over the records that `relation` relates to each
    /// record, as in `TextColumn::max(Customer::orders, Order::placed_at)`, or nothing when none has a
    /// value.
    #[track_caller]
    pub fn max<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered<Value = V>,
    {
        Self::of_relation::<R>(RelationValue::Max(column.name()))
    }

    /// Shows the smallest value of `column` over the records that `relation` relates to each
    /// record, as in `TextColumn::min(Customer::orders, Order::placed_at)`, or nothing when none has a
    /// value.
    #[track_caller]
    pub fn min<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered<Value = V>,
    {
        Self::of_relation::<R>(RelationValue::Min(column.name()))
    }
}

impl<M, V, S> TextColumn<M, V, S> {
    #[track_caller]
    fn of_relation<R: 'static>(value: RelationValue) -> Self {
        Self::of(Column::relation(RelationSource::of::<R>(value)), None)
    }

    fn of(column: Column, state: Option<RecordFn<Value>>) -> Self {
        Self {
            spec: TextColumnSpec {
                column,
                builtin: schema::TextColumn::default(),
                words: Words::default(),
                state,
                loader: None,
                cells: CellStates::default(),
                rendering: None,
                summaries: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// Cuts the text after `characters` characters and shows the rest on hover.
    ///
    /// # Panics
    ///
    /// Panics if `characters` is zero.
    #[track_caller]
    pub fn limit(mut self, characters: u32) -> Self {
        assert!(characters > 0, "limit needs at least one character");
        self.spec.builtin.limit = Some(characters);
        self
    }

    /// Shows the initials of the person that the value names before it, in a tone that the name
    /// picks, as in `TextColumn::relationship(Post::user, User::name).avatar()`.
    pub fn avatar(mut self) -> Self {
        self.spec.builtin.avatar = true;
        self
    }

    /// Adds a button that copies the value to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.spec.builtin.copyable = true;
        self
    }

    /// Shows the value as a badge, gray unless [`color`](Self::color) or [`colors`](Self::colors)
    /// says otherwise.
    pub fn badge(mut self) -> Self {
        self.spec.builtin.badge = true;
        self
    }

    /// The color of the values that [`colors`](Self::colors) doesn't name.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.builtin.color = Some(color);
        self
    }

    /// Colors each value, as in `[(Status::Draft, Color::Gray), (Status::Published, Color::Success)]`
    /// or `[(true, Color::Success)]`. A later color for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn colors<K: MappedValue<V, Kind>, Kind>(mut self, colors: impl IntoIterator<Item = (K, Color)>) -> Self {
        for (value, color) in colors {
            self.spec.set_color(value.into_mapped(), color);
        }
        self
    }

    /// Colors each value by its enum's [`HasColor`](crate::HasColor), as [`colors`](Self::colors) does with
    /// `Status::colors()`.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn enum_colors(mut self) -> Self
    where
        V: EnumColumn<Enum: HasColor>,
    {
        for (value, color) in V::Enum::colors() {
            self.spec.set_color(value, color);
        }
        self
    }

    /// Shows an icon with each value, as in `[(Status::Draft, Icon::Pencil)]`, or `Status::icons()` for a type
    /// that implements [`HasIcon`](crate::HasIcon): in its [`badge`](Self::badge), or before a single value shown
    /// as text. It wins over [`icon`](Self::icon), [`icon_with`](Self::icon_with) wins over it, and a later icon for
    /// the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn icons<K: MappedValue<V, Kind>, Kind>(mut self, icons: impl IntoIterator<Item = (K, Icon)>) -> Self {
        for (value, icon) in icons {
            self.spec.set_icon(value.into_mapped(), icon);
        }
        self
    }

    /// Shows the icon that each value's enum gives it with [`HasIcon`](crate::HasIcon), as [`icons`](Self::icons)
    /// does with `Status::icons()`.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn enum_icons(mut self) -> Self
    where
        V: EnumColumn<Enum: HasIcon>,
    {
        for (value, icon) in V::Enum::icons() {
            self.spec.set_icon(value, icon);
        }
        self
    }

    /// Shows each value as a label, as in `[("draft", "Draft"), ("review", "In review")]`, or
    /// `Status::options()` for a type that implements [`HasOptions`](crate::HasOptions). A value
    /// without one shows as it is. A later label for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn labels<K: MappedValue<V, Kind>, L: Into<Label>, Kind>(
        mut self,
        labels: impl IntoIterator<Item = (K, L)>,
    ) -> Self {
        for (value, label) in labels {
            self.spec.set_label(value.into_mapped(), label.into());
        }
        self
    }

    /// Shows the label that each value's enum gives it with [`HasLabel`](crate::HasLabel), as
    /// [`labels`](Self::labels) does with `Status::options()`.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn enum_labels(mut self) -> Self
    where
        V: EnumColumn,
    {
        for (value, label) in V::Enum::options() {
            self.spec.set_label(value, label);
        }
        self
    }

    /// Shows the name of a time zone of the IANA database with its offset from UTC, as in "Asia/Ho Chi
    /// Minh (GMT+7)" for `Asia/Ho_Chi_Minh`. A value that the browser knows no name of shows as it
    /// is, as with each of the three below.
    pub fn time_zone_name(self) -> Self
    where
        V: StandardCode,
    {
        self.name_of(CodeKind::TimeZone)
    }

    /// Shows the name of an ISO 3166-1 country code in the viewer's language, as in "Vietnam" for
    /// `VN`.
    pub fn country_name(self) -> Self
    where
        V: StandardCode,
    {
        self.name_of(CodeKind::Country)
    }

    /// Shows the name of an ISO 4217 currency code in the viewer's language, as in "Vietnamese Dong
    /// (VND)" for `VND`.
    pub fn currency_name(self) -> Self
    where
        V: StandardCode,
    {
        self.name_of(CodeKind::Currency)
    }

    /// Shows the name of a BCP 47 language tag in the viewer's language, as in "Vietnamese" for `vi`.
    pub fn language_name(self) -> Self
    where
        V: StandardCode,
    {
        self.name_of(CodeKind::Language)
    }

    fn name_of(mut self, kind: CodeKind) -> Self {
        self.spec.builtin.name_of = Some(kind);
        self
    }

    /// Shows a phone number that the column holds in E.164, as [`PhoneInput`](crate::form::PhoneInput) writes it, in
    /// `format`, as in "+84 24 3826 0199" for `+842438260199`, with a link that calls it. Any other text shows as it
    /// is.
    pub fn phone(mut self, format: PhoneFormat) -> Self
    where
        V: Text,
    {
        self.spec.builtin.phone = Some(format);
        self
    }

    /// Shows the date without the time, as in "Mar 4, 2026", in the viewer's locale and time zone.
    pub fn date(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::DateOnly)
    }

    /// Shows the date and the time, as in "Mar 4, 2026, 2:30 PM", in the viewer's locale and time
    /// zone.
    pub fn date_time(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::DateAndTime)
    }

    /// Shows the time without the date, as in "2:30 PM", in the viewer's locale: a moment's in their
    /// time zone, and a time of day, a `civil::Time`, as it is. It leaves out the seconds, which
    /// [`time_style`](Self::time_style) with `DateStyle::Medium` shows.
    pub fn time(self) -> Self
    where
        V: TimeOfDay,
    {
        self.format(DateFormat::TimeOnly)
    }

    /// Shows how long ago the moment was, or how far ahead it is, as in "3 days ago", with the date
    /// and time on hover.
    pub fn since(self) -> Self
    where
        V: DateTime,
    {
        self.format(DateFormat::Since)
    }

    fn format(mut self, format: DateFormat) -> Self {
        self.spec.builtin.format = Some(format);
        self
    }

    /// Shows the number in the panel's locale with `decimal_places` digits after the decimal
    /// separator, as in "1,234.50", aligned at the end.
    pub fn numeric(mut self, decimal_places: u8) -> Self
    where
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default().decimal_places = Some(decimal_places);
        self
    }

    /// Shows the number as an amount of `currency`, an ISO 4217 code such as `"EUR"`, in the
    /// panel's locale, as in "€1,234.50", aligned at the end. It has the currency's decimal places
    /// unless [`numeric`](Self::numeric) sets others.
    ///
    /// # Panics
    ///
    /// When `currency` isn't three ASCII letters, so that the panel fails to boot.
    #[track_caller]
    pub fn money(mut self, currency: &str) -> Self
    where
        V: Numeric,
    {
        assert!(
            crate::i18n::is_currency(currency),
            "the currency of the `{}` column is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.spec.column.name(),
        );
        self.spec.builtin.numeric.get_or_insert_default().currency = Some(currency.to_ascii_uppercase());
        self
    }

    /// Shows the number as an amount of the currency that `currency` gives each record, an ISO 4217
    /// code, as in `money_with(|order: &Order| order.currency.clone())`, in place of
    /// [`money`](Self::money)'s, which shows for `None`. An amount without either, or of a code that
    /// isn't three letters, shows as a plain number. The list runs it on the server, for each row.
    ///
    /// # Panics
    ///
    /// When the column has a `Sum`, an `Average` or a `Range`, since amounts of several currencies
    /// don't add up, so that the panel fails to boot.
    #[track_caller]
    pub fn money_with<R: Into<Option<String>>>(mut self, currency: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
    where
        M: 'static,
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default();
        self.spec.cells.currency = Some(RecordFn::new(move |record: &M| {
            crate::i18n::currency_of(currency(record).into())
        }));
        self.spec.check_currencies();
        self
    }

    /// Shows `prefix` before the value, such as a currency sign.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.words.prefix = Some(prefix.into());
        self
    }

    /// Shows `suffix` after the value, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.words.suffix = Some(suffix.into());
        self
    }

    /// Shows `placeholder`, muted, when the record has no value.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.words.placeholder = Some(placeholder.into());
        self
    }

    /// Shows `value` when the record has none, formatted and labeled as any other value.
    ///
    /// # Panics
    ///
    /// When the value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn default<K: Into<V>>(mut self, value: K) -> Self
    where
        V: Serialize,
    {
        self.spec.builtin.default = Some(self.spec.column.value(value.into()));
        self
    }

    /// Shows the record's value of `column` below the value, smaller and muted, but to a user from
    /// whom the table withholds `column`.
    pub fn description<C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.spec.column.set_description(column.name());
        self.spec.builtin.description = Some(column.name().into());
        self
    }

    /// Shows `icon` before the value.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.icon = Some(icon);
        self
    }

    /// Wraps long text onto more lines, rather than keeping it on one.
    pub fn wrap(mut self) -> Self {
        self.spec.builtin.wrap = true;
        self
    }

    /// Wraps long text, and cuts it after `lines` lines.
    ///
    /// # Panics
    ///
    /// Panics if `lines` is zero.
    #[track_caller]
    pub fn line_clamp(mut self, lines: u8) -> Self {
        assert!(lines > 0, "line_clamp needs at least one line");
        self.spec.builtin.line_clamp = Some(lines);
        self.wrap()
    }

    /// Shows a list's items one per line, rather than separated by commas.
    pub fn list(mut self) -> Self
    where
        V: ColumnList<S>,
    {
        self.spec.builtin.list = true;
        self
    }

    /// Shows the first `items` items of a list, followed by how many more there are.
    ///
    /// # Panics
    ///
    /// Panics if `items` is zero.
    #[track_caller]
    pub fn limit_list(mut self, items: u32) -> Self
    where
        V: ColumnList<S>,
    {
        assert!(items > 0, "limit_list needs at least one item");
        self.spec.builtin.limit_list = Some(items);
        self
    }

    /// Runs the record action `A` on the record when its cell is clicked, as a moderator approves a
    /// comment by clicking its status, where the record offers `A` to the user. A cell of a record
    /// that doesn't offer it does what a click on its row does. `A` must be one of the resource's
    /// `record_actions`, which the panel checks as it boots.
    pub fn action<A: ActionName>(mut self) -> Self {
        self.spec.builtin.action = Some(A::NAME.to_owned());
        self
    }

    /// Leaves a click on the cell alone, rather than doing what a click on its row does, for a cell
    /// whose text the user selects or copies.
    pub fn without_click(mut self) -> Self {
        self.spec.builtin.without_click = true;
        self
    }

    /// Shows `tooltip` on hover or focus of each cell.
    pub fn tooltip(mut self, tooltip: impl Into<Label>) -> Self {
        self.spec.words.tooltip = Some(tooltip.into());
        self
    }

    /// Shows the text that `tooltip` gives each record on hover or focus of its cell, or none for
    /// `None`, in place of [`tooltip`](Self::tooltip)'s, as in
    /// `tooltip_with(|comment: &Comment| Some(comment.author_email.clone()))`. The list runs it on
    /// the server, for each row.
    pub fn tooltip_with<R: Into<Option<String>>>(mut self, tooltip: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.tooltip = Some(RecordFn::new(move |record: &M| tooltip(record).into()));
        self
    }

    /// Links each record's cell to the URL that `url` gives it, or to its row's page for `None` or a
    /// URL that isn't safe to follow, as
    /// in `url_with(|post: &Post| StaffResource::url(ResourcePage::View(&post.user_id)).ok())`. The
    /// list runs it on the server, for each row. A URL into the panel opens as a visit of the panel,
    /// and any other in place of it, unless [`open_url_in_new_tab`](Self::open_url_in_new_tab).
    pub fn url_with(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.url = Some(RecordFn::new(url));
        self.spec.column.set_links_related(false);
        self
    }

    /// Opens the URL of [`url_with`](Self::url_with), or of a relationship's `url_to_related`, in a
    /// new tab.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.spec.builtin.open_url_in_new_tab = true;
        self
    }

    /// Colors each record's value with the color that `color` gives it, in place of
    /// [`colors`](Self::colors) and [`color`](Self::color), as in
    /// `color_with(|meetup: &Meetup| meetup.is_full().then_some(Color::Danger))`. The list runs it on
    /// the server, for each row.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.color = Some(RecordFn::new(color));
        self
    }

    /// Shows the icon that `icon` gives each record before its value, in place of
    /// [`icons`](Self::icons) and [`icon`](Self::icon), as in `icon_with(|post: &Post| post.featured.then_some(Icon::Pin))`.
    /// The list runs it on the server, for each row.
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Option<Icon> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.icon = Some(RecordFn::new(icon));
        self
    }

    /// Shows the text that `description` gives each record below its value, smaller and muted, in
    /// place of [`description`](Self::description)'s column. The list runs it on the server, for
    /// each row.
    pub fn description_with<R: Into<Option<String>>>(
        mut self,
        description: impl Fn(&M) -> R + Send + Sync + 'static,
    ) -> Self
    where
        M: 'static,
    {
        self.spec.cells.description = Some(RecordFn::new(move |record: &M| description(record).into()));
        self
    }

    /// Renders the text as Markdown: the server turns it into HTML and sanitizes it with the rich
    /// editor's allow-list before any page receives it, so a `<script>` in it never runs.
    pub fn markdown(mut self) -> Self
    where
        V: Text,
    {
        self.spec.rendering = Some(Rendering::Markdown);
        self.spec.builtin.html = true;
        self
    }

    /// Renders the text as HTML, which the server sanitizes with the rich editor's allow-list before
    /// any page receives it.
    pub fn html(mut self) -> Self
    where
        V: Text,
    {
        self.spec.rendering = Some(Rendering::Html);
        self.spec.builtin.html = true;
        self
    }

    /// Cuts the text after `words` words and shows the rest on hover.
    ///
    /// # Panics
    ///
    /// Panics if `words` is zero.
    #[track_caller]
    pub fn words(mut self, words: u32) -> Self {
        assert!(words > 0, "words needs at least one word");
        self.spec.builtin.words = Some(words);
        self
    }

    /// Sets the size of the text, as in `TextSize::Large`. It is the table's own small size by
    /// default.
    pub fn size(mut self, size: TextSize) -> Self {
        self.spec.builtin.size = Some(size);
        self
    }

    /// Sets the weight of the text, as in `FontWeight::Bold`.
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.spec.builtin.weight = Some(weight);
        self
    }

    /// Sets the font of the text to one of the panel's three, as in `FontFamily::Mono` for codes
    /// and paths.
    pub fn font_family(mut self, family: FontFamily) -> Self {
        self.spec.builtin.font_family = Some(family);
        self
    }

    /// Writes the date of [`date`](Self::date) or [`date_time`](Self::date_time) at another length,
    /// as in `DateStyle::Long` for "March 4, 2026". It is `DateStyle::Medium` by default.
    pub fn date_style(mut self, style: DateStyle) -> Self
    where
        V: DateTime,
    {
        self.spec.builtin.date_style = Some(style);
        self
    }

    /// Writes the time of [`time`](Self::time) or [`date_time`](Self::date_time) at another length,
    /// as in `DateStyle::Medium` for "2:30:00 PM". It is `DateStyle::Short` by default.
    pub fn time_style(mut self, style: DateStyle) -> Self
    where
        V: TimeOfDay,
    {
        self.spec.builtin.time_style = Some(style);
        self
    }

    /// Shows the date on hover or focus of the value, as in "Mar 4, 2026", such as under a
    /// [`since`](Self::since).
    pub fn date_tooltip(self) -> Self
    where
        V: DateTime,
    {
        self.tooltip_format(DateFormat::DateOnly)
    }

    /// Shows the date and the time on hover or focus of the value, as in "Mar 4, 2026, 2:30 PM",
    /// such as under a [`since`](Self::since).
    pub fn date_time_tooltip(self) -> Self
    where
        V: DateTime,
    {
        self.tooltip_format(DateFormat::DateAndTime)
    }

    /// Shows the time on hover or focus of the value, as in "2:30 PM".
    pub fn time_tooltip(self) -> Self
    where
        V: DateTime,
    {
        self.tooltip_format(DateFormat::TimeOnly)
    }

    /// Shows how long ago the moment was on hover or focus of the value, as in "3 days ago", such as
    /// under a [`date_time`](Self::date_time).
    pub fn since_tooltip(self) -> Self
    where
        V: DateTime,
    {
        self.tooltip_format(DateFormat::Since)
    }

    fn tooltip_format(mut self, format: DateFormat) -> Self {
        self.spec.builtin.date_tooltip = Some(format);
        self
    }

    /// Shows a timestamp in the IANA time zone `zone`, such as `"America/New_York"`, rather than in
    /// the panel's (see `Panel::timezone`).
    ///
    /// # Panics
    ///
    /// When `zone` isn't a time zone of the IANA database, or the column holds a calendar date or a
    /// wall time, which no time zone shifts, so that the panel fails to boot.
    #[track_caller]
    pub fn timezone(mut self, zone: &str) -> Self
    where
        V: DateTime,
    {
        assert!(
            !V::WITHOUT_TIMEZONE,
            "the `{}` column holds a date or a wall time, which no time zone shifts, so it takes no `timezone`",
            self.spec.column.name(),
        );
        if let Err(error) = i18n::time_zone(zone) {
            panic!("`{zone}` isn't a time zone: {error}");
        }
        self.spec.builtin.timezone = Some(zone.to_owned());
        self
    }

    /// Shows a list's items one per line, each after a bullet.
    pub fn bulleted(mut self) -> Self
    where
        V: ColumnList<S>,
    {
        self.spec.builtin.bulleted = true;
        self
    }

    /// Offers to show the items of a list that [`limit_list`](Self::limit_list) cuts, and to hide
    /// them again, with a button under the list.
    pub fn expandable_limited_list(mut self) -> Self
    where
        V: ColumnList<S>,
    {
        self.spec.builtin.expandable_limited_list = true;
        self
    }

    /// Splits the text at each `separator` into the items of a list, as in `separator(",")` for a
    /// column of comma-separated keywords, which the list's modifiers then show.
    pub fn separator(mut self, separator: impl Into<String>) -> Self
    where
        V: Text,
    {
        self.spec.builtin.separator = Some(separator.into());
        self
    }

    /// Divides the number by `divisor` before it shows, as `divide_by(100)` for an amount of
    /// [`money`](Self::money) stored in cents.
    ///
    /// # Panics
    ///
    /// When `divisor` is 0, or the column has [`minor_units`](Self::minor_units), so that the panel fails
    /// to boot.
    #[track_caller]
    pub fn divide_by(mut self, divisor: u32) -> Self
    where
        V: Numeric,
    {
        assert!(
            divisor > 0,
            "the `{}` column can't divide by 0",
            self.spec.column.name()
        );
        self.spec.builtin.numeric.get_or_insert_default().divide_by = Some(divisor);
        self.spec.check_scale();
        self
    }

    /// Writes the number in the BCP 47 locale `locale`, such as `"vi-VN"`, rather than in the
    /// panel's, as for an amount that its readers know in one country's form.
    ///
    /// # Panics
    ///
    /// When `locale` isn't a BCP 47 language tag, so that the panel fails to boot.
    #[track_caller]
    pub fn locale(mut self, locale: &str) -> Self
    where
        V: Numeric,
    {
        let tag = match crate::i18n::tag_of(locale) {
            Ok(tag) => tag,
            Err(problem) => panic!("the locale of the `{}` column: {problem}", self.spec.column.name()),
        };
        self.spec.builtin.numeric.get_or_insert_default().locale = Some(tag);
        self
    }

    /// Reads the amount in the minor unit of its currency, as one stored in cents: 500 shows as $5.00
    /// in US dollars and as ¥500 in yen. An amount without a currency shows as it is.
    ///
    /// # Panics
    ///
    /// When the column has a [`divide_by`](Self::divide_by), so that the panel fails to boot.
    #[track_caller]
    pub fn minor_units(mut self) -> Self
    where
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default().minor_units = true;
        self.spec.check_scale();
        self
    }

    /// Shows the number in its short form, as in "1.2K" or "₫12M", for a number whose size reads
    /// better than its digits.
    pub fn compact(mut self) -> Self
    where
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default().compact = true;
        self
    }
}

impl TextColumnSpec {
    #[track_caller]
    fn set_color(&mut self, value: impl Serialize, color: Color) {
        let value = self.column.value(value);
        self.builtin.colors.retain(|entry| entry.value != value);
        self.builtin.colors.push(ValueColor { value, color });
    }

    #[track_caller]
    fn set_icon(&mut self, value: impl Serialize, icon: Icon) {
        let value = self.column.value(value);
        self.builtin.icons.retain(|entry| entry.value != value);
        self.builtin.icons.push(ValueIcon { value, icon });
    }

    #[track_caller]
    fn set_label(&mut self, value: impl Serialize, label: Label) {
        let value = self.column.value(value);
        self.builtin.labels.retain(|entry| entry.value != value);
        let label = self.words.labels.add(value.clone(), label);
        self.builtin.labels.push(ValueLabel { value, label });
    }

    #[track_caller]
    fn check_scale(&self) {
        let is_twice = |numeric: &schema::NumberFormat| numeric.minor_units && numeric.divide_by.is_some();
        assert!(
            !self.builtin.numeric.as_ref().is_some_and(is_twice),
            "the `{}` column has `minor_units` and `divide_by`, which both divide the amount: keep one of the two",
            self.column.name(),
        );
    }

    #[track_caller]
    fn check_currencies(&self) {
        let summary = self.summaries.iter().find(|summary| {
            matches!(
                summary.kind(),
                SummaryKind::Sum | SummaryKind::Average | SummaryKind::Range
            )
        });
        if let (Some(_), Some(summary)) = (&self.cells.currency, summary) {
            panic!(
                "the `{}` column's `money_with` gives each record its own currency, and amounts of several currencies \
                 have no {}: drop the summary, or summarize a column that holds the amounts in one currency",
                self.column.name(),
                summary.kind().as_str()
            );
        }
    }

    fn to_builtin(&self) -> schema::TextColumn {
        let mut column = self.column.clone();
        // Digits line up at the end.
        if self.builtin.numeric.is_some() || column.is_number_of_relation() {
            column.default_alignment(Alignment::End);
        }
        let mut builtin = schema::TextColumn {
            column: column.base(),
            summarizers: self.summaries.iter().map(Summary::to_schema).collect(),
            prefix: self.words.prefix.as_ref().map(Label::text),
            suffix: self.words.suffix.as_ref().map(Label::text),
            placeholder: self.words.placeholder.as_ref().map(Label::text),
            tooltip: self.words.tooltip.as_ref().map(Label::text),
            ..self.builtin.clone()
        };
        self.words.labels.relabel(&mut builtin.labels);
        builtin
    }
}

column!(TextColumn<V, S>);

impl ColumnSpec for TextColumnSpec {
    fn to_schema(&self) -> schema::Column {
        self.to_builtin().into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn state(&self, record: &ErasedRecord<'_>) -> Option<Value> {
        self.state.as_ref().map(|state| state.call(record))
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<CellState> {
        self.cells.of(record)
    }

    fn currency_of(&self, record: &ErasedRecord<'_>) -> Option<String> {
        self.cells.currency_of(record)
    }

    fn has_cell_icons(&self) -> bool {
        self.cells.has_icons()
    }

    fn summaries(&self) -> &[Summary] {
        &self.summaries
    }

    fn is_lazy(&self) -> bool {
        self.builtin.lazy
    }

    fn load(&self, records: &[ErasedRecord<'_>]) -> Option<BoxFuture<'static, Vec<Value>>> {
        self.loader.as_ref().map(|load| load(records))
    }

    fn render_value(&self, value: &mut Value) {
        if let Some(rendering) = self.rendering {
            rendering.render(value, &DEFAULT_RULES);
        }
    }
}

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for TextColumn<M, V, S> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::HasOptions;
    use crate::entries::tests::record;
    use crate::i18n::tests::localized as application;
    use crate::model_column::fixtures::{Comment, Post, Tag, User};
    use crate::options::fixtures::Status;
    use crate::schema::ContainerSize;
    use crate::table::{Count, RelationKey, Sum, Table};

    fn schema<V: 'static, S: 'static>(column: TextColumn<Post, V, S>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    #[should_panic(expected = "line_clamp needs at least one line")]
    fn a_column_must_show_at_least_one_line() {
        let _ = TextColumn::new(Post::TITLE).line_clamp(0);
    }

    #[test]
    #[should_panic(expected = "limit needs at least one character")]
    fn a_column_must_show_at_least_one_character() {
        let _ = TextColumn::new(Post::TITLE).limit(0);
    }

    #[test]
    #[should_panic(expected = "words needs at least one word")]
    fn a_column_must_show_at_least_one_word() {
        let _ = TextColumn::new(Post::TITLE).words(0);
    }

    #[test]
    #[should_panic(expected = "limit_list needs at least one item")]
    fn a_column_must_show_at_least_one_item() {
        let _ = TextColumn::new(Post::TAGS).limit_list(0);
    }

    #[test]
    fn limit_and_copyable_are_props() {
        let title = schema(TextColumn::new(Post::TITLE).limit(40).copyable());
        assert_eq!(title["component"], json!("TextColumn"));
        assert_eq!((&title["limit"], &title["copyable"]), (&json!(40), &json!(true)));
    }

    #[test]
    fn summaries_are_listed_in_the_order_the_column_adds_them() {
        use crate::table::{Average, Range};

        let price = schema(
            TextColumn::new(Post::PRICE)
                .money("EUR")
                .summarize((Sum::new().label("Revenue"), Average::new()))
                .summarize(Count::new()),
        );
        assert_eq!(
            price["summarizers"],
            json!([{ "kind": "sum", "label": "Revenue" }, { "kind": "average" }, { "kind": "count" }])
        );
        let created = schema(
            TextColumn::new(Post::CREATED_AT)
                .date()
                .summarize(Range::new().locale("vi-VN")),
        );
        assert_eq!(created["summarizers"], json!([{ "kind": "range", "locale": "vi-VN" }]));
        assert_eq!(schema(TextColumn::new(Post::TITLE)).get("summarizers"), None);
    }

    #[test]
    #[should_panic(expected = "the `title` column counts its icons, which only an `IconColumn` draws")]
    fn a_text_column_counts_no_icons() {
        let _ = TextColumn::new(Post::TITLE).summarize(Count::new().icons());
    }

    #[test]
    #[should_panic(expected = "the `views` column summarizes its values with two sum summaries")]
    fn a_column_refuses_two_summaries_of_one_kind() {
        use crate::table::Sum;

        let _ = TextColumn::new(Post::VIEWS)
            .summarize(Sum::new())
            .summarize(Sum::new().label("Total"));
    }

    #[test]
    fn a_plain_column_has_only_the_base_props() {
        assert_eq!(
            schema(TextColumn::new(Post::ID)),
            json!({
                "component": "TextColumn",
                "name": "id",
                "label": "Id",
                "sortable": false,
                "searchable": false,
                "toggleable": false,
            })
        );
    }

    #[test]
    fn colors_are_keyed_by_the_columns_values() {
        let title = schema(
            TextColumn::new(Post::TITLE)
                .badge()
                .color(Color::Primary)
                .colors([("draft", Color::Gray), ("published", Color::Success)])
                .colors([("draft", Color::Warning)]),
        );
        assert_eq!(title["badge"], json!(true));
        assert_eq!(title["color"], json!("primary"));
        assert_eq!(
            title["colors"],
            json!([{ "value": "published", "color": "success" }, { "value": "draft", "color": "warning" }])
        );
        let published = schema(TextColumn::new(Post::PUBLISHED).colors([(true, Color::Success)]));
        assert_eq!(published["colors"], json!([{ "value": true, "color": "success" }]));
        assert!(published.get("badge").is_none());
    }

    #[test]
    fn the_last_date_format_wins() {
        fn format<V: 'static>(column: TextColumn<Post, V>) -> Option<Value> {
            schema(column).get("format").cloned()
        }
        assert_eq!(format(TextColumn::new(Post::CREATED_AT)), None);
        assert_eq!(format(TextColumn::new(Post::CREATED_AT).date()), Some(json!("date")));
        assert_eq!(
            format(TextColumn::new(Post::CREATED_AT).since().date_time()),
            Some(json!("dateTime"))
        );
        assert_eq!(format(TextColumn::new(Post::CREATED_AT).since()), Some(json!("since")));
        assert_eq!(format(TextColumn::new(Post::PUBLISHED_AT).time()), Some(json!("time")));
        assert_eq!(format(TextColumn::new(Post::EXPIRES_ON).date()), Some(json!("date")));
        // A time of day shows its time, and its seconds only at a longer style.
        let starts = schema(TextColumn::new(Post::STARTS_AT).time().time_style(DateStyle::Medium));
        assert_eq!(
            (starts["format"].clone(), starts["timeStyle"].clone()),
            (json!("time"), json!("medium"))
        );
        assert_eq!(format(TextColumn::new(Post::ENDS_AT).time()), Some(json!("time")));
    }

    #[test]
    fn numbers_and_money_align_at_the_end() {
        let views = schema(TextColumn::new(Post::VIEWS).numeric(0));
        assert_eq!(views["numeric"], json!({ "decimalPlaces": 0 }));
        assert_eq!(views["alignment"], json!("end"));

        let rating = schema(TextColumn::new(Post::RATING).money("eur").numeric(3));
        assert_eq!(rating["numeric"], json!({ "decimalPlaces": 3, "currency": "EUR" }));
        let rating = schema(TextColumn::new(Post::RATING).money("USD").alignment(Alignment::Center));
        assert_eq!(rating["numeric"], json!({ "currency": "USD" }));
        assert_eq!(rating["alignment"], json!("center"));

        assert!(schema(TextColumn::new(Post::TITLE)).get("alignment").is_none());
    }

    #[test]
    fn a_columns_amount_takes_the_currency_of_its_record() {
        let of = |code: &'static str| {
            let column = TextColumn::new(Post::RATING).money_with(move |_: &Post| code.to_owned());
            column.spec.cell_state(&record(&Post)).and_then(|state| state.currency)
        };
        assert_eq!(of("jpy").as_deref(), Some("JPY"));
        assert_eq!([of(""), of("euros")], [None, None]);
        let counted = TextColumn::new(Post::RATING)
            .money_with(|_: &Post| None::<String>)
            .summarize(Count::new());
        assert_eq!(schema(counted)["numeric"], json!({}));
    }

    #[test]
    #[should_panic(expected = "amounts of several currencies have no sum")]
    fn amounts_of_several_currencies_have_no_sum() {
        let _ = TextColumn::new(Post::RATING)
            .summarize(Sum::new())
            .money_with(|_: &Post| None::<String>);
    }

    #[test]
    #[should_panic(expected = "ISO 4217")]
    fn money_takes_a_currency_code() {
        let _ = TextColumn::new(Post::RATING).money("euro");
    }

    #[test]
    fn labels_are_keyed_by_the_columns_values() {
        let title = schema(
            TextColumn::new(Post::TITLE)
                .labels([("draft", "Draft"), ("review", "Review")])
                .labels([("review", "In review")]),
        );
        assert_eq!(
            title["labels"],
            json!([{ "value": "draft", "label": "Draft" }, { "value": "review", "label": "In review" }])
        );

        struct Article;
        impl ModelColumn<Article> for &'static str {
            type Value = Option<Status>;

            fn name(&self) -> &'static str {
                self
            }
        }
        let status = TextColumn::<Article, _>::new("status")
            .labels(Status::options())
            .default(Status::Draft);
        let status = serde_json::to_value(status.spec.to_schema()).unwrap();
        assert_eq!(
            status["labels"],
            json!([
                { "value": "draft", "label": "Draft" },
                { "value": "in_review", "label": "In review" },
                { "value": "published", "label": "Published" },
            ])
        );
        assert_eq!(status["default"], json!("draft"));
    }

    #[laravel::test(app = application)]
    fn labels_read_in_the_requests_locale(_app: laravel::Application) {
        let column = TextColumn::new(Post::TITLE)
            .labels([("calendar", Label::from("Calendar")), ("draft", Label::from("Draft"))])
            .labels([("draft", "In draft")]);
        let labels = |column: &TextColumn<Post, String>| {
            serde_json::to_value(column.spec.to_schema()).unwrap()["labels"].clone()
        };
        assert_eq!(
            labels(&column),
            json!([{ "value": "calendar", "label": "Calendar" }, { "value": "draft", "label": "In draft" }])
        );
        crate::i18n::set_locale("vi");
        assert_eq!(
            labels(&column),
            json!([{ "value": "calendar", "label": "Lịch" }, { "value": "draft", "label": "In draft" }]),
            "the translated label reads in each request's locale, the other as written"
        );
    }

    #[test]
    fn text_props_and_layout_are_props() {
        let body = schema(
            TextColumn::new(Post::BODY)
                .prefix("~")
                .suffix("words")
                .placeholder("No body")
                .default(String::from("Empty"))
                .description(Post::TITLE)
                .icon(Icon::Pencil)
                .line_clamp(2)
                .tooltip("The post's body")
                .header_tooltip("Markdown")
                .width("20rem")
                .visible_from(ContainerSize::Md)
                .toggleable_hidden_by_default(),
        );
        assert_eq!((&body["prefix"], &body["suffix"]), (&json!("~"), &json!("words")));
        assert_eq!(
            (&body["placeholder"], &body["default"]),
            (&json!("No body"), &json!("Empty"))
        );
        assert_eq!(
            (&body["description"], &body["icon"]),
            (&json!("title"), &json!("pencil"))
        );
        assert_eq!((&body["wrap"], &body["lineClamp"]), (&json!(true), &json!(2)));
        assert_eq!(
            (&body["tooltip"], &body["headerTooltip"]),
            (&json!("The post's body"), &json!("Markdown"))
        );
        assert_eq!((&body["width"], &body["visibleFrom"]), (&json!("20rem"), &json!("md")));
        assert_eq!(
            (&body["toggleable"], &body["toggledHiddenByDefault"]),
            (&json!(true), &json!(true))
        );

        let tags = schema(TextColumn::new(Post::TAGS).badge().list().limit_list(2));
        assert_eq!((&tags["list"], &tags["limitList"]), (&json!(true), &json!(2)));
    }

    #[test]
    fn a_computed_column_computes_its_value_and_sorts_by_its_columns() {
        let column = TextColumn::computed("headline", |_: &Post| "Hello").label("Headline");
        assert_eq!(column.spec.state(&record(&Post)), Some(json!("Hello")));
        assert!(!column.spec.column().is_sortable());
        assert_eq!(schema(column)["name"], json!("headline"));

        let column = TextColumn::computed("headline", |_: &Post| 1)
            .sortable_by([Post::TITLE])
            .sortable_by([Post::ID]);
        assert!(column.spec.column().is_sortable());
        assert_eq!(column.spec.column().sort_columns(), ["title", "id"]);
        assert_eq!(
            TextColumn::new(Post::TITLE).sortable().spec.column().sort_columns(),
            ["title"]
        );
        assert_eq!(TextColumn::new(Post::TITLE).spec.state(&record(&Post)), None);
    }

    fn relation_keys() -> [RelationKey; 7] {
        [
            RelationKey::new(Post::user, RelationValue::Column("name"), "user__name"),
            RelationKey::new(Post::comments, RelationValue::Count, "comments_count"),
            RelationKey::new(Post::comments, RelationValue::Exists, "comments_exists"),
            RelationKey::new(Post::comments, RelationValue::Sum("votes"), "comments_sum_votes"),
            RelationKey::new(Post::comments, RelationValue::Avg("rating"), "comments_avg_rating"),
            RelationKey::new(Post::comments, RelationValue::Max("rating"), "comments_max_rating"),
            RelationKey::new(Post::comments, RelationValue::Min("votes"), "comments_min_votes"),
        ]
    }

    #[test]
    fn relation_columns_are_named_after_their_relations() {
        let table = Table::with_relation_keys(relation_keys()).columns((
            TextColumn::new(Post::TITLE).searchable(),
            TextColumn::relationship(Post::user, User::NAME)
                .label("Author")
                .sortable()
                .searchable(),
            TextColumn::count(Post::comments).sortable(),
            TextColumn::exists(Post::comments),
            TextColumn::sum(Post::comments, Comment::VOTES).numeric(0),
            TextColumn::avg(Post::comments, Comment::RATING),
            TextColumn::max(Post::comments, Comment::RATING).numeric(1),
            TextColumn::min(Post::comments, Comment::VOTES),
        ));
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        let names: Vec<_> = schema["columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|column| (column["name"].clone(), column["label"].clone()))
            .collect();
        assert_eq!(
            names,
            [
                (json!("title"), json!("Title")),
                (json!("user__name"), json!("Author")),
                (json!("comments_count"), json!("Comments count")),
                (json!("comments_exists"), json!("Comments exists")),
                (json!("comments_sum_votes"), json!("Comments sum votes")),
                (json!("comments_avg_rating"), json!("Comments avg rating")),
                (json!("comments_max_rating"), json!("Comments max rating")),
                (json!("comments_min_votes"), json!("Comments min votes")),
            ]
        );
        assert_eq!(table.spec.searchable_columns(), ["title", "user__name"]);
        assert_eq!(table.spec.sortable_columns(), ["user__name", "comments_count"]);
        let aligned: Vec<_> = (0..names.len())
            .filter(|&at| schema["columns"][at]["alignment"] == json!("end"))
            .collect();
        assert_eq!(aligned, [2, 4, 5, 6]);
    }

    #[test]
    fn a_relation_column_is_named_only_by_its_own_relation_and_value() {
        let keys = [RelationKey::new(Post::user, RelationValue::Count, "user_count")];
        let table = Table::with_relation_keys(keys).columns((TextColumn::count(Post::user),));
        assert_eq!(
            table.spec.iter_columns().map(Column::name).collect::<Vec<_>>(),
            ["user_count"]
        );
    }

    #[test]
    #[should_panic(expected = "a table can't name the relation column of `name`")]
    fn a_relation_column_needs_its_relations_name() {
        let keys = [RelationKey::new(
            Post::comments,
            RelationValue::Column("name"),
            "comments__name",
        )];
        let _ = Table::with_relation_keys(keys).columns((TextColumn::relationship(Post::user, User::NAME),));
    }

    #[test]
    #[should_panic(expected = "a table can't name the relation column of `count`")]
    fn a_relation_column_outside_a_resource_has_no_name() {
        let _ = Table::<Post>::new().columns((TextColumn::count(Post::comments),));
    }

    #[test]
    fn a_relationship_to_many_records_shows_them_as_a_list() {
        let column = TextColumn::relationship(Post::tags, Tag::NAME)
            .bulleted()
            .limit_list(2)
            .expandable_limited_list();
        let schema = serde_json::to_value(&column.spec.builtin).unwrap();
        assert_eq!(schema["bulleted"], json!(true));
        assert_eq!(schema["limitList"], json!(2));
        assert_eq!(schema["expandableLimitedList"], json!(true));
    }

    #[test]
    fn only_computed_columns_are_computed() {
        assert!(
            TextColumn::computed("headline", |_: &Post| 1)
                .spec
                .column()
                .is_computed()
        );
        assert!(!TextColumn::new(Post::TITLE).spec.column().is_computed());
        assert!(!TextColumn::count(Post::comments).spec.column().is_computed());
    }

    #[test]
    fn a_join_rows_column_names_its_join_row_and_reads_no_attribute() {
        struct Reading;
        let column = Column::join_row::<Reading>("since");
        assert_eq!(column.join_row_type(), Some(std::any::TypeId::of::<Reading>()));
        assert_eq!(column.name(), "since");
        assert!(!column.is_computed() && !column.is_sortable() && !column.is_searchable());
        assert_eq!(TextColumn::new(Post::TITLE).spec.column().join_row_type(), None);
    }

    #[test]
    fn presentation_is_props() {
        let title = schema(
            TextColumn::new(Post::TITLE)
                .size(TextSize::Large)
                .weight(FontWeight::Bold)
                .font_family(FontFamily::Mono)
                .words(12),
        );
        assert_eq!(
            [&title["size"], &title["weight"], &title["fontFamily"], &title["words"]],
            [&json!("lg"), &json!("bold"), &json!("mono"), &json!(12)]
        );

        let created = schema(
            TextColumn::new(Post::CREATED_AT)
                .date_time()
                .date_style(DateStyle::Long)
                .time_style(DateStyle::Medium)
                .since_tooltip()
                .timezone("America/New_York"),
        );
        assert_eq!(
            [&created["dateStyle"], &created["timeStyle"], &created["dateTooltip"]],
            [&json!("long"), &json!("medium"), &json!("since")]
        );
        assert_eq!(created["timezone"], json!("America/New_York"));

        let tags = schema(
            TextColumn::new(Post::TAGS)
                .bulleted()
                .limit_list(2)
                .expandable_limited_list(),
        );
        assert_eq!(
            (&tags["bulleted"], &tags["expandableLimitedList"]),
            (&json!(true), &json!(true))
        );
        assert_eq!(
            schema(TextColumn::new(Post::TITLE).separator(","))["separator"],
            json!(",")
        );
    }

    #[test]
    fn numbers_divide_and_take_a_locale_and_a_short_form() {
        let price = schema(
            TextColumn::new(Post::PRICE)
                .money("USD")
                .divide_by(100)
                .locale("en-US")
                .compact(),
        );
        assert_eq!(
            price["numeric"],
            json!({ "currency": "USD", "divideBy": 100, "locale": "en-US", "compact": true })
        );
    }

    #[test]
    #[should_panic(expected = "can't divide by 0")]
    fn a_number_never_divides_by_zero() {
        let _ = TextColumn::new(Post::PRICE).divide_by(0);
    }

    #[test]
    #[should_panic(expected = "the locale of the `price` column: \"en_US_US\" isn't a BCP 47 language tag")]
    fn a_locale_is_a_language_tag() {
        let _ = TextColumn::new(Post::PRICE).locale("en_US_US");
    }

    #[test]
    #[should_panic(expected = "isn't a time zone")]
    fn a_time_zone_is_one_of_the_iana_database() {
        let _ = TextColumn::new(Post::CREATED_AT).timezone("Mars/Olympus_Mons");
    }

    #[test]
    #[should_panic(expected = "no time zone shifts")]
    fn a_calendar_date_takes_no_time_zone() {
        let _ = TextColumn::new(Post::EXPIRES_ON).timezone("Asia/Ho_Chi_Minh");
    }

    #[test]
    fn markdown_and_html_render_sanitized_on_the_server() {
        let markdown = TextColumn::new(Post::BODY).markdown();
        assert_eq!(schema(TextColumn::new(Post::BODY).markdown())["html"], json!(true));
        let mut value = json!("**Bold** <script>alert(1)</script>");
        markdown.spec.render_value(&mut value);
        assert_eq!(value, json!("<strong>Bold</strong> "));

        let html = TextColumn::new(Post::BODY).html();
        let mut value = json!("<p onclick=\"steal()\">Hi</p><script>alert(1)</script>");
        html.spec.render_value(&mut value);
        assert_eq!(value, json!("<p>Hi</p>"));

        let mut value = json!("**Bold**");
        TextColumn::new(Post::BODY).spec.render_value(&mut value);
        assert_eq!(value, json!("**Bold**"));
    }

    #[test]
    fn a_column_of_related_records_renders_each_text() {
        let mut value = json!(["<p class=\"lead\">Rust</p>", "<p>Tokio</p>"]);
        TextColumn::relationship(Post::tags, Tag::NAME)
            .html()
            .spec
            .render_value(&mut value);
        assert_eq!(value, json!(["<p>Rust</p>", "<p>Tokio</p>"]));

        let mut value = json!(["**Rust**", "Tokio"]);
        TextColumn::relationship(Post::tags, Tag::NAME)
            .markdown()
            .spec
            .render_value(&mut value);
        assert_eq!(value, json!(["<strong>Rust</strong>", "Tokio"]));

        for mut value in [json!({ "en": "Linen" }), json!(7), Value::Null] {
            TextColumn::new(Post::HEADLINE).html().spec.render_value(&mut value);
            assert_eq!(value, Value::Null);
        }
    }

    #[test]
    fn closures_give_each_cell_its_own_state() {
        let column = TextColumn::new(Post::TITLE)
            .tooltip_with(|_: &Post| Some("Pinned".to_owned()))
            .color_with(|_: &Post| Some(Color::Warning))
            .icon_with(|_: &Post| None)
            .description_with(|_: &Post| "Read 3 times".to_owned());
        assert_eq!(
            serde_json::to_value(column.spec.cell_state(&record(&Post))).unwrap(),
            json!({ "tooltip": "Pinned", "color": "warning", "description": "Read 3 times" })
        );
        assert!(
            TextColumn::new(Post::TITLE)
                .icon_with(|_: &Post| None)
                .spec
                .cell_state(&record(&Post))
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_loaded_column_reads_a_pages_values_in_one_call() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let next = AtomicI64::new(0);
        let table = Table::<Post>::new().columns((
            TextColumn::computed("headline", |_: &Post| "Hello"),
            TextColumn::loaded(
                "views",
                move |_: &Post| next.fetch_add(1, Ordering::SeqCst) + 1,
                move |ids: Vec<i64>| {
                    counted.fetch_add(1, Ordering::SeqCst);
                    async move {
                        Ok(ids
                            .into_iter()
                            .filter(|id| *id == 1)
                            .map(|id| (id, 120))
                            .collect::<HashMap<_, _>>())
                    }
                },
            ),
        ));
        assert!(table.spec.has_lazy_columns());
        let states = table
            .spec
            .loaded_states(&[record(&Post), record(&Post)])
            .await
            .expect("the values");
        assert_eq!(
            states.into_iter().map(Value::Object).collect::<Vec<_>>(),
            [json!({ "views": 120 }), json!({ "views": null })]
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1, "one call reads the page");
        assert_eq!(
            table.spec.lazy_states(&record(&Post)),
            serde_json::Map::new(),
            "no record computes its own"
        );
    }
}
