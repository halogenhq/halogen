use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::relation::{aggregate_key, column_of, related_column};
use super::spec::EntryPeek;
use super::{
    EntryBase, EntryRelationSpec, EntrySpec, Peek, PeekSpec, PrivateFiles, entry, entry_component, form_entry,
};
use crate::form::fields::rich_editor::{Rules, rewrite_images};
use crate::form::{FileStorage, FileVisibility, List, RelatedValue, Rendering};
use crate::i18n::{self, KeyLabels, Label};
use crate::model_column::{
    DateTime, HasRelation, LocaleMap, MappedValue, Marker, ModelColumn, Numeric, RelationValue, StandardCode, Text,
    TimeOfDay,
};
use crate::options::{EnumColumn, HasColor, HasIcon, HasOptions};
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::rich_content::{CustomBlock, replace_nodes};
use crate::schema::{
    self, CodeKind, Color, DateFormat, DateStyle, FontFamily, FontWeight, Icon, IconPosition, PhoneFormat, TextSize,
    ValueColor, ValueIcon, ValueLabel,
};
use crate::table::{Aggregated, Computed, Existence, Loaded, Related, Stored};
use laravel::model::Ordered;

/// Read-only text under a label: the record's value of a column, a state computed from the record,
/// or a column of a related record. It writes nothing, so it is never validated or dehydrated. It
/// shows as a [`TextColumn`](crate::table::TextColumn) does: as text or a badge, a number in the
/// panel's locale, and a timestamp as a date in the viewer's time zone.
///
/// ```ignore
/// TextEntry::new(Post::created_at).since().hidden_on(Operation::Create)
/// TextEntry::new(Post::status).badge().labels(STATUSES).colors([("published", Color::Success)])
/// TextEntry::new(Post::cost).money("USD")
/// TextEntry::computed("words", |post: &Post| post.body.as_deref().unwrap_or("").split_whitespace().count())
/// TextEntry::relationship(Post::user, User::name).label("Author")
/// TextEntry::relationship(Post::tags, Tag::name).badge().limit_list(3).expandable_limited_list()
/// TextEntry::count(Venue::meetups).label("Meetups held")
/// TextEntry::new(Post::content).html().column_span_full()
/// ```
///
/// `V` is the value's type, which decides whether the entry can show as a date, a number or a list,
/// and what its [`colors`](Self::colors) and [`labels`](Self::labels) are keyed by. `S` is where the
/// value comes from: a model column ([`Stored`]), the record ([`Computed`]), a relation
/// ([`Related`]), a total of a relation's records ([`Aggregated`]), or whether it relates any
/// ([`Existence`]).
///
/// The create page has no record, so an entry shows its [`placeholder`](Self::placeholder) there.
pub struct TextEntry<M, V, S = Stored> {
    spec: TextEntrySpec,
    model: Marker<(M, V, S)>,
}

struct TextEntrySpec {
    entry: EntryBase,
    builtin: schema::TextEntry,
    prefix: Option<Label>,
    suffix: Option<Label>,
    labels: KeyLabels<Value>,
    relation: Option<(TypeId, &'static str)>,
    aggregate: Option<(TypeId, RelationValue)>,
    rendering: Option<Rendering>,
    attachments: Option<FileStorage>,
    // The custom blocks that the HTML keeps.
    rules: Rules,
    loader: Option<Loader>,
    peek: Option<EntryPeek>,
    currency: Option<RecordFn<Option<String>>>,
}

/// Reads the value of the record whose key the entry's state holds.
pub(super) type Loader = Arc<dyn Fn(Value) -> BoxFuture<'static, Value> + Send + Sync>;

/// The state of an entry that a [`Loader`] resolves: the record's key.
pub(super) fn key_state<M: 'static, K: Serialize>(key: impl Fn(&M) -> K + Send + Sync + 'static) -> RecordFn<Value> {
    RecordFn::new(move |record: &M| serde_json::to_value(key(record)).unwrap_or(Value::Null))
}

pub(super) fn keyed_loader<K, V, L, Fut>(load: L) -> Loader
where
    V: Serialize + Send + 'static,
    K: DeserializeOwned + Eq + Hash + Clone + Send + Sync + 'static,
    L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = laravel::Result<HashMap<K, V>>> + Send + 'static,
{
    let load = Arc::new(load);
    Arc::new(move |key: Value| {
        let load = Arc::clone(&load);
        Box::pin(async move {
            let Ok(key) = serde_json::from_value::<K>(key) else {
                return Ok(Value::Null);
            };
            let values = load(vec![key.clone()]).await?;
            Ok(values
                .get(&key)
                .map_or(Value::Null, |value| serde_json::to_value(value).unwrap_or(Value::Null)))
        })
    })
}

impl<M, V, S> std::fmt::Debug for TextEntry<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TextEntry").finish_non_exhaustive()
    }
}

impl<M, V> TextEntry<M, V> {
    /// Shows the record's value of `column`, as its model serializes it.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(EntryBase::new(column.name()), None)
    }

    /// Shows a translatable column's value in the page's content locale, which a switcher above
    /// the infolist picks and the page keeps in its address as `?locale=vi`. The panel's
    /// [`translation_driver`](crate::Panel::translation_driver) reads the value, and a value that it
    /// fell back to another locale for is marked with that locale.
    ///
    /// The panel fails to boot without content locales or a driver, and when the driver doesn't
    /// translate the column.
    pub fn translatable(mut self) -> Self
    where
        V: LocaleMap,
    {
        self.spec.entry.set_translatable();
        self
    }
}

impl<M, V> TextEntry<M, V> {
    /// Shows the related value `R` that the form's field `name` keeps in rows of its own, as a
    /// plugin's field does, such as a type of tags: `TextEntry::related::<ReorderPoints>("reorder_below")`.
    /// The View page loads it through the field, for a user who sees the field.
    #[track_caller]
    pub fn related<R: RelatedValue<M, Value = V>>(name: &'static str) -> Self {
        Self::of(EntryBase::new(name), None)
    }
}

impl<M: 'static, V> TextEntry<M, V, Computed> {
    /// Shows what `computed` computes from the record, under `name`, which also gives the default label.
    /// Name it apart from the form's fields.
    #[track_caller]
    pub fn computed(name: &'static str, state: impl Fn(&M) -> V + Send + Sync + 'static) -> Self
    where
        V: Serialize,
    {
        // A state that doesn't serialize, such as a map with non-string keys, shows nothing.
        let state = RecordFn::new(move |record: &M| serde_json::to_value(state(record)).unwrap_or(Value::Null));
        Self::of(EntryBase::computed(name, state), None)
    }
}

