use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use crate::form::List;
use crate::model_column::{DateTime, HasRelation, ModelColumn, Numeric, RelationSource, RelationValue, Searchable};
use crate::schema::{self, Alignment, Color, DateFormat, Icon, ValueColor, ValueLabel};
use crate::table::{Collation, Column, TableColumn, column};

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
/// - [`Counted`]: how many records a relation relates, as in [`count`](TextColumn::count);
/// - [`Aggregated`]: whether a relation relates any record, or the sum or average of a column of
///   those it relates, as in [`exists`](TextColumn::exists), [`sum`](TextColumn::sum) and
///   [`avg`](TextColumn::avg), which the table can neither sort nor search.
///
/// ```ignore
/// TextColumn::new(Post::status).badge().labels(Status::options()).colors([(Status::Published, Color::Success)])
/// TextColumn::new(Post::price).money("EUR").sortable()
/// TextColumn::new(Post::created_at).date_time().sortable()
/// TextColumn::computed("full_name", |user: &User| format!("{} {}", user.first_name, user.last_name))
///     .sortable_by([User::last_name, User::first_name])
/// TextColumn::relationship(Post::user, User::name).label("Author").sortable().searchable()
/// TextColumn::count(Post::comments).sortable()
/// TextColumn::sum(Post::comments, Comment::votes)
/// ```
///
/// A relation column's relation is a relation method of the model, written as a path in the
/// `table()` of a `#[halogen::resource]`, which names the column after it, as in `user__name`,
/// `comments_count`, `comments_exists`, `comments_sum_votes` and `comments_avg_votes`. The list
/// loads each page's related records, or their aggregate, with one more query.
pub struct TextColumn<M, V, S = Stored> {
    column: Column,
    builtin: schema::TextColumn,
    state: Option<State<M>>,
    model: PhantomData<fn() -> M>,
    value: PhantomData<fn() -> (V, S)>,
}

/// A [`TextColumn`] or an [`IconColumn`](crate::table::IconColumn) of a model column.
#[derive(Debug)]
pub enum Stored {}

/// A [`TextColumn`] of a value computed from the record.
#[derive(Debug)]
pub enum Computed {}

/// A [`TextColumn`] of a column of a related record.
#[derive(Debug)]
pub enum Related {}

/// A [`TextColumn`] of the number of related records.
#[derive(Debug)]
pub enum Counted {}

/// A [`TextColumn`] or an [`IconColumn`](crate::table::IconColumn) of whether there are related
/// records, or a [`TextColumn`] of the sum or average of their column.
#[derive(Debug)]
pub enum Aggregated {}

/// What a computed column computes from the record, as JSON.
type State<M> = Box<dyn Fn(&M) -> Value + Send + Sync>;

impl<M, V> TextColumn<M, V> {
    /// A column of text that shows `column`, headed by the column's name unless `label` sets another.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(Column::new(column.name()), None)
    }

    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }

    /// Includes this column in the table's search, which ignores case and accents, so that "pho"
    /// finds "Phở".
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Searches the column for the exact text, telling case and accents apart, as for paths and
    /// codes.
    pub fn without_search_folding(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_search_folded(false);
        self
    }

    /// Sets how a sort by the column orders its text, as in `Collation::Binary`. It sorts
    /// alphabetically, upper and lower case together, by default.
    pub fn sort_collation(mut self, collation: Collation) -> Self
    where
        V: Searchable,
    {
        self.column.set_collation(collation);
        self
    }
}

impl<M, V> TextColumn<M, V, Computed> {
    /// Shows what `state` computes from each record, under `name`, which also gives the default
    /// label. Name it apart from the table's other columns and the model's attributes.
    pub fn computed(name: &'static str, state: impl Fn(&M) -> V + Send + Sync + 'static) -> Self
    where
        V: Serialize,
    {
        // A state that doesn't serialize, such as a map with non-string keys, shows nothing.
        Self::of(
            Column::computed(name),
            Some(Box::new(move |record| {
                serde_json::to_value(state(record)).unwrap_or(Value::Null)
            })),
        )
    }

    /// Lets users sort the table by this column, which orders the records by `columns`, the model
    /// columns it is computed from, in turn. Call it again to add columns of another type.
    pub fn sortable_by<C: ModelColumn<M>>(mut self, columns: impl IntoIterator<Item = C>) -> Self {
        self.column
            .add_sort_columns(columns.into_iter().map(|column| column.name()));
        self
    }
}

impl<M, V> TextColumn<M, V, Related> {
    /// Shows `column` of the record that `relation` relates to each record, as in
    /// `TextColumn::relationship(Post::user, User::name)`, or nothing when there is none.
    pub fn relationship<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related, Value = V>,
    {
        Self::of_relation::<R>(RelationValue::Column(column.name()))
    }

    /// Lets users sort the table by this column, which joins the related table. The relation must
    /// be a `#[belongs_to]` one, whose foreign key the record holds, which the panel checks at boot.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }

    /// Includes this column in the table's search, which keeps the records whose related record's
    /// column contains the term, ignoring case and accents.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Searches the related record's column for the exact text, telling case and accents apart.
    pub fn without_search_folding(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_search_folded(false);
        self
    }

    /// Sets how a sort by the column orders its text, as in `Collation::Binary`. It sorts
    /// alphabetically, upper and lower case together, by default.
    pub fn sort_collation(mut self, collation: Collation) -> Self
    where
        V: Searchable,
    {
        self.column.set_collation(collation);
        self
    }
}

impl<M> TextColumn<M, i64, Counted> {
    /// Shows how many records `relation` relates to each record, as in
    /// `TextColumn::count(Post::comments)`.
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_relation::<R>(RelationValue::Count)
    }

    /// Lets users sort the table by this column. A cursor-paginated table can't sort by a count,
    /// which the panel checks at boot.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }
}

impl<M> TextColumn<M, bool, Aggregated> {
    /// Shows whether `relation` relates any record to each record, as Yes or No in the viewer's
    /// language, as in `TextColumn::exists(Post::comments)`.
    /// [`IconColumn::exists`](crate::table::IconColumn::exists) shows it as a check or a cross.
    pub fn exists<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of_relation::<R>(RelationValue::Exists)
    }
}

impl<M, V> TextColumn<M, V, Aggregated> {
    /// Shows the sum of `column` over the records that `relation` relates to each record, as in
    /// `TextColumn::sum(Post::comments, Comment::votes)`, which is 0 when there are none.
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

impl<M, V, S> TextColumn<M, V, S> {
    fn of_relation<R: 'static>(value: RelationValue) -> Self {
        Self::of(Column::relation(RelationSource::of::<R>(value)), None)
    }

    fn of(column: Column, state: Option<State<M>>) -> Self {
        Self {
            column,
            builtin: schema::TextColumn::default(),
            state,
            model: PhantomData,
            value: PhantomData,
        }
    }

    /// Cuts the text after `characters` characters and shows the rest on hover.
    pub fn limit(mut self, characters: u32) -> Self {
        self.builtin.limit = Some(characters);
        self
    }

    /// Adds a button that copies the value to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.builtin.copyable = true;
        self
    }

    /// Shows the value as a badge, gray unless [`color`](Self::color) or [`colors`](Self::colors)
    /// says otherwise.
    pub fn badge(mut self) -> Self {
        self.builtin.badge = true;
        self
    }

    /// The color of the values that [`colors`](Self::colors) doesn't name.
    pub fn color(mut self, color: Color) -> Self {
        self.builtin.color = Some(color);
        self
    }

    /// Colors each value, as in `[(Status::Draft, Color::Gray), (Status::Published, Color::Success)]`
    /// or `[(true, Color::Success)]`. A later color for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn colors<K: Into<V>>(mut self, colors: impl IntoIterator<Item = (K, Color)>) -> Self
    where
        V: Serialize,
    {
        for (value, color) in colors {
            let value = self.column.value(value.into());
            self.builtin.colors.retain(|entry| entry.value != value);
            self.builtin.colors.push(ValueColor { value, color });
        }
        self
    }

    /// Shows each value as a label, as in `[("draft", "Draft"), ("review", "In review")]`, or
    /// `Status::options()` for a type that implements [`HasOptions`](crate::HasOptions). A value without one shows as it
    /// is. A later label for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn labels<K: Into<V>, L: Into<String>>(mut self, labels: impl IntoIterator<Item = (K, L)>) -> Self
    where
        V: Serialize,
    {
        for (value, label) in labels {
            let value = self.column.value(value.into());
            self.builtin.labels.retain(|entry| entry.value != value);
            self.builtin.labels.push(ValueLabel {
                value,
                label: label.into(),
            });
        }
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

    /// Shows the time without the date, as in "2:30 PM", in the viewer's locale and time zone.
    pub fn time(self) -> Self
    where
        V: DateTime,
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
        self.builtin.format = Some(format);
        self
    }

    /// Shows the number in the viewer's locale with `decimal_places` digits after the decimal
    /// separator, as in "1,234.50", aligned at the end.
    pub fn numeric(mut self, decimal_places: u8) -> Self
    where
        V: Numeric,
    {
        self.builtin.numeric.get_or_insert_default().decimal_places = Some(decimal_places);
        self
    }

    /// Shows the number as an amount of `currency`, an ISO 4217 code such as `"EUR"`, in the
    /// viewer's locale, as in "€1,234.50", aligned at the end. It has the currency's decimal places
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
            currency.len() == 3 && currency.bytes().all(|byte| byte.is_ascii_alphabetic()),
            "the currency of the `{}` column is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.column.name(),
        );
        self.builtin.numeric.get_or_insert_default().currency = Some(currency.to_ascii_uppercase());
        self
    }

    /// Shows `prefix` before the value, such as a currency sign.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.builtin.prefix = Some(prefix.into());
        self
    }

    /// Shows `suffix` after the value, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.builtin.suffix = Some(suffix.into());
        self
    }

    /// Shows `placeholder`, muted, when the record has no value.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.builtin.placeholder = Some(placeholder.into());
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
        self.builtin.default = Some(self.column.value(value.into()));
        self
    }

    /// Shows the record's value of `column` below the value, smaller and muted.
    pub fn description<C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.column.set_description(column.name());
        self.builtin.description = Some(column.name().into());
        self
    }

    /// Shows `icon` before the value.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.builtin.icon = Some(icon);
        self
    }

    /// Wraps long text onto more lines, rather than keeping it on one.
    pub fn wrap(mut self) -> Self {
        self.builtin.wrap = true;
        self
    }

    /// Wraps long text, and cuts it after `lines` lines.
    pub fn line_clamp(mut self, lines: u8) -> Self {
        self.builtin.line_clamp = Some(lines);
        self.wrap()
    }

    /// Shows a list's items one per line, rather than separated by commas.
    pub fn list(mut self) -> Self
    where
        V: List,
    {
        self.builtin.list = true;
        self
    }

    /// Shows the first `items` items of a list, followed by how many more there are.
    pub fn limit_list(mut self, items: u32) -> Self
    where
        V: List,
    {
        self.builtin.limit_list = Some(items);
        self
    }

    /// Shows `tooltip` on hover or focus of each cell.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.builtin.tooltip = Some(tooltip.into());
        self
    }

    fn to_builtin(&self) -> schema::TextColumn {
        let mut column = self.column.clone();
        if self.builtin.numeric.is_some() {
            column.default_alignment(Alignment::End);
        }
        schema::TextColumn {
            column: column.base(),
            ..self.builtin.clone()
        }
    }
}

