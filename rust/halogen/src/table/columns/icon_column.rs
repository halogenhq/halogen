use std::marker::PhantomData;

use laravel::db::Json;
use serde::Serialize;
use serde_json::Value;

use super::CellStates;
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, HasRelation, Marker, ModelColumn, RelationSource, RelationValue};
use crate::options::{EnumColumn, HasColor, HasIcon, HasOptions};
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{self, CellState, Color, Icon, IconSize, ValueColor, ValueIcon, ValueLabel};
use crate::table::{Column, ColumnSpec, Count, Existence, Joined, Stored, Summary, TableColumn, column};

/// Shows a column's value as an icon. `V` is the column's value type: a `bool` column shows a check
/// or a cross with [`boolean`](Self::boolean), and any other column the icon that
/// [`icons`](Self::icons) gives its value, or without `icons`, the icon that the value names, as an
/// [`IconPicker`](crate::form::IconPicker) stores it.
///
/// `S` is where the value comes from: [`Stored`], a model column, as in [`new`](IconColumn::new);
/// [`Listed`], the items of a model column's list, as in [`list`](IconColumn::list), whose type `V`
/// then is; [`Existence`], whether a relation relates any record, as in
/// [`exists`](IconColumn::exists); or [`Joined`], a column of the join row that links each record
/// to a relation manager's owner, as in [`join_row`](IconColumn::join_row). The table can sort by a
/// stored column alone.
///
/// ```ignore
/// IconColumn::new(Post::published).boolean()
/// IconColumn::new(Category::icon)
/// IconColumn::new(Post::status).icons([(Status::Draft, Icon::Pencil), (Status::Published, Icon::Check)])
/// IconColumn::list(Meetup::audiences).icons([(Audience::Students, Icon::GraduationCap)]).size(IconSize::Small)
/// IconColumn::exists(Meetup::agenda_items).label("Agenda")
/// IconColumn::join_row(Beat::lead_editor).boolean()
/// ```
pub struct IconColumn<M, V, S = Stored> {
    spec: IconColumnSpec,
    model: Marker<(M, V, S)>,
}

struct IconColumnSpec {
    column: Column,
    builtin: schema::IconColumn,
    labels: KeyLabels<Value>,
    cells: CellStates,
    summaries: Vec<Summary>,
}

impl<M, V, S> std::fmt::Debug for IconColumn<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("IconColumn").finish_non_exhaustive()
    }
}

/// An [`IconColumn`] of a list, which shows an icon for each of its items: `V` is then the items'
/// type, which [`icons`](IconColumn::icons) and [`colors`](IconColumn::colors) are keyed by.
#[derive(Debug)]
pub enum Listed {}

/// A column type that holds a list, such as `Json<Vec<Audience>>`, whose items
/// [`IconColumn::list`] shows an icon for each of.
#[diagnostic::on_unimplemented(
    message = "an icon list can't show a column of type `{Self}`",
    label = "this column isn't a list",
    note = "`IconColumn::list` takes a `Vec<T>` or `Json<Vec<T>>` column, or an `Option` of one; `IconColumn::new` shows a single value"
)]
pub trait ListItems {
    /// The type of the list's items.
    type Item;
}

impl<T> ListItems for Vec<T> {
    type Item = T;
}

impl<T> ListItems for Json<Vec<T>> {
    type Item = T;
}

impl<L: ListItems> ListItems for Option<L> {
    type Item = L::Item;
}

impl<M, V> IconColumn<M, V> {
    /// A column of icons that shows `column`, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(Column::new(column.name()))
    }

    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Counts the records that have a value in the table's footer, over the page's records and over
    /// all the records that the list's search, filters and tab match, and in each group's row, as
    /// [`TextColumn::summarize`](crate::table::TextColumn::summarize) does. With
    /// [`Count::icons`], it counts the records of each value apart and shows each icon with its
    /// count, as `Count::new().icons()` shows how many meetups stream and how many don't.
    ///
    /// # Panics
    ///
    /// When the column counts its values twice, or counts its icons while
    /// [`icon_with`](Self::icon_with) gives each record its own, so that the panel fails to boot.
    #[track_caller]
    pub fn summarize(mut self, count: Count) -> Self {
        let summary = count.into_summary();
        let name = self.spec.column.name();
        assert!(
            self.spec.summaries.is_empty(),
            "the `{name}` column summarizes its values with two count summaries"
        );
        assert!(
            !(summary.counts_icons() && self.spec.cells.icon.is_some()),
            "the `{name}` column counts its icons, which `icon_with` gives each record: name each value's icon with `icons`"
        );
        self.spec.summaries.push(summary);
        self
    }
}