impl<M: 'static, V> TextEntry<M, V, Loaded> {
    /// Shows what `load` reads for the record, under `name`, which also gives the default label:
    /// values that another service holds, such as a post's page views in an analytics API, as in
    /// `TextEntry::loaded("page_views", |post: &Post| post.id, analytics::page_views)`. `load` takes
    /// the key that `key` gives the record and answers a map from it to its value, as
    /// [`TextColumn::loaded`](crate::table::TextColumn::loaded)'s does, so one function serves both.
    /// The View page loads it with the record, and a record whose key the map lacks shows nothing.
    #[track_caller]
    pub fn loaded<K, F, L, Fut>(name: &'static str, key: F, load: L) -> Self
    where
        V: Serialize + Send + 'static,
        K: Serialize + DeserializeOwned + Eq + Hash + Clone + Send + Sync + 'static,
        F: Fn(&M) -> K + Send + Sync + 'static,
        L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<HashMap<K, V>>> + Send + 'static,
    {
        let mut entry = Self::of(EntryBase::computed(name, key_state(key)), None);
        entry.spec.loader = Some(keyed_loader(load));
        entry
    }
}

impl<M, V> TextEntry<M, V, Related> {
    /// Shows `column` of the record that `relation` relates to the record, as in
    /// `TextEntry::relationship(Post::user, User::name)`, or of each record it relates, as a list, as
    /// in `TextEntry::relationship(Post::tags, Tag::name)`. The View page loads the relation with the
    /// record.
    ///
    /// The relation is a relation method of the model, written as a path in the `infolist()` of a
    /// `#[halogen::resource]`, which names the entry after it, as in `user__name`. A relationship
    /// entry shows on the View page, so a form holds none.
    #[track_caller]
    pub fn relationship<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related, Value = V>,
    {
        Self::of(EntryBase::new(column.name()), Some((TypeId::of::<R>(), column.name())))
    }

    /// Shows more of the related record in a card, which hovering or focusing the value opens, and
    /// pressing it: the entries of the infolist of its model's resource, outside its lazy sections. The
    /// card loads as it first opens, as that resource's View page would: under its `query` and its
    /// policy's `view`, without which the entry has no card, and with the entries that the infolist
    /// shows the user. The panel checks at boot that the relation relates one record and that the
    /// related model has a resource with an infolist.
    pub fn peek(self) -> Self {
        self.peeking(PeekSpec::default())
    }

    /// [`peek`](Self::peek), with the entries of the infolist that `choose` names, in its order, as in
    /// `peek_with(|peek| peek.entry(Post::title).relationship(Post::user, User::name))`.
    pub fn peek_with<N: 'static>(self, choose: impl FnOnce(Peek<N>) -> Peek<N>) -> Self {
        self.peeking(PeekSpec::choosing(choose))
    }

    fn peeking(mut self, spec: PeekSpec) -> Self {
        self.spec.peek = Some(EntryPeek::new(spec));
        self
    }
}

impl<M> TextEntry<M, i64, Aggregated> {
    /// Shows how many records `relation` relates to the record, as in
    /// `TextEntry::count(Venue::meetups)`. The View page's query counts them with the record, as a
    /// [`TextColumn::count`](crate::table::TextColumn::count) does.
    ///
    /// The relation is a relation method of the model, written as a path in the `infolist()` of a
    /// `#[halogen::resource]`, which names the entry after it, as in `meetups_count`. An aggregate
    /// entry shows on the View page, so a form holds none.
    #[track_caller]
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_aggregate::<R>(RelationValue::Count)
    }
}

impl<M> TextEntry<M, bool, Existence> {
    /// Shows whether `relation` relates any record to the record, as in
    /// `TextEntry::exists(Post::comments)`, which the View page's query checks with the record.
    #[track_caller]
    pub fn exists<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_aggregate::<R>(RelationValue::Exists)
    }
}

impl<M, V> TextEntry<M, V, Aggregated> {
    /// Shows the sum of `column` over the records that `relation` relates to the record, as in
    /// `TextEntry::sum(Venue::meetups, Meetup::price)`, which is 0 when there are none.
    #[track_caller]
    pub fn sum<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric<Number = V>,
    {
        Self::of_aggregate::<R>(RelationValue::Sum(column.name()))
    }
}

impl<M> TextEntry<M, Option<f64>, Aggregated> {
    /// Shows the average of `column` over the records that `relation` relates to the record, as in
    /// `TextEntry::avg(Venue::meetups, Meetup::price)`, or the placeholder when none has a value.
    #[track_caller]
    pub fn avg<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric,
    {
        Self::of_aggregate::<R>(RelationValue::Avg(column.name()))
    }
}

impl<M, V> TextEntry<M, Option<V>, Aggregated> {
    /// Shows the largest value of `column` over the records that `relation` relates to the
    /// record, as in `TextEntry::max(Customer::orders, Order::placed_at)`, or the placeholder when none has a
    /// value.
    #[track_caller]
    pub fn max<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered<Value = V>,
    {
        Self::of_aggregate::<R>(RelationValue::Max(column.name()))
    }

    /// Shows the smallest value of `column` over the records that `relation` relates to the
    /// record, as in `TextEntry::min(Customer::orders, Order::placed_at)`, or the placeholder when none has a
    /// value.
    #[track_caller]
    pub fn min<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Ordered<Value = V>,
    {
        Self::of_aggregate::<R>(RelationValue::Min(column.name()))
    }
}

impl<M, V, S> TextEntry<M, V, S> {
    fn of(entry: EntryBase, relation: Option<(TypeId, &'static str)>) -> Self {
        Self {
            spec: TextEntrySpec {
                entry,
                builtin: schema::TextEntry::default(),
                prefix: None,
                suffix: None,
                labels: KeyLabels::default(),
                relation,
                aggregate: None,
                rendering: None,
                attachments: None,
                rules: Rules::default(),
                loader: None,
                peek: None,
                currency: None,
            },
            model: PhantomData,
        }
    }

    #[track_caller]
    fn of_aggregate<R: 'static>(value: RelationValue) -> Self {
        let mut entry = Self::of(EntryBase::new(""), None);
        entry.spec.aggregate = Some((TypeId::of::<R>(), value));
        entry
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

    /// Cuts the text after `lines` lines.
    ///
    /// # Panics
    ///
    /// Panics if `lines` is zero.
    #[track_caller]
    pub fn line_clamp(mut self, lines: u8) -> Self {
        assert!(lines > 0, "line_clamp needs at least one line");
        self.spec.builtin.line_clamp = Some(lines);
        self
    }

    /// Shows the initials of the person that the value names before it, in a tone that the name
    /// picks, as in `TextEntry::relationship(Post::user, User::name).avatar()`.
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

    /// Colors each value, as in `[("draft", Color::Gray), ("published", Color::Success)]`. A later
    /// color for the same value replaces the earlier one.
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

    /// Shows an icon with each value, as in `[("draft", Icon::Pencil)]`, or `Status::icons()` for a type that
    /// implements [`HasIcon`](crate::HasIcon): in its [`badge`](Self::badge), or before a single value shown as
    /// text. It wins over [`icon`](Self::icon), and a later icon for the same value replaces the earlier one.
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
    /// separator, as in "1,234.50".
    pub fn numeric(mut self, decimal_places: u8) -> Self
    where
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default().decimal_places = Some(decimal_places);
        self
    }

