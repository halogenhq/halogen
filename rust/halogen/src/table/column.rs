use std::any::{Any, TypeId};
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::entries::PeekSpec;
use crate::form::FileStorage;
use crate::form::translatable::title_locale;
use crate::i18n::Label;
use crate::model_column::{RelationKey, RelationSource, RelationValue};
use crate::resource::BoxAbility;
use crate::schema::{self, Alignment, CardRole, ContainerSize, VerticalAlignment};

/// What every table column shares: the value it shows, its label, whether users can sort, search
/// and hide it, and who sees it. The list query reads it to whitelist sorting and searching.
#[derive(Debug, Clone)]
pub struct Column {
    name: &'static str,
    source: Source,
    label: Option<Label>,
    sortable: bool,
    searchable: bool,
    searchable_individually: bool,
    globally_searched: bool,
    search_columns: Vec<&'static str>,
    toggleable: bool,
    toggled_hidden_by_default: bool,
    alignment: Option<Alignment>,
    width: Option<String>,
    visible_from: Option<ContainerSize>,
    header_tooltip: Option<Label>,
    wrap_header: bool,
    vertical_alignment: Option<VerticalAlignment>,
    grow: bool,
    card: Option<CardRole>,
    hidden: bool,
    // The table isn't generic over the user, so it is checked against the user type that `Table::visible_for` is called
    // with.
    visible_for: Option<Arc<dyn Any + Send + Sync>>,
    sort_columns: Vec<&'static str>,
    description: Option<&'static str>,
    storage: Option<FileStorage>,
    opens_images: bool,
    nulls: Nulls,
    collation: Collation,
    search_folded: bool,
    editable: bool,
    links_related: bool,
    peek: Option<PeekSpec>,
    translatable: bool,
    searches_locale_map: bool,
    // The related model's column that a relationship column shows.
    related: Option<(TypeId, &'static str)>,
}

/// Where a sort puts the records without a value (D41).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Nulls {
    /// Before the others, in both directions.
    First,
    /// After the others, in both directions: the default on every database.
    #[default]
    Last,
}

/// How a sort orders a text column's values (D41).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Collation {
    /// Alphabetically, upper and lower case together: the database's own collation on Postgres,
    /// MySQL and MariaDB, which a UTF-8 database orders by language, and `NOCASE` on SQLite, which
    /// folds the case of ASCII letters only until SQLite folds Unicode (U23). A cursor-paginated
    /// table keeps the database's own collation on SQLite too, which its cursor compares with.
    #[default]
    CaseInsensitive,
    /// By code point, which tells case apart and puts upper case first, as for paths and codes:
    /// `"C"` on Postgres, `utf8mb4_bin` on MySQL and MariaDB, and SQLite's own `BINARY`.
    Binary,
}

#[derive(Debug, Clone, Copy)]
enum Source {
    Attribute,
    Computed,
    Relation(RelationSource),
    JoinRow(TypeId),
}

impl Column {
    pub(crate) fn new(name: &'static str) -> Self {
        Self::of(name, Source::Attribute)
    }

    pub(crate) fn computed(name: &'static str) -> Self {
        Self::of(name, Source::Computed)
    }

    pub(crate) fn relation(source: RelationSource) -> Self {
        let name = match source.value() {
            RelationValue::Column(name)
            | RelationValue::Sum(name)
            | RelationValue::Avg(name)
            | RelationValue::Max(name)
            | RelationValue::Min(name)
            | RelationValue::Trend(name) => name,
            RelationValue::Count => "count",
            RelationValue::Exists => "exists",
        };
        Self::of(name, Source::Relation(source))
    }