impl<M, V> IconColumn<M, V, Listed> {
    /// A column that shows an icon for each item of the list that `column` holds, as in
    /// `IconColumn::list(Meetup::audiences).icons([(Audience::Students, Icon::GraduationCap)])`,
    /// whose icons and colors are keyed by the items. The table can't sort by it.
    #[track_caller]
    pub fn list<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: ListItems<Item = V>,
    {
        Self::of(Column::new(column.name()))
    }

    /// Wraps the icons onto more lines, rather than keeping them on one.
    pub fn wrap(mut self) -> Self {
        self.spec.builtin.wrap = true;
        self
    }
}

impl<M> IconColumn<M, bool, Existence> {
    /// Shows whether `relation` relates any record to each record, as a check or a cross, as in
    /// `IconColumn::exists(Meetup::agenda_items)`. The column is [`boolean`](Self::boolean), and the
    /// `table()` of a `#[halogen::resource]` names it after the relation, as in
    /// `agenda_items_exists`. The list loads each page's answers with one more query.
    #[track_caller]
    pub fn exists<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of(Column::relation(RelationSource::of::<R>(RelationValue::Exists))).boolean()
    }
}

impl<M, V> IconColumn<M, V, Joined> {
    /// Shows `column` of the join row that links each record to the owner of the relation manager
    /// whose table holds the column, as in `IconColumn::join_row(Beat::lead_editor).boolean()`, as
    /// [`TextColumn::join_row`](crate::table::TextColumn::join_row) does.
    #[track_caller]
    pub fn join_row<J: 'static>(column: laravel::model::Column<J, V>) -> Self {
        Self::of(Column::join_row::<J>(column.name()))
    }
}

impl<M, V, S> IconColumn<M, V, S> {
    fn of(column: Column) -> Self {
        Self {
            spec: IconColumnSpec {
                column,
                builtin: schema::IconColumn::default(),
                labels: KeyLabels::default(),
                cells: CellStates::default(),
                summaries: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// Sets the size of each icon, as in `IconSize::Small`. It is `IconSize::Large` by default.
    pub fn size(mut self, size: IconSize) -> Self {
        self.spec.builtin.size = Some(size);
        self
    }

    /// Shows the text that `tooltip` gives each record on hover or focus of its cell, or none for
    /// `None`. The list runs it on the server, for each row.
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
        self
    }

    /// Opens the URL of [`url_with`](Self::url_with) in a new tab.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.spec.builtin.open_url_in_new_tab = true;
        self
    }

    /// Colors each record's icons with the color that `color` gives it, in place of the colors by
    /// value. The list runs it on the server, for each row.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.color = Some(RecordFn::new(color));
        self
    }