    /// Shows the number as an amount of `currency`, an ISO 4217 code such as `"EUR"`, in the
    /// panel's locale, as in "€1,234.50". It has the currency's decimal places unless
    /// [`numeric`](Self::numeric) sets others.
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
            "the currency of the `{}` entry is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.spec.entry.name(),
        );
        self.spec.builtin.numeric.get_or_insert_default().currency = Some(currency.to_ascii_uppercase());
        self
    }

    /// Shows the number as an amount of the currency that `currency` gives the record, an ISO 4217
    /// code, as in `money_with(|order: &Order| order.currency.clone())`, in place of
    /// [`money`](Self::money)'s, which shows for `None`. An amount without either, or of a code that
    /// isn't three letters, shows as a plain number.
    pub fn money_with<R: Into<Option<String>>>(mut self, currency: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
    where
        M: 'static,
        V: Numeric,
    {
        self.spec.builtin.numeric.get_or_insert_default();
        self.spec.currency = Some(RecordFn::new(move |record: &M| {
            i18n::currency_of(currency(record).into())
        }));
        self
    }

    /// Divides the number by `divisor` before it shows, as `divide_by(1000)` for a weight in grams that
    /// reads in kilograms.
    ///
    /// # Panics
    ///
    /// When `divisor` is 0, or the entry has [`minor_units`](Self::minor_units), so that the panel fails
    /// to boot.
    #[track_caller]
    pub fn divide_by(mut self, divisor: u32) -> Self
    where
        V: Numeric,
    {
        assert!(divisor > 0, "the `{}` entry can't divide by 0", self.spec.entry.name());
        self.spec.builtin.numeric.get_or_insert_default().divide_by = Some(divisor);
        self.spec.check_scale();
        self
    }

    /// Reads the amount in the minor unit of its currency, as one stored in cents: 500 shows as $5.00
    /// in US dollars and as ¥500 in yen. An amount without a currency shows as it is.
    ///
    /// # Panics
    ///
    /// When the entry has a [`divide_by`](Self::divide_by), so that the panel fails to boot.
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

    /// Writes the number in the BCP 47 locale `locale`, such as `"vi-VN"`, rather than in the
    /// page's formatting locale, as for an amount that its readers know in one country's form.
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
            Err(problem) => panic!("the locale of the `{}` entry: {problem}", self.spec.entry.name()),
        };
        self.spec.builtin.numeric.get_or_insert_default().locale = Some(tag);
        self
    }

    /// Shows `prefix` before the value, such as a currency sign.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.prefix = Some(prefix.into());
        self
    }

    /// Shows `suffix` after the value, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.suffix = Some(suffix.into());
        self
    }

    /// Shows `icon` before the value.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.icon = Some(icon);
        self
    }

    /// Colors the value with the color that `color` gives the record, in place of
    /// [`colors`](Self::colors) and [`color`](Self::color), which show for `None`, as in
    /// `color_with(|order: &Order| order.is_overdue().then_some(Color::Danger))`.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.entry.set_record_color(RecordFn::new(color));
        self
    }

    /// Shows the icon that `icon` gives the record before the value, in place of
    /// [`icons`](Self::icons) and [`icon`](Self::icon), which show for `None`. It applies in an
    /// infolist, as [`visible_for`](Self::visible_for) does.
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Option<Icon> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.entry.set_record_icon(RecordFn::new(icon));
        self
    }

    /// Shows a list's items one per line, rather than separated by commas.
    pub fn list(mut self) -> Self
    where
        V: EntryList<S>,
    {
        self.spec.builtin.list = true;
        self
    }

    /// Shows a list's items as bullet points, one per line.
    pub fn bulleted(mut self) -> Self
    where
        V: EntryList<S>,
    {
        self.spec.builtin.bulleted = true;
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
        V: EntryList<S>,
    {
        assert!(items > 0, "limit_list needs at least one item");
        self.spec.builtin.limit_list = Some(items);
        self
    }
    /// Offers to show the items of a list that [`limit_list`](Self::limit_list) cuts, and to hide
    /// them again, with a button under the list.
    pub fn expandable_limited_list(mut self) -> Self
    where
        V: EntryList<S>,
    {
        self.spec.builtin.expandable_limited_list = true;
        self
    }

    /// Splits the text at each `separator` into the items of a list, as in `separator(",")` for
    /// comma-separated keywords, which the list's modifiers then show.
    pub fn separator(mut self, separator: impl Into<String>) -> Self
    where
        V: Text,
    {
        self.spec.builtin.separator = Some(separator.into());
        self
    }

    /// Renders the text as Markdown: the server turns it into HTML and sanitizes it with the rich
    /// editor's allow-list before the page receives it, so a `<script>` in it never runs.
    pub fn markdown(mut self) -> Self
    where
        V: Text,
    {
        self.spec.rendering = Some(Rendering::Markdown);
        self.spec.builtin.html = true;
        self
    }

    /// Renders the text as HTML, such as a [`RichEditor`](crate::form::RichEditor)'s, which the
    /// server sanitizes with the rich editor's allow-list before the page receives it.
    pub fn html(mut self) -> Self
    where
        V: Text,
    {
        self.spec.rendering = Some(Rendering::Html);
        self.spec.builtin.html = true;
        self
    }

    /// Shows the custom blocks of type `B` in the [`html`](Self::html), each by its
    /// [`render`](CustomBlock::render), as in `TextEntry::new(Post::content).html().custom_block::<MeetupCard>()`.
    /// Name each block of the [`RichEditor`](crate::form::RichEditor) that writes the column, since
    /// the page leaves out any other.
    ///
    /// # Panics
    ///
    /// When the infolist takes an entry that doesn't render [`html`](Self::html), so that the panel
    /// fails to boot.
    pub fn custom_block<B: CustomBlock>(mut self) -> Self
    where
        V: Text,
    {
        self.spec.rules.add_block::<B>();
        self
    }

    /// Reads the images of the [`html`](Self::html) by the paths that their `data-id` holds on the
    /// disk named `disk`, as a [`RichEditor`](crate::form::RichEditor)'s
    /// [`file_attachments_disk`](crate::form::RichEditor::file_attachments_disk) stores them, and
    /// shows each by its URL. The images of the disk named `public` have public
    /// URLs, and any other disk's have signed URLs that last 30 minutes, unless
    /// [`file_attachments_visibility`](Self::file_attachments_visibility) says otherwise.
    ///
    /// # Panics
    ///
    /// When the infolist takes an entry that doesn't render [`html`](Self::html), or that shows a related record's
    /// column with the images of a private disk, so that the panel fails to boot.
    pub fn file_attachments_disk(mut self, disk: impl Into<String>) -> Self
    where
        V: Text,
    {
        self.spec.attachments.get_or_insert_default().set_disk(disk.into());
        self
    }

    /// Whether the URLs of the HTML's images are public, or signed URLs that last 30 minutes. An
    /// entry with a visibility and no [`file_attachments_disk`](Self::file_attachments_disk) reads
    /// the images from the default disk.
    ///
    /// # Panics
    ///
    /// When the infolist takes an entry that doesn't render [`html`](Self::html), so that the panel
    /// fails to boot.
    pub fn file_attachments_visibility(mut self, visibility: FileVisibility) -> Self
    where
        V: Text,
    {
        self.spec.attachments.get_or_insert_default().set_visibility(visibility);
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

    /// Sets the size of the text, as in `TextSize::Large` for a headline. It is the panel's small
    /// size by default.
    pub fn size(mut self, size: TextSize) -> Self {
        self.spec.builtin.size = Some(size);
        self
    }

    /// Sets the weight of the text, as in `FontWeight::SemiBold`.
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.spec.builtin.weight = Some(weight);
        self
    }

    /// Sets the font of the text to one of the panel's three, as in `FontFamily::Mono` for slugs,
    /// codes and paths.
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

    /// Shows a timestamp in the IANA time zone `zone`, such as `"Asia/Ho_Chi_Minh"`, rather than in
    /// the panel's (see `Panel::timezone`).
    ///
    /// # Panics
    ///
    /// When `zone` isn't a time zone of the IANA database, or the entry holds a calendar date or a
    /// wall time, which no time zone shifts, so that the panel fails to boot.
    #[track_caller]
    pub fn timezone(mut self, zone: &str) -> Self
    where
        V: DateTime,
    {
        assert!(
            !V::WITHOUT_TIMEZONE,
            "the `{}` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`",
            self.spec.entry.name(),
        );
        if let Err(error) = i18n::time_zone(zone) {
            panic!("`{zone}` isn't a time zone: {error}");
        }
        self.spec.builtin.timezone = Some(zone.to_owned());
        self
    }

    /// The color of the [`icon`](Self::icon), as in `Color::Primary`. It is the muted text's by
    /// default.
    pub fn icon_color(mut self, color: Color) -> Self {
        self.spec.builtin.icon_color = Some(color);
        self
    }

    /// Where the [`icon`](Self::icon) sits: `IconPosition::After` puts it after the value.
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.spec.builtin.icon_position = Some(position);
        self
    }

    /// Keeps the text on one line, cut at the entry's edge, rather than wrapping it onto more.
    pub fn without_wrap(mut self) -> Self {
        self.spec.builtin.wrap = Some(false);
        self
    }
}