    pub(crate) fn join_row<J: 'static>(name: &'static str) -> Self {
        Self::of(name, Source::JoinRow(TypeId::of::<J>()))
    }

    fn of(name: &'static str, source: Source) -> Self {
        Self {
            name,
            source,
            label: None,
            sortable: false,
            searchable: false,
            searchable_individually: false,
            globally_searched: true,
            search_columns: Vec::new(),
            toggleable: false,
            toggled_hidden_by_default: false,
            alignment: None,
            width: None,
            visible_from: None,
            header_tooltip: None,
            wrap_header: false,
            vertical_alignment: None,
            grow: false,
            card: None,
            hidden: false,
            visible_for: None,
            sort_columns: Vec::new(),
            description: None,
            storage: None,
            opens_images: false,
            nulls: Nulls::Last,
            collation: Collation::CaseInsensitive,
            search_folded: true,
            editable: false,
            links_related: false,
            peek: None,
            translatable: false,
            searches_locale_map: false,
            related: None,
        }
    }

    /// The model column the cell shows, which is also the record's key.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The header's text, which defaults to what the panel's catalog calls the column, or else its name in sentence
    /// case.
    pub fn label(&self) -> String {
        self.label
            .as_ref()
            .map_or_else(|| Label::attribute(self.name).text(), Label::text)
    }

    /// Whether the header sorts the table by the column.
    pub(crate) fn is_sortable(&self) -> bool {
        self.sortable
    }

    /// Whether the table's search looks in the column.
    pub(crate) fn is_searchable(&self) -> bool {
        self.searchable && self.globally_searched
    }

    /// Whether the column has a search of its own under its header, `search_columns[name]=..`.
    pub(crate) fn is_searchable_individually(&self) -> bool {
        self.searchable && self.searchable_individually
    }

    /// The model columns that a search of the column looks in: the column itself, or those that a
    /// computed column is `searchable_by`.
    pub fn search_columns(&self) -> Vec<&'static str> {
        if self.search_columns.is_empty() {
            vec![self.name]
        } else {
            self.search_columns.clone()
        }
    }

    /// Whether the table's search ignores case and accents in the column, as it does unless
    /// `without_search_folding` asks for the exact text.
    pub(crate) fn is_search_folded(&self) -> bool {
        self.search_folded
    }

    /// Where a sort by the column puts the records without a value.
    pub fn nulls(&self) -> Nulls {
        self.nulls
    }

    /// How a sort by the column orders text.
    pub fn collation(&self) -> Collation {
        self.collation
    }

    /// Whether the cell writes the record's column, as a `ToggleColumn` or a `SelectColumn` does,
    /// through the column-update endpoint.
    pub(crate) fn is_editable(&self) -> bool {
        self.editable
    }

    /// Whether the cell links to the page of the record that the column's relation relates, as
    /// [`url_to_related`](crate::table::TextColumn::url_to_related) makes it.
    pub(crate) fn links_related(&self) -> bool {
        self.links_related
    }

    /// What the cell shows of its related record in a card, as
    /// [`peek`](crate::table::TextColumn::peek) makes it.
    pub(crate) fn peek(&self) -> Option<&PeekSpec> {
        self.peek.as_ref()
    }

    /// Whether the column shows a translatable column's value in the list's content locale, as
    /// [`translatable`](crate::table::TextColumn::translatable) makes it.
    pub fn is_translatable(&self) -> bool {
        self.translatable
    }

    // A searchable column of a JSON map of locales that isn't translatable, which the boot refuses.
    pub(crate) fn searches_locale_map(&self) -> bool {
        self.searches_locale_map && !self.translatable && self.related.is_none()
    }

    // The JSON map of locales of related records that the column searches, which the panel's driver has to translate.
    pub(crate) fn searched_related_map(&self) -> Option<(TypeId, &'static str)> {
        self.related.filter(|_| self.searches_locale_map)
    }

    // Whether the column shows a related record's column that the panel's driver translates.
    pub(super) async fn shows_related_translation(&self) -> bool {
        match self.related {
            Some((model, column)) => title_locale(model, column).await.is_some(),
            None => false,
        }
    }

    /// Whether the column shows what it computes from the record, rather than one of its attributes.
    pub(crate) fn is_computed(&self) -> bool {
        matches!(self.source, Source::Computed)
    }

    /// Whether the column shows a trend of related records, which the list reads apart from the rows.
    pub(crate) fn is_trend(&self) -> bool {
        matches!(self.source, Source::Relation(source) if matches!(source.value(), RelationValue::Trend(_)))
    }

    /// Whether the column shows how many records a relation relates, or their sum or average.
    pub(crate) fn is_number_of_relation(&self) -> bool {
        matches!(
            self.source,
            Source::Relation(source)
                if matches!(source.value(), RelationValue::Count | RelationValue::Sum(_) | RelationValue::Avg(_))
        )
    }

    /// The `TypeId` of the join row whose column the column shows, for a column of a relation
    /// manager's join row.
    pub fn join_row_type(&self) -> Option<TypeId> {
        match self.source {
            Source::JoinRow(join_row) => Some(join_row),
            _ => None,
        }
    }

    /// Whether the column is left out of every user's table.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Whether the column shows only to the users whom its `visible_for` allows.
    pub(crate) fn has_visibility_check(&self) -> bool {
        self.visible_for.is_some()
    }

    /// The model columns that a sort by this column orders by.
    pub fn sort_columns(&self) -> Vec<&'static str> {
        if self.sort_columns.is_empty() {
            vec![self.name]
        } else {
            self.sort_columns.clone()
        }
    }

    /// The model column whose value the column shows below its own, which the list's records carry
    /// too.
    pub fn description(&self) -> Option<&'static str> {
        self.description
    }

    pub(crate) fn base(&self) -> schema::ColumnBase {
        schema::ColumnBase {
            name: self.name.into(),
            label: self.label(),
            sortable: self.sortable,
            searchable: self.is_searchable(),
            searchable_individually: self.is_searchable_individually(),
            toggleable: self.toggleable,
            toggled_hidden_by_default: self.toggled_hidden_by_default,
            alignment: self.alignment,
            width: self.width.clone(),
            visible_from: self.visible_from,
            header_tooltip: self.header_tooltip.as_ref().map(Label::text),
            wrap_header: self.wrap_header,
            vertical_alignment: self.vertical_alignment,
            grow: self.grow,
            card: self.card,
        }
    }

    pub(crate) fn visible_ability<U: Send + Sync + 'static>(&self) -> Option<&BoxAbility<U>> {
        self.visible_for.as_ref()?.downcast_ref::<BoxAbility<U>>()
    }

    pub(crate) async fn is_visible_for<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<bool> {
        let Some(ability) = &self.visible_for else {
            return Ok(true);
        };
        let ability = ability.downcast_ref::<BoxAbility<U>>().unwrap_or_else(|| {
            panic!(
                "the `visible_for` of the `{}` column checks another user than the panel's `{}`",
                self.name,
                std::any::type_name::<U>()
            )
        });
        Ok(ability.check_viewer(user).await?.allowed())
    }

    #[track_caller]
    pub(crate) fn value(&self, value: impl Serialize) -> Value {
        serde_json::to_value(value)
            .unwrap_or_else(|error| panic!("a value of the `{}` column must serialize to JSON: {error}", self.name))
    }

    pub(crate) fn relation_name(&self) -> Option<&'static str> {
        match self.source {
            Source::Relation(source) => Some(source.name()),
            _ => None,
        }
    }

    #[track_caller]
    pub(crate) fn name_relation(&mut self, keys: &[RelationKey]) {
        let Source::Relation(source) = self.source else {
            return;
        };
        self.name = source.key(keys).unwrap_or_else(|| {
            panic!(
                "a table can't name the relation column of `{}`: write its relation as a path, as in \
                 `TextColumn::count(Post::comments)`, in the `table()` of a `#[halogen::resource]`",
                self.name
            )
        });
    }

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }

    pub(crate) fn set_sortable(&mut self) {
        self.sortable = true;
    }

    pub(crate) fn add_sort_columns(&mut self, columns: impl IntoIterator<Item = &'static str>) {
        self.sortable = true;
        self.sort_columns.extend(columns);
    }

    pub(crate) fn set_searchable(&mut self) {
        self.searchable = true;
    }

    pub(crate) fn add_search_columns(&mut self, columns: impl IntoIterator<Item = &'static str>) {
        self.searchable = true;
        self.search_columns.extend(columns);
    }

    pub(crate) fn set_searchable_individually(&mut self) {
        self.searchable = true;
        self.searchable_individually = true;
    }

    pub(crate) fn set_without_global_search(&mut self) {
        self.globally_searched = false;
    }

    pub(crate) fn set_search_folded(&mut self, folded: bool) {
        self.search_folded = folded;
    }

    pub(crate) fn set_nulls(&mut self, nulls: Nulls) {
        self.nulls = nulls;
    }

    pub(crate) fn set_collation(&mut self, collation: Collation) {
        self.collation = collation;
    }

    pub(crate) fn set_toggleable(&mut self, hidden_by_default: bool) {
        self.toggleable = true;
        self.toggled_hidden_by_default = hidden_by_default;
    }

    pub(crate) fn set_alignment(&mut self, alignment: Alignment) {
        self.alignment = Some(alignment);
    }

    pub(crate) fn default_alignment(&mut self, alignment: Alignment) {
        self.alignment.get_or_insert(alignment);
    }

    pub(crate) fn set_width(&mut self, width: String) {
        self.width = Some(width);
    }

    pub(crate) fn set_visible_from(&mut self, size: ContainerSize) {
        self.visible_from = Some(size);
    }

    pub(crate) fn set_header_tooltip(&mut self, tooltip: Label) {
        self.header_tooltip = Some(tooltip);
    }

    pub(crate) fn set_wrap_header(&mut self) {
        self.wrap_header = true;
    }

    pub(crate) fn set_vertical_alignment(&mut self, alignment: VerticalAlignment) {
        self.vertical_alignment = Some(alignment);
    }

    pub(crate) fn set_card(&mut self, role: CardRole) {
        self.card = Some(role);
    }

    pub(crate) fn set_grow(&mut self) {
        self.grow = true;
    }

    pub(crate) fn set_description(&mut self, column: &'static str) {
        self.description = Some(column);
    }

    pub(crate) fn storage(&self) -> Option<&FileStorage> {
        self.storage.as_ref()
    }

    /// Whether the column's images open over the page.
    pub(crate) fn opens_images(&self) -> bool {
        self.opens_images
    }

    pub(crate) fn set_opens_images(&mut self) {
        self.opens_images = true;
    }

    pub(crate) fn storage_mut(&mut self) -> &mut FileStorage {
        self.storage.get_or_insert_default()
    }

    pub(crate) fn set_hidden(&mut self) {
        self.hidden = true;
    }

    pub(crate) fn set_editable(&mut self) {
        self.editable = true;
    }

    pub(crate) fn set_links_related(&mut self, links: bool) {
        self.links_related = links;
    }

    pub(crate) fn set_peek(&mut self, peek: PeekSpec) {
        self.peek = Some(peek);
    }

    pub(crate) fn set_translatable(&mut self) {
        self.translatable = true;
    }

    pub(crate) fn set_related(&mut self, model: TypeId, column: &'static str) {
        self.related = Some((model, column));
    }

    pub(crate) fn set_searches_locale_map(&mut self) {
        self.searches_locale_map = true;
    }

    pub(crate) fn set_visible_for<U: Send + Sync + 'static>(&mut self, ability: BoxAbility<U>) {
        self.visible_for = Some(Arc::new(ability));
    }
}

