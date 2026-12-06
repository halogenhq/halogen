use std::marker::PhantomData;

use serde::Serialize;

use crate::model_column::{Boolean, HasRelation, ModelColumn, RelationSource, RelationValue};
use crate::schema::{self, Color, Icon, ValueColor, ValueIcon};
use crate::table::{Aggregated, Column, Stored, TableColumn, column};

/// Shows a column's value as an icon. `V` is the column's value type: a `bool` column shows a check
/// or a cross with [`boolean`](Self::boolean), and any other column the icon that
/// [`icons`](Self::icons) names for its value.
///
/// `S` is where the value comes from: [`Stored`], a model column, as in [`new`](IconColumn::new),
/// or [`Aggregated`], whether a relation relates any record, as in [`exists`](IconColumn::exists),
/// which the table can't sort by.
///
/// ```ignore
/// IconColumn::new(Post::published).boolean()
/// IconColumn::new(Post::status).icons([(Status::Draft, Icon::Pencil), (Status::Published, Icon::Check)])
/// IconColumn::exists(Meetup::agenda_items).label("Agenda")
/// ```
pub struct IconColumn<M, V, S = Stored> {
    column: Column,
    builtin: schema::IconColumn,
    model: PhantomData<fn() -> M>,
    value: PhantomData<fn() -> (V, S)>,
}

impl<M, V> IconColumn<M, V> {
    /// A column of icons that shows `column`, headed by the column's name unless `label` sets another.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(Column::new(column.name()))
    }

    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }
}

impl<M> IconColumn<M, bool, Aggregated> {
    /// Shows whether `relation` relates any record to each record, as a check or a cross, as in
    /// `IconColumn::exists(Meetup::agenda_items)`. The column is [`boolean`](Self::boolean), and the
    /// `table()` of a `#[halogen::resource]` names it after the relation, as in
    /// `agenda_items_exists`. The list loads each page's answers with one more query.
    pub fn exists<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of(Column::relation(RelationSource::of::<R>(RelationValue::Exists))).boolean()
    }
}

impl<M, V, S> IconColumn<M, V, S> {
    fn of(column: Column) -> Self {
        Self {
            column,
            builtin: schema::IconColumn::default(),
            model: PhantomData,
            value: PhantomData,
        }
    }

    /// Shows `true` as a check in the success color and `false` as a cross in the danger color.
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        self.builtin.boolean = true;
        self
    }

    /// The icon of `true`, which also makes the column [`boolean`](Self::boolean).
    pub fn true_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.builtin.true_icon = Some(icon);
        self.boolean()
    }

    /// The icon of `false`, which also makes the column [`boolean`](Self::boolean).
    pub fn false_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.builtin.false_icon = Some(icon);
        self.boolean()
    }

    /// The color of `true`, which also makes the column [`boolean`](Self::boolean).
    pub fn true_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.builtin.true_color = Some(color);
        self.boolean()
    }

    /// The color of `false`, which also makes the column [`boolean`](Self::boolean).
    pub fn false_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.builtin.false_color = Some(color);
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
            let value = self.column.value(value.into());
            self.builtin.icons.retain(|entry| entry.value != value);
            self.builtin.icons.push(ValueIcon { value, icon });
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
            let value = self.column.value(value.into());
            self.builtin.colors.retain(|entry| entry.value != value);
            self.builtin.colors.push(ValueColor { value, color });
        }
        self
    }

    fn to_builtin(&self) -> schema::IconColumn {
        schema::IconColumn {
            column: self.column.base(),
            ..self.builtin.clone()
        }
    }
}

column!(IconColumn<V, S>);

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for IconColumn<M, V, S> {
    fn to_schema(&self) -> schema::Column {
        self.to_builtin().into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{RelationKey, Table};

    fn schema<V: 'static>(column: IconColumn<Post, V>) -> Value {
        serde_json::to_value(column.to_schema()).unwrap()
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
        assert!(table.sortable_columns().is_empty() && table.searchable_columns().is_empty());
    }
}