impl TextEntrySpec {
    #[track_caller]
    fn check_scale(&self) {
        let is_twice = |numeric: &schema::NumberFormat| numeric.minor_units && numeric.divide_by.is_some();
        assert!(
            !self.builtin.numeric.as_ref().is_some_and(is_twice),
            "the `{}` entry has `minor_units` and `divide_by`, which both divide the amount: keep one of the two",
            self.entry.name(),
        );
    }

    async fn fill(&self, html: &mut String, private_files: PrivateFiles) -> laravel::Result<()> {
        if let Some(storage) = &self.attachments {
            match private_files {
                PrivateFiles::Links => *html = with_attachments(html, storage).await?,
                _ if storage.is_public() => *html = with_attachments(html, storage).await?,
                PrivateFiles::Paths | PrivateFiles::EveryPath => {}
                PrivateFiles::Hidden => *html = without_attachments(html),
            }
        }
        if !self.rules.blocks.is_empty() {
            *html = replace_nodes(html, &self.rules, None).await?;
        }
        Ok(())
    }

    #[track_caller]
    fn set_color(&mut self, value: impl Serialize, color: Color) {
        let value = self.json(value);
        self.builtin.colors.retain(|entry| entry.value != value);
        self.builtin.colors.push(ValueColor { value, color });
    }

    #[track_caller]
    fn set_icon(&mut self, value: impl Serialize, icon: Icon) {
        let value = self.json(value);
        self.builtin.icons.retain(|entry| entry.value != value);
        self.builtin.icons.push(ValueIcon { value, icon });
    }

    #[track_caller]
    fn set_label(&mut self, value: impl Serialize, label: Label) {
        let value = self.json(value);
        self.builtin.labels.retain(|entry| entry.value != value);
        let label = self.labels.add(value.clone(), label);
        self.builtin.labels.push(ValueLabel { value, label });
    }

    #[track_caller]
    fn json(&self, value: impl Serialize) -> Value {
        serde_json::to_value(value).unwrap_or_else(|error| {
            panic!(
                "a value of the `{}` entry must serialize to JSON: {error}",
                self.entry.name()
            )
        })
    }
}

async fn with_attachments(html: &str, storage: &FileStorage) -> laravel::Result<String> {
    let mut urls = BTreeMap::new();
    rewrite_images(html, |attributes| {
        if let Some((_, path)) = attributes.iter().find(|(name, _)| name == "data-id") {
            urls.insert(path.clone(), String::new());
        }
    });
    for (path, url) in &mut urls {
        *url = storage.url(path).await?;
    }
    Ok(rewrite_images(html, |attributes| {
        let url = attributes
            .iter()
            .find(|(name, _)| name == "data-id")
            .and_then(|(_, path)| urls.get(path).cloned());
        if let Some(url) = url {
            attributes.retain(|(name, _)| name != "src");
            attributes.push(("src".to_owned(), url));
        }
    }))
}

fn without_attachments(html: &str) -> String {
    rewrite_images(html, |attributes| attributes.retain(|(name, _)| name != "data-id"))
}

/// A value that a [`TextEntry`] shows as a list: a list column's or a computed list, or a
/// relationship's, whose relation may relate many records.
#[diagnostic::on_unimplemented(
    message = "a text entry of type `{Self}` isn't a list",
    label = "this entry shows one value",
    note = "`list`, `bulleted` and `limit_list` take a list column, such as `Json<Vec<String>>`, a computed list, or a relationship, as in `TextEntry::relationship(Post::tags, Tag::name)`"
)]
pub trait EntryList<S> {}

impl<V: List> EntryList<Stored> for V {}
impl<V: List> EntryList<Computed> for V {}
impl<V> EntryList<Related> for V {}

