use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::{EntryBase, EntrySpec, entry, entry_component, form_entry};
use crate::i18n::{KeyLabels, Label};
use crate::model_column::{Boolean, MappedValue, ModelColumn};
use crate::options::{EnumColumn, HasColor, HasIcon, HasOptions};
use crate::resource::RecordFn;
use crate::schema::{self, Color, Icon, IconSize, ValueColor, ValueIcon, ValueLabel};

/// Shows the record's value of a column as an icon, as an [`IconColumn`](crate::table::IconColumn)
/// does. `V` is the column's value type: a `bool` column shows a check or a cross with
/// [`boolean`](Self::boolean), and any other column the icon that [`icons`](Self::icons) gives its
/// value, or without `icons`, the icon that the value names, as an
/// [`IconPicker`](crate::form::IconPicker) stores it.
///
/// ```ignore
/// IconEntry::new(Post::published).boolean()
/// IconEntry::new(Category::icon)
/// IconEntry::new(Post::status).enum_icons().enum_labels().icon_only()
/// ```
///
/// An icon says nothing to a reader who doesn't know what it stands for, so a value's
/// [`labels`](Self::labels) show beside its icon, or with [`icon_only`](Self::icon_only), on hover and
/// focus of it, and name it to assistive technology. A boolean's icons are named "Yes" and "No".
pub struct IconEntry<M, V> {
    spec: IconEntrySpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct IconEntrySpec {
    entry: EntryBase,
    builtin: schema::IconEntry,
    labels: KeyLabels<Value>,
}

impl<M, V> std::fmt::Debug for IconEntry<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("IconEntry").finish_non_exhaustive()
    }
}

impl<M, V> IconEntry<M, V> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            spec: IconEntrySpec {
                entry: EntryBase::new(column.name()),
                builtin: schema::IconEntry::default(),
                labels: KeyLabels::default(),
            },
            model: PhantomData,
        }
    }

    /// Shows `true` as a check in the success color and `false` as a gray cross.
    pub fn boolean(mut self) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.boolean = true;
        self
    }

    /// The icon of `true`, which also makes the entry [`boolean`](Self::boolean).
    pub fn true_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.true_icon = Some(icon);
        self.boolean()
    }

    /// The icon of `false`, which also makes the entry [`boolean`](Self::boolean).
    pub fn false_icon(mut self, icon: Icon) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.false_icon = Some(icon);
        self.boolean()
    }

    /// The color of `true`, which also makes the entry [`boolean`](Self::boolean).
    pub fn true_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.true_color = Some(color);
        self.boolean()
    }

    /// The color of `false`, which also makes the entry [`boolean`](Self::boolean).
    pub fn false_color(mut self, color: Color) -> Self
    where
        V: Boolean,
    {
        self.spec.builtin.false_color = Some(color);
        self.boolean()
    }

    /// Shows each value as an icon, as in `[("draft", Icon::Pencil)]`. A value without one shows
    /// nothing. A later icon for the same value replaces the earlier one.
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

    /// Colors each value's icon, as in `[("published", Color::Success)]`. A later color for the same
    /// value replaces the earlier one.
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

    /// Colors the icon with the color that `color` gives the record, in place of
    /// [`colors`](Self::colors) and a boolean's, which show for `None`.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.entry.set_record_color(RecordFn::new(color));
        self
    }

    /// Shows the icon that `icon` gives the record, in place of [`icons`](Self::icons) and a
    /// boolean's, which show for `None`. It applies in an infolist, as
    /// [`visible_for`](Self::visible_for) does.
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Option<Icon> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.entry.set_record_icon(RecordFn::new(icon));
        self
    }

    /// Names each value's icon, as in `Status::options()`: the label shows beside the icon, or on
    /// hover and focus of it with [`icon_only`](Self::icon_only), and assistive technology reads
    /// it. A later label for the same value replaces the earlier one.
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

    /// Shows the icon alone, with its value's label on hover and focus of it, as a compact entry
    /// beside others.
    pub fn icon_only(mut self) -> Self {
        self.spec.builtin.icon_only = true;
        self
    }

    /// Sets the size of the icon, as in `IconSize::Medium`. It is `IconSize::Large` by default.
    pub fn size(mut self, size: IconSize) -> Self {
        self.spec.builtin.size = Some(size);
        self
    }

    /// Wraps the icons of a list onto more lines, rather than keeping them on one.
    pub fn wrap(mut self) -> Self {
        self.spec.builtin.wrap = true;
        self
    }
}