    /// Shows the icon that `icon` gives each record, in place of the icons by value. The list runs it
    /// on the server, for each row.
    ///
    /// # Panics
    ///
    /// When the column counts its icons, which then can't tell the records by their values, so that
    /// the panel fails to boot.
    #[track_caller]
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Option<Icon> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        assert!(
            !self.spec.summaries.iter().any(Summary::counts_icons),
            "the `{}` column counts its icons, which `icon_with` gives each record: name each value's icon with `icons`",
            self.spec.column.name()
        );
        self.spec.cells.icon = Some(RecordFn::new(icon));
        self
    }

    /// Shows `true` as a check in the success color and `false` as a gray cross.
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.boolean = true;
        self
    }

    /// The icon of `true`, which also makes the column [`boolean`](Self::boolean).
    pub fn true_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.true_icon = Some(icon);
        self.boolean()
    }

    /// The icon of `false`, which also makes the column [`boolean`](Self::boolean).
    pub fn false_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.false_icon = Some(icon);
        self.boolean()
    }

    /// The color of `true`, which also makes the column [`boolean`](Self::boolean).
    pub fn true_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.true_color = Some(color);
        self.boolean()
    }

    /// The color of `false`, which also makes the column [`boolean`](Self::boolean).
    pub fn false_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.false_color = Some(color);
        self.boolean()
    }

    /// Shows each value as an icon, as in `[(Status::Draft, Icon::Pencil)]`. A value without one
    /// shows nothing. A later icon for the same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn icons<K: Into<V>>(mut self, icons: impl IntoIterator<Item = (K, Icon)>) -> Self
    where
        V: Serialize,
    {
        for (value, icon) in icons {
            self.spec.set_icon(value.into(), icon);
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

    /// Colors each value's icon, as in `[(Status::Published, Color::Success)]`. A later color for the
    /// same value replaces the earlier one.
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
            self.spec.set_color(value.into(), color);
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

    /// Names each value's icon, as in `[(true, "Streamed"), (false, "In the room only")]`: the
    /// label shows beside the icon, or on hover and focus of it with
    /// [`icon_only`](Self::icon_only), and assistive technology reads it. A later label for the
    /// same value replaces the earlier one.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn labels<K: Into<V>, L: Into<Label>>(mut self, labels: impl IntoIterator<Item = (K, L)>) -> Self
    where
        V: Serialize,
    {
        for (value, label) in labels {
            self.spec.set_label(value.into(), label.into());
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

    /// Shows each icon alone, with its value's label on hover and focus of it, as a narrow column
    /// needs.
    pub fn icon_only(mut self) -> Self {
        self.spec.builtin.icon_only = true;
        self
    }
}

impl IconColumnSpec {
    #[track_caller]
    fn set_icon(&mut self, value: impl Serialize, icon: Icon) {
        let value = self.column.value(value);
        self.builtin.icons.retain(|entry| entry.value != value);
        self.builtin.icons.push(ValueIcon { value, icon });
    }

    #[track_caller]
    fn set_color(&mut self, value: impl Serialize, color: Color) {
        let value = self.column.value(value);
        self.builtin.colors.retain(|entry| entry.value != value);
        self.builtin.colors.push(ValueColor { value, color });
    }

    #[track_caller]
    fn set_label(&mut self, value: impl Serialize, label: Label) {
        let value = self.column.value(value);
        self.builtin.labels.retain(|entry| entry.value != value);
        let label = self.labels.add(value.clone(), label);
        self.builtin.labels.push(ValueLabel { value, label });
    }

    fn to_builtin(&self) -> schema::IconColumn {
        let mut builtin = schema::IconColumn {
            column: self.column.base(),
            summarizers: self.summaries.iter().map(Summary::to_schema).collect(),
            ..self.builtin.clone()
        };
        self.labels.relabel(&mut builtin.labels);
        builtin
    }
}

column!(IconColumn<V, S>);

impl ColumnSpec for IconColumnSpec {
    fn to_schema(&self) -> schema::Column {
        self.to_builtin().into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<CellState> {
        self.cells.of(record)
    }

    fn has_cell_icons(&self) -> bool {
        self.cells.has_icons()
    }

    fn names_icon(&self) -> bool {
        !self.builtin.boolean && self.builtin.icons.is_empty()
    }

    fn summaries(&self) -> &[Summary] {
        &self.summaries
    }

    fn icon_values(&self) -> Vec<Value> {
        if self.builtin.boolean {
            vec![Value::Bool(true), Value::Bool(false)]
        } else {
            self.builtin.icons.iter().map(|icon| icon.value.clone()).collect()
        }
    }
}

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for IconColumn<M, V, S> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::entries::tests::record;
    use crate::model_column::fixtures::Post;
    use crate::table::{RelationKey, Table};

    fn schema<V: 'static>(column: IconColumn<Post, V>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_boolean_column_names_its_icons_and_colors() {
        let published = schema(IconColumn::new(Post::PUBLISHED).boolean());
        assert_eq!(published["component"], json!("IconColumn"));
        assert_eq!(published["boolean"], json!(true));
        assert!(published.get("trueIcon").is_none() && published.get("falseColor").is_none());

        let published = schema(
            IconColumn::new(Post::PUBLISHED)
                .true_icon(Icon::Eye)
                .false_icon(Icon::EyeOff)
                .true_color(Color::Info)
                .false_color(Color::Gray),
        );
        assert_eq!(published["boolean"], json!(true), "the true and false props imply it");
        assert_eq!(
            (&published["trueIcon"], &published["falseIcon"]),
            (&json!("eye"), &json!("eye-off"))
        );
        assert_eq!(
            (&published["trueColor"], &published["falseColor"]),
            (&json!("info"), &json!("gray"))
        );
    }

    #[test]
    fn icons_and_colors_are_keyed_by_the_columns_values() {
        let title = schema(
            IconColumn::new(Post::TITLE)
                .icons([("draft", Icon::Pencil), ("published", Icon::Check)])
                .icons([("draft", Icon::PencilLine)])
                .colors([("published", Color::Success)]),
        );
        assert!(title.get("boolean").is_none());
        assert_eq!(
            title["icons"],
            json!([{ "value": "published", "icon": "check" }, { "value": "draft", "icon": "pencil-line" }])
        );
        assert_eq!(title["colors"], json!([{ "value": "published", "color": "success" }]));
    }

    #[test]
    fn labels_name_the_icons_beside_them_or_on_hover() {
        let published = schema(
            IconColumn::new(Post::PUBLISHED)
                .boolean()
                .labels([(true, "Live"), (false, "Draft")])
                .labels([(false, "Not live")]),
        );
        assert_eq!(
            published["labels"],
            json!([{ "value": true, "label": "Live" }, { "value": false, "label": "Not live" }])
        );
        assert!(published.get("iconOnly").is_none());
        let title = schema(IconColumn::new(Post::TITLE).labels([("draft", "Draft")]).icon_only());
        assert_eq!(title["iconOnly"], json!(true));
    }

    #[test]
    fn a_list_column_keys_its_icons_by_its_items() {
        let tags = IconColumn::list(Post::TAGS)
            .icons([("rust".to_owned(), Icon::Cog)])
            .colors([("rust".to_owned(), Color::Warning)])
            .size(IconSize::Small)
            .wrap();
        let tags = serde_json::to_value(tags.spec.to_schema()).unwrap();
        assert_eq!(tags["icons"], json!([{ "value": "rust", "icon": "cog" }]));
        assert_eq!(tags["colors"], json!([{ "value": "rust", "color": "warning" }]));
        assert_eq!((&tags["size"], &tags["wrap"]), (&json!("sm"), &json!(true)));
        assert!(!tags["sortable"].as_bool().unwrap());
    }

    #[test]
    fn closures_give_each_cell_its_own_icon_color_and_tooltip() {
        let column = IconColumn::new(Post::PUBLISHED)
            .boolean()
            .icon_with(|_: &Post| Some(Icon::Eye))
            .color_with(|_| None)
            .tooltip_with(|_| "Live".to_owned());
        assert_eq!(
            serde_json::to_value(column.spec.cell_state(&record(&Post))).unwrap(),
            json!({ "icon": "eye", "tooltip": "Live" })
        );
        assert_eq!(IconColumn::new(Post::PUBLISHED).spec.cell_state(&record(&Post)), None);
    }

    #[test]
    fn a_cell_links_only_to_a_scheme_that_the_panel_links_to() {
        let link = |url: &'static str| {
            let column = IconColumn::new(Post::PUBLISHED).url_with(move |_: &Post| Some(url.to_owned()));
            column.spec.cell_state(&record(&Post)).and_then(|state| state.url)
        };
        for url in ["/blog/1", "https://example.com", "mailto:a@b.c"] {
            assert_eq!(link(url).as_deref(), Some(url));
        }
        for url in ["javascript:alert(1)", " JavaScript:alert(1)", "data:text/html,x"] {
            assert_eq!(link(url), None, "{url}");
        }
    }

    #[test]
    fn a_count_of_icons_counts_each_value_that_the_column_draws() {
        let published = IconColumn::new(Post::PUBLISHED)
            .boolean()
            .summarize(Count::new().icons().label("Posts"));
        assert_eq!(
            schema(published)["summarizers"],
            json!([{ "kind": "count", "icons": true, "label": "Posts" }])
        );
        let published = IconColumn::new(Post::PUBLISHED).boolean().summarize(Count::new());
        assert_eq!(published.spec.icon_values(), [json!(true), json!(false)]);
        let title = IconColumn::new(Post::TITLE)
            .summarize(Count::new().icons())
            .icons([("Draft", Icon::Pencil), ("Live", Icon::Eye)]);
        assert_eq!(title.spec.icon_values(), [json!("Draft"), json!("Live")]);
    }

    #[test]
    #[should_panic(expected = "the `title` column counts its icons, which `icon_with` gives each record")]
    fn a_count_of_icons_refuses_the_icons_of_a_closure() {
        let _ = IconColumn::new(Post::TITLE)
            .summarize(Count::new().icons())
            .icon_with(|_: &Post| Some(Icon::Eye));
    }

    #[test]
    #[should_panic(expected = "the `title` column counts its icons, which `icon_with` gives each record")]
    fn a_closures_icons_refuse_a_count_of_icons() {
        let _ = IconColumn::new(Post::TITLE)
            .icon_with(|_: &Post| Some(Icon::Eye))
            .summarize(Count::new().icons());
    }

    #[test]
    fn an_exists_column_is_a_boolean_named_after_its_relation() {
        let keys = [RelationKey::new(
            Post::comments,
            RelationValue::Exists,
            "comments_exists",
        )];
        let table = Table::with_relation_keys(keys).columns((IconColumn::exists(Post::comments)
            .label("Discussed")
            .false_color(Color::Gray),));
        let schema = serde_json::to_value(table.to_schema()).unwrap();
        let column = &schema["columns"][0];
        assert_eq!(
            (&column["component"], &column["name"], &column["label"]),
            (&json!("IconColumn"), &json!("comments_exists"), &json!("Discussed"))
        );
        assert_eq!(
            (&column["boolean"], &column["falseColor"]),
            (&json!(true), &json!("gray"))
        );
        assert!(table.spec.sortable_columns().is_empty() && table.spec.searchable_columns().is_empty());
    }
}