impl EntrySpec for TextEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        let mut builtin = schema::TextEntry {
            entry: self.entry.to_schema(),
            prefix: self.prefix.as_ref().map(Label::text),
            suffix: self.suffix.as_ref().map(Label::text),
            ..self.builtin.clone()
        };
        self.labels.relabel(&mut builtin.labels);
        builtin.into()
    }

    fn currency_of(&self, record: &ErasedRecord<'_>) -> Option<String> {
        self.currency.as_ref().and_then(|currency| currency.call(record))
    }

    fn renders_html(&self) -> bool {
        self.rendering.is_some()
    }

    /// Loads the text, renders it, and puts in each image of the HTML that holds a path on the attachments' disk its
    /// URL, and in place of each custom block its HTML.
    fn resolve<'a>(&'a self, state: &'a mut Value, private_files: PrivateFiles) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if let Some(load) = &self.loader {
                *state = load(state.take()).await?;
            }
            if let Some(rendering) = self.rendering {
                rendering.render(state, &self.rules);
            }
            if !matches!(self.rendering, Some(Rendering::Html)) {
                return Ok(());
            }
            let texts = match state {
                Value::Array(items) => items.as_mut_slice(),
                text => std::slice::from_mut(text),
            };
            for text in texts {
                if let Value::String(html) = text {
                    self.fill(html, private_files).await?;
                }
            }
            Ok(())
        })
    }

    fn has_private_files(&self) -> bool {
        self.attachments.as_ref().is_some_and(|storage| !storage.is_public())
    }

    fn bind(&mut self, relations: &[EntryRelationSpec]) {
        assert!(
            self.attachments.is_none() || matches!(self.rendering, Some(Rendering::Html)),
            "the `{}` entry's `file_attachments_disk` and `file_attachments_visibility` read the images of HTML, which \
             it doesn't render: add `html()`, or drop them",
            self.entry.name()
        );
        assert!(
            self.rules.blocks.is_empty() || matches!(self.rendering, Some(Rendering::Html)),
            "the `{}` entry's `custom_block` shows a block of HTML, which it doesn't render: add `html()`, or drop it",
            self.entry.name()
        );
        if let Some((relation, value)) = self.aggregate {
            let Some(key) = aggregate_key(relations, relation, value) else {
                panic!(
                    "an infolist can't name an aggregate entry of a relation: write its relation as a path, as in \
                     `TextEntry::count(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`"
                );
            };
            self.entry.set_name(key);
            return;
        }
        let Some((relation, column)) = self.relation else {
            return;
        };
        let Some(shown) = related_column(relations, relation, column) else {
            panic!(
                "an infolist can't name the relationship entry of `{column}`: write its relation as a path, as in \
                 `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`"
            );
        };
        assert!(
            !self.has_private_files(),
            "the `{}` entry shows images of a private disk, whose links go to those who may view the record that holds \
             them: show a column of the record itself",
            shown.key
        );
        self.entry.set_name(shown.key);
        self.entry.set_related(shown.model, column);
        if let Some(peek) = &mut self.peek {
            peek.bind(&shown);
        }
        self.entry
            .set_state(shown.related.map(move |value| column_of(value, column)));
    }

    fn peek(&self) -> Option<&EntryPeek> {
        self.peek.as_ref()
    }

    fn relation(&self) -> Option<TypeId> {
        self.relation.map(|(relation, _)| relation)
    }

    fn aggregate(&self) -> Option<(TypeId, RelationValue)> {
        self.aggregate
    }
}

entry!([V, S] TextEntry<M, V, S>);
entry_component!([V, S] TextEntry<M, V, S>);
form_entry!([V] TextEntry<M, V, Stored>);
form_entry!([V] TextEntry<M, V, Computed>);

#[cfg(test)]
mod tests {
    use laravel::Application;
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::tests::record;
    use crate::entries::{Alignment, EntryRelation, Infolist, InfolistAccess};
    use crate::form::translatable::{self, ContentLocaleSpec, TranslationDriver};
    use crate::form::{FieldAccess, Form, MarkdownEditor, Operation, Section, TextInput};
    use crate::model_column::fixtures::{Comment, Post, Tag, User};
    use crate::ready::ready;
    use crate::rich_content::tests::Quote;
    use crate::testing::FakeTranslations;

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    fn schema<V, S>(entry: &TextEntry<Post, V, S>) -> Value {
        serde_json::to_value(entry.spec.to_builtin()).unwrap()
    }

    #[test]
    #[should_panic(expected = "line_clamp needs at least one line")]
    fn an_entry_must_show_at_least_one_line() {
        let _ = TextEntry::new(Post::TITLE).line_clamp(0);
    }

    #[test]
    #[should_panic(expected = "limit needs at least one character")]
    fn an_entry_must_show_at_least_one_character() {
        let _ = TextEntry::new(Post::TITLE).limit(0);
    }

    #[test]
    #[should_panic(expected = "words needs at least one word")]
    fn an_entry_must_show_at_least_one_word() {
        let _ = TextEntry::new(Post::TITLE).words(0);
    }

    #[test]
    #[should_panic(expected = "limit_list needs at least one item")]
    fn an_entry_must_show_at_least_one_item() {
        let _ = TextEntry::new(Post::TAGS).limit_list(0);
    }

    #[test]
    fn an_entry_is_labelled_after_its_name() {
        let created = TextEntry::new(Post::CREATED_AT)
            .hidden_on(Operation::Create)
            .placeholder("Not saved yet")
            .column_span_full()
            .column_start(2);
        assert_eq!(
            schema(&created),
            json!({
                "component": "TextEntry",
                "name": "created_at",
                "label": "Created at",
                "hiddenOn": ["create"],
                "placeholder": "Not saved yet",
                "columnSpan": { "default": "full" },
                "columnStart": { "default": 2 },
            })
        );
        let words = TextEntry::computed("word_count", |_: &Post| 3).label("Words");
        assert_eq!(schema(&words)["label"], json!("Words"));
    }

    #[test]
    fn an_entry_carries_its_label_tooltip_alignment_and_link_target() {
        let title = TextEntry::new(Post::TITLE)
            .hidden_label()
            .inline_label()
            .helper_text("As readers see it.")
            .tooltip("The post's title")
            .alignment(Alignment::Center)
            .url_with(|_| "https://example.com".to_owned())
            .open_url_in_new_tab()
            .visible_on(Operation::View)
            .visible_on(Operation::Edit);
        assert_eq!(
            schema(&title),
            json!({
                "component": "TextEntry",
                "name": "title",
                "label": "Title",
                "hiddenLabel": true,
                "inlineLabel": true,
                "hiddenOn": ["create"],
                "helperText": "As readers see it.",
                "tooltip": "The post's title",
                "alignment": "center",
                "openUrlInNewTab": true,
            })
        );
    }