impl IconEntrySpec {
    #[track_caller]
    fn set_icon(&mut self, value: impl Serialize, icon: Icon) {
        let value = self.json(value);
        self.builtin.icons.retain(|entry| entry.value != value);
        self.builtin.icons.push(ValueIcon { value, icon });
    }

    #[track_caller]
    fn set_color(&mut self, value: impl Serialize, color: Color) {
        let value = self.json(value);
        self.builtin.colors.retain(|entry| entry.value != value);
        self.builtin.colors.push(ValueColor { value, color });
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

impl EntrySpec for IconEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn names_icon(&self) -> bool {
        !self.builtin.boolean && self.builtin.icons.is_empty()
    }

    fn to_builtin(&self) -> schema::Component {
        let mut builtin = schema::IconEntry {
            entry: self.entry.to_schema(),
            ..self.builtin.clone()
        };
        self.labels.relabel(&mut builtin.labels);
        builtin.into()
    }
}

entry!([V] IconEntry<M, V>);
entry_component!([V] IconEntry<M, V>);
form_entry!([V] IconEntry<M, V>);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    fn schema<V>(entry: &IconEntry<Post, V>) -> Value {
        serde_json::to_value(entry.spec.to_builtin()).unwrap()
    }

    #[test]
    fn a_boolean_shows_a_check_or_a_cross() {
        let published = schema(
            &IconEntry::new(Post::PUBLISHED)
                .false_icon(Icon::EyeOff)
                .true_color(Color::Info)
                .label("Live"),
        );
        assert_eq!(
            published,
            json!({
                "component": "IconEntry",
                "name": "published",
                "label": "Live",
                "boolean": true,
                "falseIcon": "eye-off",
                "trueColor": "info",
            })
        );
    }

    #[test]
    fn a_value_shows_its_icon() {
        let title = schema(
            &IconEntry::new(Post::TITLE)
                .icons([("draft", Icon::Pencil), ("draft", Icon::Eye)])
                .colors([("draft", Color::Gray)]),
        );
        assert!(title.get("boolean").is_none());
        assert_eq!(title["icons"], json!([{ "value": "draft", "icon": "eye" }]));
        assert_eq!(title["colors"], json!([{ "value": "draft", "color": "gray" }]));
    }

    #[test]
    fn a_lists_items_have_their_own_icons_colors_and_labels() {
        let tags = schema(
            &IconEntry::new(Post::TAGS)
                .icons([("rust", Icon::Code)])
                .colors([("rust", Color::Info)])
                .labels([("rust", "Rust")]),
        );
        assert_eq!(tags["icons"], json!([{ "value": "rust", "icon": "code" }]));
        assert_eq!(tags["colors"], json!([{ "value": "rust", "color": "info" }]));
        assert_eq!(tags["labels"], json!([{ "value": "rust", "label": "Rust" }]));
    }

    #[test]
    fn an_icon_only_value_keeps_its_label() {
        let title = schema(
            &IconEntry::new(Post::TITLE)
                .icons([("draft", Icon::Pencil)])
                .labels([("draft", "Draft"), ("draft", "In draft")])
                .icon_only()
                .size(IconSize::Medium)
                .wrap(),
        );
        assert_eq!(title["labels"], json!([{ "value": "draft", "label": "In draft" }]));
        assert_eq!(
            (&title["iconOnly"], &title["size"], &title["wrap"]),
            (&json!(true), &json!("md"), &json!(true))
        );
    }
}