// The type must be `$ty<M, $params..>`, whose `spec` has a `column: Column` member. Each type adds `sortable` itself, since a
// computed column sorts by other columns.
macro_rules! column {
    ($ty:ident<$($param:ident),*>) => {
        impl<M, $($param),*> $ty<M, $($param),*> {
            /// Sets the header. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.column.set_label(label.into());
                self
            }

            /// Lets users hide this column.
            pub fn toggleable(mut self) -> Self {
                self.spec.column.set_toggleable(false);
                self
            }

            /// Lets users show this column, which starts hidden. The browser remembers each user's
            /// choice for the panel's resource.
            pub fn toggleable_hidden_by_default(mut self) -> Self {
                self.spec.column.set_toggleable(true);
                self
            }

            /// Leaves the column out of the table: out of its schema, the records the page receives,
            /// and its search, sorts and filters.
            pub fn hidden(mut self) -> Self {
                self.spec.column.set_hidden();
                self
            }

            /// Shows the column only to the users whom `ability` allows, a policy method that takes
            /// no record, as in `PostPolicy::view_cost`. It is checked on each request. To anyone
            /// else, the column is [`hidden`](Self::hidden).
            pub fn visible_for<U, F, K>(mut self, ability: F) -> Self
            where
                U: Send + Sync + 'static,
                F: $crate::IntoAbility<U, (), K>,
                K: 'static,
            {
                self.spec.column.set_visible_for($crate::resource::BoxAbility::new(ability));
                self
            }

            /// Aligns the header and the cells, as in `Alignment::End`.
            pub fn alignment(mut self, alignment: $crate::schema::Alignment) -> Self {
                self.spec.column.set_alignment(alignment);
                self
            }

            /// Sets the column's CSS width, as in `"1%"` or `"12rem"`.
            pub fn width(mut self, width: impl Into<String>) -> Self {
                self.spec.column.set_width(width.into());
                self
            }

            /// Shows the column only once the table's container is `size` wide, as in
            /// `ContainerSize::Xl3`, and hides it in a narrower one.
            pub fn visible_from(mut self, size: $crate::schema::ContainerSize) -> Self {
                self.spec.column.set_visible_from(size);
                self
            }

            /// Makes the column the heading of the record's card, which shows the record where the
            /// table's container is too narrow for its rows. Once a column of the table takes a place
            /// on the card, the card shows only the columns that take one.
            pub fn card_title(mut self) -> Self {
                self.spec.column.set_card($crate::schema::CardRole::Title);
                self
            }

            /// Shows the column as a line of text under the title of the record's card.
            pub fn card_description(mut self) -> Self {
                self.spec.column.set_card($crate::schema::CardRole::Description);
                self
            }

            /// Shows the column as the badge beside the title of the record's card. Of several, the first with
            /// a value takes that place, and the others join the short facts.
            pub fn card_badge(mut self) -> Self {
                self.spec.column.set_card($crate::schema::CardRole::Badge);
                self
            }

            /// Shows the column among the short facts at the foot of the record's card.
            pub fn card_meta(mut self) -> Self {
                self.spec.column.set_card($crate::schema::CardRole::Meta);
                self
            }

            /// Shows `tooltip` on hover or focus of the header.
            pub fn header_tooltip(mut self, tooltip: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.column.set_header_tooltip(tooltip.into());
                self
            }

            /// Wraps the header onto more lines rather than widen the column for it, for a long
            /// label over short values.
            pub fn wrap_header(mut self) -> Self {
                self.spec.column.set_wrap_header();
                self
            }

            /// Sets where the cells' content sits within the height of their rows, as in
            /// `VerticalAlignment::Start` for a column beside one of several lines. It defaults to
            /// the middle.
            pub fn vertical_alignment(mut self, alignment: $crate::schema::VerticalAlignment) -> Self {
                self.spec.column.set_vertical_alignment(alignment);
                self
            }

            /// Lets the column take the width that the other columns leave, in the table's rows and
            /// in a [`Split`]($crate::table::Split) of its columns layout, where the others take
            /// the width of their content.
            pub fn grow(mut self) -> Self {
                self.spec.column.set_grow();
                self
            }

            /// Puts the records without a value first when the table is sorted by this column, in
            /// both directions, with `Nulls::First`. They come last by default, on every database.
            pub fn sort_nulls(mut self, nulls: $crate::table::Nulls) -> Self {
                self.spec.column.set_nulls(nulls);
                self
            }
        }
    };
}

pub(crate) use column;