    #[test]
    fn an_entry_formats_its_value_as_a_column_does() {
        let status = TextEntry::new(Post::TITLE)
            .badge()
            .color(Color::Gray)
            .labels([("draft", "Draft"), ("published", "Published")])
            .colors([("published", Color::Success)])
            .colors([("published", Color::Info)])
            .icons([("published", Icon::Eye), ("published", Icon::Check)])
            .copyable()
            .limit(40)
            .line_clamp(2)
            .icon(Icon::Eye)
            .prefix("#")
            .suffix("!");
        let status = schema(&status);
        assert_eq!((&status["badge"], &status["color"]), (&json!(true), &json!("gray")));
        assert_eq!(
            status["labels"],
            json!([{ "value": "draft", "label": "Draft" }, { "value": "published", "label": "Published" }])
        );
        assert_eq!(status["colors"], json!([{ "value": "published", "color": "info" }]));
        assert_eq!(status["icons"], json!([{ "value": "published", "icon": "check" }]));
        assert_eq!(
            (&status["copyable"], &status["limit"], &status["lineClamp"]),
            (&json!(true), &json!(40), &json!(2))
        );
        assert_eq!(
            (&status["icon"], &status["prefix"], &status["suffix"]),
            (&json!("eye"), &json!("#"), &json!("!"))
        );

        assert_eq!(
            schema(&TextEntry::new(Post::CREATED_AT).since())["format"],
            json!("since")
        );
        assert_eq!(
            schema(&TextEntry::new(Post::PUBLISHED_AT).date_time())["format"],
            json!("dateTime")
        );
        assert_eq!(
            schema(&TextEntry::new(Post::EXPIRES_ON).date())["format"],
            json!("date")
        );
        assert_eq!(schema(&TextEntry::new(Post::STARTS_AT).time())["format"], json!("time"));
        let views = schema(&TextEntry::new(Post::VIEWS).numeric(0));
        assert_eq!(views["numeric"], json!({ "decimalPlaces": 0 }));
        let rating = schema(&TextEntry::new(Post::RATING).money("eur").numeric(1));
        assert_eq!(rating["numeric"], json!({ "decimalPlaces": 1, "currency": "EUR" }));
        let tags = schema(&TextEntry::new(Post::TAGS).bulleted().limit_list(2));
        assert_eq!(
            (&tags["bulleted"], &tags["limitList"], tags.get("list")),
            (&json!(true), &json!(2), None)
        );
    }

    #[test]
    fn a_number_is_divided_and_shortened() {
        let views = schema(&TextEntry::new(Post::VIEWS).divide_by(1000).compact());
        assert_eq!(views["numeric"], json!({ "divideBy": 1000, "compact": true }));
    }

    #[test]
    #[should_panic(expected = "the `views` entry can't divide by 0")]
    fn a_divisor_of_0_is_refused() {
        let _ = TextEntry::new(Post::VIEWS).divide_by(0);
    }

    #[test]
    #[should_panic(expected = "the `views` entry has `minor_units` and `divide_by`, which both divide the amount")]
    fn an_amount_is_divided_once() {
        let _ = TextEntry::new(Post::VIEWS).minor_units().divide_by(100);
    }

    #[test]
    fn an_entry_pins_its_numbers_locale() {
        let fee = schema(&TextEntry::new(Post::VIEWS).money("VND").locale("vi-VN"));
        assert_eq!(fee["numeric"], json!({ "currency": "VND", "locale": "vi-VN" }));
    }

    #[test]
    #[should_panic(expected = "the locale of the `views` entry: \"en_US_US\" isn't a BCP 47 language tag")]
    fn an_entrys_locale_is_a_language_tag() {
        let _ = TextEntry::new(Post::VIEWS).locale("en_US_US");
    }

    #[test]
    #[should_panic(expected = "ISO 4217")]
    fn money_takes_a_currency_code() {
        let _ = TextEntry::new(Post::VIEWS).money("euro");
    }

    #[test]
    fn an_entry_links_only_to_a_relative_url_or_an_allowed_scheme() {
        let opened = |entry: TextEntry<Post, String>| entry.spec.entry.url(&record(&Post));
        let link = |url: &'static str| opened(TextEntry::new(Post::TITLE).url_with(move |_| url.to_owned()));
        assert_eq!(link("/posts/1").as_deref(), Some("/posts/1"));
        assert_eq!(
            link("mailto:ann@example.com").as_deref(),
            Some("mailto:ann@example.com")
        );
        assert_eq!(link("javascript:alert(1)"), None);
        assert_eq!(link("data:text/html,x"), None);
        let none = TextEntry::new(Post::TITLE).url_with(|_| None::<String>);
        assert_eq!(opened(none), None);
        assert_eq!(opened(TextEntry::new(Post::TITLE)), None);
    }