column!(TextColumn<V, S>);

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for TextColumn<M, V, S> {
    fn to_schema(&self) -> schema::Column {
        self.to_builtin().into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn state(&self, record: &M) -> Option<Value> {
        self.state.as_ref().map(|state| state(record))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::HasOptions;
    use crate::model_column::fixtures::{Comment, Post, User};
    use crate::options::fixtures::Status;
    use crate::schema::Breakpoint;
    use crate::table::{RelationKey, Table};

    fn schema<V: 'static, S: 'static>(column: TextColumn<Post, V, S>) -> Value {
        serde_json::to_value(column.to_schema()).unwrap()
    }

    #[test]
    fn limit_and_copyable_are_props() {
        let title = schema(TextColumn::new(Post::TITLE).limit(40).copyable());
        assert_eq!(title["component"], json!("TextColumn"));
        assert_eq!((&title["limit"], &title["copyable"]), (&json!(40), &json!(true)));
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
        let status = serde_json::to_value(status.to_schema()).unwrap();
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
                .visible_from(Breakpoint::Md)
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
        assert_eq!(column.state(&Post), Some(json!("Hello")));
        assert!(!column.column().is_sortable());
        assert_eq!(schema(column)["name"], json!("headline"));

        let column = TextColumn::computed("headline", |_: &Post| 1)
            .sortable_by([Post::TITLE])
            .sortable_by([Post::ID]);
        assert!(column.column().is_sortable());
        assert_eq!(column.column().sort_columns(), ["title", "id"]);
        assert_eq!(
            TextColumn::new(Post::TITLE).sortable().column().sort_columns(),
            ["title"]
        );
        assert_eq!(TextColumn::new(Post::TITLE).state(&Post), None);
    }

    /// The keys that `#[halogen::resource]` gives the relation columns below.
    fn relation_keys() -> [RelationKey; 5] {
        [
            RelationKey::new(Post::user, RelationValue::Column("name"), "user__name"),
            RelationKey::new(Post::comments, RelationValue::Count, "comments_count"),
            RelationKey::new(Post::comments, RelationValue::Exists, "comments_exists"),
            RelationKey::new(Post::comments, RelationValue::Sum("votes"), "comments_sum_votes"),
            RelationKey::new(Post::comments, RelationValue::Avg("rating"), "comments_avg_rating"),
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
            ]
        );
        assert_eq!(table.searchable_columns(), ["title", "user__name"]);
        assert_eq!(table.sortable_columns(), ["user__name", "comments_count"]);
        assert_eq!(schema["columns"][4]["alignment"], json!("end"));
    }

    #[test]
    fn a_relation_column_is_named_only_by_its_own_relation_and_value() {
        let keys = [RelationKey::new(Post::user, RelationValue::Count, "user_count")];
        let table = Table::with_relation_keys(keys).columns((TextColumn::count(Post::user),));
        assert_eq!(
            table.iter_columns().map(Column::name).collect::<Vec<_>>(),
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
    fn only_computed_columns_are_computed() {
        assert!(TextColumn::computed("headline", |_: &Post| 1).column().is_computed());
        assert!(!TextColumn::new(Post::TITLE).column().is_computed());
        assert!(!TextColumn::count(Post::comments).column().is_computed());
    }
}