    #[test]
    fn an_entry_writes_nothing_and_shows_the_record() {
        let form = Form::<Post>::new().components((
            TextEntry::new(Post::CREATED_AT),
            TextInput::new(Post::TITLE),
            TextEntry::computed("greeting", |_: &Post| "Hello").url_with(|_: &Post| "/hello".to_owned()),
            TextEntry::computed("hidden", |_: &Post| 1)
                .hidden_on(Operation::Edit)
                .url_with(|_: &Post| "/hidden".to_owned()),
        ));
        assert_eq!(form.spec.writable(Operation::Edit), ["title"]);
        let Value::Object(attributes) = json!({ "title": "Post", "created_at": "2026-12-02T10:00:00Z" }) else {
            unreachable!()
        };
        let (record, access) = (record(&Post), FieldAccess::default());
        let shown = form
            .spec
            .entry_states(Operation::Edit, &record, &attributes, &access, true);
        let states = ready(shown).unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "created_at": "2026-12-02T10:00:00Z", "greeting": "Hello" })
        );
        assert_eq!(states.urls, [("greeting".to_owned(), "/hello".to_owned())].into());
        let shown = form
            .spec
            .entry_states(Operation::Create, &record, &attributes, &access, true);
        assert_eq!(ready(shown).unwrap().values["hidden"], json!(1));
        assert_eq!(
            serde_json::to_value(form.to_schema()).unwrap()["components"][0]["name"],
            json!("created_at")
        );
    }

    fn relations() -> Vec<EntryRelation<Post>> {
        vec![
            EntryRelation::column(
                Post::user,
                User::NAME,
                "user__name",
                |_| json!({ "id": 1, "name": "Ann" }),
            ),
            EntryRelation::column(
                Post::tags,
                Tag::NAME,
                "tags__name",
                |_| json!([{ "name": "rust" }, { "name": "tokio" }]),
            ),
            EntryRelation::column(Post::comments, Comment::VOTES, "comments__votes", |_| Value::Null),
        ]
    }

    #[test]
    fn a_relationship_entry_shows_its_related_records_column() {
        let infolist = Infolist::with_relations(relations()).components((
            TextEntry::relationship(Post::user, User::NAME).label("Author"),
            TextEntry::relationship(Post::tags, Tag::NAME).badge().list(),
            TextEntry::relationship(Post::comments, Comment::VOTES).numeric(0),
        ));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(
            schema["components"][0],
            json!({ "component": "TextEntry", "name": "user__name", "label": "Author" })
        );
        assert_eq!(schema["components"][1]["label"], json!("Tags name"));
        let states = ready(
            infolist
                .spec
                .entry_states(&record(&Post), &Map::new(), &Default::default()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "user__name": "Ann", "tags__name": ["rust", "tokio"], "comments__votes": null })
        );
    }

    #[test]
    #[should_panic(expected = "can't name the relationship entry of `name`")]
    fn a_relationship_entry_needs_its_relation_named() {
        let _ = Infolist::new().components((TextEntry::relationship(Post::user, User::NAME),));
    }

    #[test]
    fn a_loaded_entry_shows_what_its_load_reads_for_the_records_key() {
        let views = |keys: Vec<String>| async move {
            Ok(keys
                .into_iter()
                .filter(|key| key == "hello")
                .map(|key| (key, 42))
                .collect::<HashMap<_, _>>())
        };
        let infolist = Infolist::new().components((
            TextEntry::loaded("views", |_: &Post| "hello".to_owned(), views).numeric(0),
            TextEntry::loaded("shares", |_: &Post| "elsewhere".to_owned(), views),
        ));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["name"], json!("views"));
        let states = ready(
            infolist
                .spec
                .entry_states(&record(&Post), &Map::new(), &Default::default()),
        )
        .unwrap();
        assert_eq!(Value::Object(states.values), json!({ "views": 42, "shares": null }));
    }

    fn shown(infolist: Infolist<Post>, attributes: &Value) -> Value {
        let attributes = attributes.as_object().cloned().unwrap_or_default();
        let (record, access) = (record(&Post), InfolistAccess::default());
        let states = ready(infolist.spec.entry_states(&record, &attributes, &access)).unwrap();
        Value::Object(states.values)
    }

    #[test]
    fn a_loaded_entry_renders_the_text_that_it_loads() {
        let load = |text: &'static str| {
            move |keys: Vec<String>| async move {
                Ok(keys
                    .into_iter()
                    .map(|key| (key, text.to_owned()))
                    .collect::<HashMap<_, _>>())
            }
        };
        let key = |_: &Post| "hello".to_owned();
        let infolist = Infolist::new().components((
            TextEntry::loaded("care", key, load("<p class=\"lead\">Wash cold</p>")).html(),
            TextEntry::loaded("notes", key, load("Wash **cold**")).markdown(),
        ));
        assert_eq!(
            shown(infolist, &Value::Null),
            json!({ "care": "<p>Wash cold</p>", "notes": "Wash <strong>cold</strong>" })
        );
    }

    #[test]
    fn an_entry_of_related_records_renders_each_text() {
        let infolist = |entry: TextEntry<Post, String, Related>| {
            Infolist::with_relations([EntryRelation::column(
                Post::tags,
                Tag::NAME,
                "tags__name",
                |_| json!([{ "name": "<p class=\"lead\">**Rust**</p>" }, { "name": "**Tokio**" }]),
            )])
            .components((entry,))
        };
        assert_eq!(
            shown(
                infolist(TextEntry::relationship(Post::tags, Tag::NAME).html()),
                &Value::Null
            ),
            json!({ "tags__name": ["<p>**Rust**</p>", "**Tokio**"] })
        );
        assert_eq!(
            shown(
                infolist(TextEntry::relationship(Post::tags, Tag::NAME).markdown()),
                &Value::Null
            )["tags__name"][1],
            json!("<strong>Tokio</strong>")
        );
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Towel {
        care: Value,
    }

    struct Care;

    impl ModelColumn<Towel> for Care {
        type Value = laravel::db::Json<Value>;

        fn name(&self) -> &'static str {
            "care"
        }
    }

    async fn show_in_vietnamese() {
        let locales = ["en", "vi"].map(|code| ContentLocaleSpec {
            code: code.to_owned(),
            label: code.into(),
        });
        let translations = FakeTranslations::new().translates(Post::HEADLINE).translates(Care);
        let driver: Arc<dyn TranslationDriver> = Arc::new(translations);
        translatable::share(&locales, Some("vi"), Some(&driver)).await;
    }

    fn care() -> Value {
        json!({ "en": "<p>Wash cold</p>", "vi": "<p class=\"lead\">Giặt lạnh</p>" })
    }

    #[laravel::test(app = application)]
    async fn a_translatable_entry_renders_the_text_of_the_shown_locale(_app: Application) {
        show_in_vietnamese().await;
        let infolist = Infolist::new().components((TextEntry::new(Care).translatable().html(),));
        let towel = Towel { care: care() };
        let attributes = Map::from_iter([("care".to_owned(), care())]);
        let states = infolist
            .spec
            .entry_states(&ErasedRecord::new("towels", &towel), &attributes, &Default::default())
            .await
            .unwrap();
        assert_eq!(states.values["care"], "<p>Giặt lạnh</p>");
    }

    #[laravel::test(app = application)]
    async fn an_entry_of_a_related_record_renders_the_text_of_the_shown_locale(_app: Application) {
        show_in_vietnamese().await;
        let relation = EntryRelation::column(
            Post::original,
            Post::HEADLINE,
            "original__headline",
            |_| json!({ "headline": care() }),
        );
        let infolist =
            Infolist::with_relations([relation])
                .components((TextEntry::relationship(Post::original, Post::HEADLINE).html(),));
        let states = infolist
            .spec
            .entry_states(&record(&Post), &Map::new(), &Default::default())
            .await
            .unwrap();
        assert_eq!(states.values["original__headline"], "<p>Giặt lạnh</p>");
    }

    #[test]
    fn an_entry_renders_no_html_of_a_value_that_isnt_text() {
        for value in [json!({ "en": "Linen" }), json!(7), json!(true), Value::Null] {
            let infolist = Infolist::new().components((TextEntry::new(Post::HEADLINE).html(),));
            assert_eq!(
                shown(infolist, &json!({ "headline": value })),
                json!({ "headline": null })
            );
        }
    }

    fn related_attachments(disk: &str) -> Infolist<Post> {
        Infolist::with_relations(relations()).components((TextEntry::relationship(Post::user, User::NAME)
            .html()
            .file_attachments_disk(disk),))
    }

    #[test]
    #[should_panic(
        expected = "the `user__name` entry shows images of a private disk, whose links go to those who may \
                               view the record that holds them: show a column of the record itself"
    )]
    fn an_entry_of_a_related_record_takes_no_private_attachments() {
        related_attachments("local");
    }

    #[test]
    fn an_entry_of_a_related_record_takes_public_attachments() {
        related_attachments("public");
    }

    #[test]
    fn two_entries_of_one_text_show_what_the_last_with_html_renders() {
        let block = r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ship&quot;}"></div>"#;
        let infolist = Infolist::new().components((
            TextEntry::new(Post::TITLE).html(),
            TextEntry::new(Post::TITLE).html().custom_block::<Quote>(),
            TextEntry::new(Post::TITLE).limit(40),
        ));
        let states = shown(
            infolist,
            &json!({ "title": format!("<p class=\"lead\">Go</p>{block}") }),
        );
        assert_eq!(states, json!({ "title": "<p>Go</p><aside>Ship</aside>" }));
    }

    #[test]
    fn a_plain_entry_shows_the_html_that_another_renders_of_its_column() {
        let html = || TextEntry::new(Post::TITLE).html();
        let plain = || TextEntry::new(Post::TITLE).limit(40);
        let stored = json!({ "title": "<p class=\"lead\">Go</p>" });
        for infolist in [
            Infolist::new().components((html(), plain())),
            Infolist::new().components((plain(), html())),
        ] {
            assert_eq!(shown(infolist, &stored), json!({ "title": "<p>Go</p>" }));
        }

        let source = Section::new("Source").lazy().schema((plain(),));
        let infolist = Infolist::new().components((html(), source));
        let (record, access) = (record(&Post), InfolistAccess::default());
        let stored = stored.as_object().unwrap();
        let states = ready(infolist.spec.lazy_entry_states("source", &record, stored, &access)).unwrap();
        assert_eq!(Value::Object(states.values), json!({ "title": "<p>Go</p>" }));

        let form = Form::<Post>::new().components((html(), plain()));
        let access = FieldAccess::default();
        let states = form.spec.entry_states(Operation::Edit, &record, stored, &access, true);
        let states = ready(states).unwrap();
        assert_eq!(Value::Object(states.values), json!({ "title": "<p>Go</p>" }));
    }

    #[test]
    fn an_entry_with_markdown_has_its_html_beside_the_text_of_a_field_that_shows() {
        let entry = || TextEntry::new(Post::BODY).markdown();
        let beside = Form::<Post>::new().components((MarkdownEditor::new(Post::BODY), entry()));
        let on_create = MarkdownEditor::new(Post::BODY).visible_on(Operation::Create);
        let elsewhere = Form::<Post>::new().components((on_create, entry()));
        let stored = Map::from_iter([("body".to_owned(), json!("Wash *cold*"))]);
        let shown = |form: &Form<Post>, operation| {
            let access = FieldAccess::default();
            let states = ready(
                form.spec
                    .entry_states(operation, &record(&Post), &stored, &access, true),
            );
            Value::Object(states.unwrap().values)
        };
        let rendered = json!({ "body": "Wash <em>cold</em>" });
        assert_eq!(shown(&beside, Operation::Edit), json!({ "$html": rendered }));
        assert_eq!(shown(&beside, Operation::View), rendered);
        assert_eq!(shown(&elsewhere, Operation::Edit), rendered);
    }

    #[test]
    fn an_entry_of_a_form_renders_its_text() {
        let form = Form::<Post>::new().components((
            TextEntry::new(Post::TITLE).html().custom_block::<Quote>(),
            TextEntry::computed("notes", |_: &Post| "Wash **cold**".to_owned()).markdown(),
        ));
        let quote = r#"<p class="lead">Linen</p><div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ann&quot;}"></div>"#;
        let attributes = Map::from_iter([("title".to_owned(), json!(quote))]);
        let (record, access) = (record(&Post), FieldAccess::default());
        let shown = form
            .spec
            .entry_states(Operation::Edit, &record, &attributes, &access, true);
        let states = ready(shown).unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "title": "<p>Linen</p><aside>Ann</aside>", "notes": "Wash <strong>cold</strong>" })
        );
    }

    #[test]
    fn an_aggregate_entry_shows_what_the_query_computed_with_the_record() {
        let infolist = Infolist::with_relations([
            EntryRelation::aggregate(Post::comments, RelationValue::Count, "comments_count"),
            EntryRelation::aggregate(Post::comments, RelationValue::Sum("votes"), "comments_sum_votes"),
        ])
        .components((
            TextEntry::count(Post::comments).label("Comments"),
            TextEntry::sum(Post::comments, Comment::VOTES).numeric(0),
        ));
        let schema = serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(
            schema["components"][0],
            json!({ "component": "TextEntry", "name": "comments_count", "label": "Comments" })
        );
        assert_eq!(schema["components"][1]["name"], json!("comments_sum_votes"));
        assert!(
            infolist
                .spec
                .shows_aggregate(Post::comments, RelationValue::Count, None)
        );
        assert!(
            !infolist
                .spec
                .shows_aggregate(Post::comments, RelationValue::Exists, None)
        );
        assert!(
            !infolist.spec.shows_relation(Post::comments, None),
            "an aggregate loads no record"
        );
        let Value::Object(attributes) = json!({ "comments_count": 3, "comments_sum_votes": 12 }) else {
            unreachable!()
        };
        let states = ready(
            infolist
                .spec
                .entry_states(&record(&Post), &attributes, &Default::default()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "comments_count": 3, "comments_sum_votes": 12 })
        );
    }

    #[test]
    fn html_shows_the_custom_blocks_that_the_entry_declares() {
        let quote = r#"<p>Hi</p><div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;A &amp;lt; B&quot;}"></div>"#;
        let shown = |entry: TextEntry<Post, String>| {
            let infolist = Infolist::new().components((entry.html(),));
            let attributes = Map::from_iter([("title".to_owned(), json!(quote))]);
            ready(
                infolist
                    .spec
                    .entry_states(&record(&Post), &attributes, &Default::default()),
            )
            .unwrap()
            .values["title"]
                .clone()
        };
        assert_eq!(
            shown(TextEntry::new(Post::TITLE).custom_block::<Quote>()),
            json!("<p>Hi</p><aside>A &amp;lt; B</aside>")
        );
        assert_eq!(shown(TextEntry::new(Post::TITLE)), json!("<p>Hi</p>"));
    }

    #[test]
    #[should_panic(expected = "the `title` entry's `custom_block` shows a block of HTML, which it doesn't render")]
    fn a_custom_block_needs_the_html_that_holds_it() {
        let _ = Infolist::new().components((TextEntry::new(Post::TITLE).custom_block::<Quote>(),));
    }

    #[test]
    #[should_panic(expected = "`file_attachments_visibility` read the images of HTML, which it doesn't render")]
    fn attachments_need_the_html_that_holds_them() {
        let _ = Infolist::new().components((TextEntry::new(Post::TITLE).markdown().file_attachments_disk("public"),));
    }

    #[test]
    #[should_panic(expected = "can't name an aggregate entry of a relation")]
    fn an_aggregate_entry_needs_its_relation_named() {
        let _ = Infolist::new().components((TextEntry::count(Post::comments),));
    }
}
