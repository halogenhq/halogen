use std::any::Any;
use std::marker::PhantomData;
use std::sync::Arc;

use schemars::{JsonSchema, Schema, SchemaGenerator};

use serde::Serialize;
use serde_json::Value;

use crate::action::Input;
use crate::entries::{EntryBase, EntrySpec, entry, entry_component, form_entry};
use crate::form::related::offer_options;
use crate::form::{Field, FileRules, FormValue, HostLayout, LayoutChild, RelatedValue, field};
use crate::i18n::Label;
use crate::model_column::{HoldsValue, Marker, ModelColumn, Searchable};
use crate::resource::engine::plugin_values::PluginValue;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, Custom};
use crate::table::columns::{CellStates, Loader, related_loader};
use crate::table::{Column, ColumnSpec, Computed, HostFilter, Loaded, Stored, TableColumn, column};

/// A form field whose control is a component of the host's asset module, such as a map that picks
/// a location. The component receives `Props` as `props`, and the field's state, the JSON of its
/// [`Value`](Self::Value), which it writes back for the form to decode.
///
/// ```ignore
/// #[derive(Serialize)]
/// pub struct MapPickerProps {
///     pub zoom: u8,
/// }
///
/// pub struct MapPicker;
///
/// impl CustomField for MapPicker {
///     const COMPONENT: &'static str = "MapPicker";
///     type Props = MapPickerProps;
///     type Value = Location;
/// }
///
/// MapPicker::new(Venue::location, MapPickerProps { zoom: 13 }).required()
/// ```
///
/// The field validates and writes like a built-in: its rules, conditions and visibility are the
/// server's, and its value decodes into the column's type.
pub trait CustomField: 'static {
    /// The name that the asset module registers the component under, as in
    /// `registerHalogenComponent('MapPicker', ..)`.
    const COMPONENT: &'static str;

    /// What the component receives besides the field's own props, serialized each time the panel
    /// builds the request's schema, so that a [`Label`] in them reads in the request's locale.
    type Props: Serialize + Send + Sync + 'static;

    /// The value that the component writes, without its `Option`: the field binds to a column of
    /// this type or an `Option` of it, and the component's `.schema.json` describes its JSON under
    /// `$defs`.
    type Value: FormValue;

    /// The field of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its field"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostField<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: FormValue + HoldsValue<Self::Value>,
    {
        HostField {
            spec: HostFieldSpec {
                field: Field::new(column.name(), <C::Value as FormValue>::NULLABLE),
                component: component_name(Self::COMPONENT),
                props: HostProps::new(props),
            },
            model: PhantomData,
        }
    }

    /// A field that keeps its value in rows of its own rather than a column of the model `M`, under
    /// `name`, with `props` for its component: `value` says how it loads, checks and saves it, as a
    /// plugin's media collection does. The value is the JSON of
    /// [`RelatedValue::Value`](crate::form::RelatedValue::Value), the component's value or an `Option`
    /// of it, under `name`, which no column of the model and no other field of the form may have.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn related<M, R>(name: &'static str, props: Self::Props, value: R) -> HostField<M, R::Value>
    where
        M: Any + Send + Sync,
        R: RelatedValue<M>,
        R::Value: FormValue + HoldsValue<Self::Value>,
    {
        let value = Arc::new(value);
        let mut field = Field::new(name, <R::Value as FormValue>::NULLABLE);
        field.set_json_schema(json_schema_of::<R::Value>);
        offer_options(&mut field, &value);
        field.set_related(Arc::new(PluginValue::new(name, value)));
        HostField {
            spec: HostFieldSpec {
                field,
                component: component_name(Self::COMPONENT),
                props: HostProps::new(props),
            },
            model: PhantomData,
        }
    }
}

// A state that doesn't serialize, such as a map with non-string keys, shows nothing.
fn computed_state<M: 'static, V: Serialize>(state: impl Fn(&M) -> V + Send + Sync + 'static) -> RecordFn<Value> {
    RecordFn::new(move |record: &M| serde_json::to_value(state(record)).unwrap_or(Value::Null))
}

fn json_schema_of<T: JsonSchema>() -> Schema {
    SchemaGenerator::default().into_root_schema_for::<T>()
}

/// A table column whose cells are a component of the host's asset module, which receives the
/// cell's value and record, and `Props` as `props`, as [`CustomField`] describes.
pub trait CustomColumn: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the column's own props, serialized as
    /// [`CustomField::Props`] are.
    type Props: Serialize + Send + Sync + 'static;

    /// The value that the component shows, without its `Option`, as [`CustomField::Value`] is.
    type Value;

    /// The column of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its column"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostColumn<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: HoldsValue<Self::Value>,
    {
        HostColumn::of(
            Column::new(column.name()),
            component_name(Self::COMPONENT),
            HostProps::new(props),
            None,
            None,
        )
    }

    /// The column of what `state` computes from each record, under `name`, which also gives the default
    /// label, with `props` for its component. Name it apart from the table's other columns and the
    /// model's attributes.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn computed<M, V>(
        name: &'static str,
        props: Self::Props,
        state: impl Fn(&M) -> V + Send + Sync + 'static,
    ) -> HostColumn<M, V, Computed>
    where
        M: 'static,
        V: Serialize + HoldsValue<Self::Value>,
    {
        HostColumn::of(
            Column::computed(name),
            component_name(Self::COMPONENT),
            HostProps::new(props),
            Some(computed_state(state)),
            None,
        )
    }

    /// The column of what the related value `value` loads for the records of a page, under `name`,
    /// with `props` for its component, as a plugin shows a type of tags on a scale of its own. The component gets the JSON of [`RelatedValue::Value`](crate::form::RelatedValue::Value),
    /// its `Value` or an `Option` of it.
    ///
    /// The column is lazy, as [`TextColumn::related`](crate::table::TextColumn::related)'s is: the
    /// cell shows a placeholder until the table shows and asks for its page's values, which one
    /// [`load`](crate::form::RelatedValue::load) reads. A relation manager's and a table widget's rows,
    /// which carry their lazy values with them, show none. The column loads the values itself, so give
    /// it the field's `visible_for`.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn related<M, R>(name: &'static str, props: Self::Props, value: R) -> HostColumn<M, R::Value, Loaded>
    where
        M: Any + Clone + Send + Sync,
        R: RelatedValue<M>,
        R::Value: HoldsValue<Self::Value>,
    {
        HostColumn::of(
            Column::computed(name),
            component_name(Self::COMPONENT),
            HostProps::new(props),
            None,
            Some(related_loader(value, |value| value)),
        )
    }
}

/// An entry that is a component of the host's asset module, which receives the record's value and
/// `Props` as `props`, as [`CustomField`] describes.
pub trait CustomEntry: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the entry's own props, serialized as
    /// [`CustomField::Props`] are.
    type Props: Serialize + Send + Sync + 'static;

    /// The value that the component shows, without its `Option`, as [`CustomField::Value`] is.
    type Value;

    /// The entry of `column`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its entry"
    )]
    #[track_caller]
    fn new<M, C>(column: C, props: Self::Props) -> HostEntry<M>
    where
        C: ModelColumn<M>,
        C::Value: HoldsValue<Self::Value>,
    {
        HostEntry {
            spec: HostEntrySpec {
                entry: EntryBase::new(column.name()),
                component: component_name(Self::COMPONENT),
                props: HostProps::new(props),
            },
            model: PhantomData,
        }
    }

    /// The entry of what `state` computes from the record, under `name`, which also gives the default
    /// label, with `props` for its component. Name it apart from the form's fields.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn computed<M, V>(
        name: &'static str,
        props: Self::Props,
        state: impl Fn(&M) -> V + Send + Sync + 'static,
    ) -> HostEntry<M>
    where
        M: 'static,
        V: Serialize + HoldsValue<Self::Value>,
    {
        HostEntry {
            spec: HostEntrySpec {
                entry: EntryBase::computed(name, computed_state(state)),
                component: component_name(Self::COMPONENT),
                props: HostProps::new(props),
            },
            model: PhantomData,
        }
    }

    /// The entry of the related value `R` that the form's field `name` keeps in rows of its own, as
    /// [`CustomField::related`] declares it, with `props` for its component, such as the
    /// photos of a gallery: `<PhotoStrip as CustomEntry>::related::<Photos, _>("photos", props)`. The View page loads the value through the field, for a user who sees the field, as
    /// [`TextEntry::related`](crate::entries::TextEntry::related) does, and the component gets the
    /// JSON of [`RelatedValue::Value`](crate::form::RelatedValue::Value), its `Value` or an `Option`
    /// of it.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn related<R, M>(name: &'static str, props: Self::Props) -> HostEntry<M>
    where
        R: RelatedValue<M>,
        R::Value: HoldsValue<Self::Value>,
    {
        HostEntry {
            spec: HostEntrySpec {
                entry: EntryBase::new(name),
                component: component_name(Self::COMPONENT),
                props: HostProps::new(props),
            },
            model: PhantomData,
        }
    }
}

/// A table filter whose control is a component of the host's asset module, such as a map on which
/// the user picks a place and a distance. The component receives `Props` as `props` and the
/// filter's value, and writes back the [`Value`](Self::Value) as an object of its fields, which the list's query string carries as `filter[name][key]=value`.
///
/// ```ignore
/// #[derive(Input, Serialize, Deserialize)]
/// pub struct Near {
///     pub venue: i64,
///     pub km: u32,
/// }
///
/// pub struct VenueRadius;
///
/// impl CustomFilter for VenueRadius {
///     const COMPONENT: &'static str = "VenueRadius";
///     type Props = VenueRadiusProps;
///     type Value = Near;
/// }
///
/// table.filters([VenueRadius::new("near", VenueRadiusProps { zoom: 11 })
///     .label("Near a venue")
///     .query_with(|query: Builder<Meetup>, _user: &User, near: &Near| {
///         query.filter(Meetup::venue_id.eq(near.venue))
///     })])
/// ```
///
/// The filter's `query_with` closure receives the value typed, once it decodes as `Value` does; a
/// value that doesn't leaves the list unfiltered by it, as a
/// [`QueryFilter`](crate::table::QueryFilter)'s form does.
pub trait CustomFilter: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the filter's own props, serialized as
    /// [`CustomField::Props`] are.
    type Props: Serialize + Send + Sync + 'static;

    /// The value that the component writes and the filter's `query_with` closure reads, which
    /// derives [`Input`] as an action's modal does.
    type Value: Input + Sync;

    /// The filter that reads `filter[name]`, with `props` for its component.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    fn new<M>(name: &'static str, props: Self::Props) -> HostFilter<M, Self::Value> {
        HostFilter::new(name, component_name(Self::COMPONENT), HostProps::new(props))
    }
}

/// A layout whose component of the host's asset module draws the components it holds, each of which
/// the panel renders in a slot that the component places, such as a card with a stamp in its corner.
/// The component receives `Props` as `props`, and its children as slots, in their order.
///
/// ```ignore
/// pub struct Postcard;
///
/// impl CustomLayout for Postcard {
///     const COMPONENT: &'static str = "Postcard";
///     type Props = PostcardProps;
/// }
///
/// Postcard::new(PostcardProps { stamp: "Hà Nội".into() }).schema([TextInput::new(Meetup::title)])
/// ```
///
/// Its fields are the form's own, and it shows and hides as a [`Group`](crate::form::Group) does.
pub trait CustomLayout: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives besides the layout's own props, serialized as
    /// [`CustomField::Props`] are.
    type Props: Serialize + Send + Sync + 'static;

    /// The layout, with `props` for its component, in a form or an infolist, which Rust infers from
    /// where it is.
    ///
    /// # Panics
    ///
    /// When `props` doesn't serialize to JSON, so that the panel fails to boot.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the implementing type names the component; `new` builds its layout"
    )]
    #[track_caller]
    fn new<C: LayoutChild + ?Sized>(props: Self::Props) -> HostLayout<C> {
        HostLayout::new(component_name(Self::COMPONENT), HostProps::new(props))
    }
}

/// The field that [`CustomField::new`] makes, of a column of `M` whose type is `V`.
pub struct HostField<M, V> {
    spec: HostFieldSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct HostFieldSpec {
    field: Field,
    component: &'static str,
    props: HostProps,
}

impl<M, V> std::fmt::Debug for HostField<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostField")
            .field("component", &self.spec.component)
            .finish_non_exhaustive()
    }
}

impl<M, V> HostField<M, V> {
    /// Sets the value the create page starts with, which a create also writes when the input
    /// leaves the field out.
    ///
    /// # Panics
    ///
    /// When `value` doesn't serialize to JSON, so that the panel fails to boot.
    #[track_caller]
    pub fn default(mut self, value: impl Into<V>) -> Self
    where
        V: Serialize,
    {
        let value = serde_json::to_value(value.into())
            .unwrap_or_else(|error| panic!("a field's default must serialize to JSON: {error}"));
        self.spec.field.set_default(value);
        self
    }

    /// Gives the component the props that `props` returns for each request, in place of those that
    /// [`new`](CustomField::new) took, such as what the user may do in it. It runs on the server for the user who
    /// opens or saves the form, whom [`user`](crate::user) returns:
    ///
    /// ```ignore
    /// MapPicker::new(Venue::location, MapPickerProps { zoom: 13, movable: false }).props_with(async || {
    ///     let user = halogen::user::<User>().await?;
    ///     Ok(MapPickerProps { zoom: 13, movable: user.is_editor() })
    /// })
    /// ```
    ///
    /// The component's schema describes both. The browser receives them, so check again what the user may do where
    /// the server does it.
    pub fn props_with<F, Fut, P>(mut self, props: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<P>> + Send + 'static,
        P: Serialize,
    {
        self.spec
            .field
            .set_props_with(Arc::new(move || -> BoxFuture<'static, Value> {
                let props = props();
                Box::pin(async move { Ok(serde_json::to_value(props.await?)?) })
            }));
        self
    }

    /// Lets the field upload files through the panel's upload route, each checked against `rules`, such as
    /// `FileRules::new().image().max_size(10_240)`. The component gets an `upload` that sends a file and answers its
    /// token, which the value holds in the file's place, and the field's
    /// [`RelatedValue`](crate::form::RelatedValue) takes the file with [`Check::upload`](crate::form::Check::upload)
    /// and [`Save::upload`](crate::form::Save::upload) as the record saves. In an
    /// action's modal, the action's `handle` takes it with [`Upload::take`](crate::form::Upload::take).
    #[must_use]
    pub fn uploads(mut self, rules: FileRules) -> Self {
        self.spec.field.set_related_uploads(rules);
        self
    }
}

impl HostFieldSpec {
    fn to_builtin(&self) -> schema::CustomField {
        schema::CustomField {
            component: self.component.into(),
            field: self.field.base(),
            custom: Custom::Field,
            props: self.props.value(),
            upload: self.field.related_uploads().map(FileRules::to_schema),
        }
    }
}

field!(HostField<V>, HostFieldSpec);

/// The column that a [`CustomColumn`] makes, of a value of type `V` of the model `M`. `S` is where
/// the value comes from: [`Stored`], a model column, as in [`new`](CustomColumn::new), which the
/// table can sort and search, [`Computed`], a closure's, as in [`computed`](CustomColumn::computed),
/// which it sorts and searches by the columns that you name, or [`Loaded`], a related value, as in
/// [`related`](CustomColumn::related), which it can do neither.
pub struct HostColumn<M, V, S = Stored> {
    spec: HostColumnSpec,
    model: Marker<(M, V, S)>,
}

struct HostColumnSpec {
    column: Column,
    component: &'static str,
    props: HostProps,
    tooltip: Option<Label>,
    description: Option<&'static str>,
    cells: CellStates,
    state: Option<RecordFn<Value>>,
    loader: Option<Loader>,
}

impl<M, V, S> std::fmt::Debug for HostColumn<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostColumn")
            .field("component", &self.spec.component)
            .finish_non_exhaustive()
    }
}

impl<M, V, S> HostColumn<M, V, S> {
    fn of(
        column: Column,
        component: &'static str,
        props: HostProps,
        state: Option<RecordFn<Value>>,
        loader: Option<Loader>,
    ) -> Self {
        Self {
            spec: HostColumnSpec {
                column,
                component,
                props,
                tooltip: None,
                description: None,
                cells: CellStates::default(),
                state,
                loader,
            },
            model: PhantomData,
        }
    }
}

impl<M, V> HostColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Includes this column in the table's search, which ignores case and accents, as a
    /// [`TextColumn`](crate::table::TextColumn)'s does.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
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

    /// Gives the column a search of its own under its header, `search_columns[name]=..`, beside the
    /// table's search. It makes the column searchable.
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

impl<M, V> HostColumn<M, V, Computed> {
    /// Lets users sort the table by this column, which orders the records by `columns`, the model
    /// columns it is computed from, in turn. Call it again to add columns of another type.
    pub fn sortable_by<C: ModelColumn<M>>(mut self, columns: impl IntoIterator<Item = C>) -> Self {
        self.spec
            .column
            .add_sort_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Includes the column in the table's search, which looks in `columns`, the model columns it is
    /// computed from. Call it again to add columns of another type.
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
}

impl<M, V, S> HostColumn<M, V, S> {
    /// Shows `tooltip` on hover or focus of each cell, around the component.
    pub fn tooltip(mut self, tooltip: impl Into<Label>) -> Self {
        self.spec.tooltip = Some(tooltip.into());
        self
    }

    /// Shows the text that `tooltip` gives each record on hover or focus of its cell, or none for
    /// `None`, in place of [`tooltip`](Self::tooltip)'s. The list runs it on the server, for each row.
    pub fn tooltip_with<R: Into<Option<String>>>(mut self, tooltip: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.tooltip = Some(RecordFn::new(move |record: &M| tooltip(record).into()));
        self
    }

    /// Shows the record's value of `column` below the component, smaller and muted.
    pub fn description<C: ModelColumn<M>>(mut self, column: C) -> Self {
        self.spec.column.set_description(column.name());
        self.spec.description = Some(column.name());
        self
    }

    /// Shows the text that `description` gives each record below the component, smaller and muted, in
    /// place of [`description`](Self::description)'s column. The list runs it on the server, for each
    /// row.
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
}

column!(HostColumn<V, S>);

impl ColumnSpec for HostColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::CustomColumn {
            component: self.component.into(),
            column: self.column.base(),
            tooltip: self.tooltip.as_ref().map(Label::text),
            description: self.description.map(Into::into),
            custom: Custom::Column,
            props: self.props.value(),
            lazy: self.loader.is_some(),
        }
        .into()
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

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        self.cells.of(record)
    }

    fn is_lazy(&self) -> bool {
        self.loader.is_some()
    }

    fn load(&self, records: &[ErasedRecord<'_>]) -> Option<BoxFuture<'static, Vec<Value>>> {
        self.loader.as_ref().map(|load| load(records))
    }
}

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for HostColumn<M, V, S> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

/// The entry that [`CustomEntry::new`] makes, of a column of `M`.
pub struct HostEntry<M> {
    spec: HostEntrySpec,
    model: PhantomData<fn() -> M>,
}

struct HostEntrySpec {
    entry: EntryBase,
    component: &'static str,
    props: HostProps,
}

impl<M> std::fmt::Debug for HostEntry<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostEntry")
            .field("component", &self.spec.component)
            .finish_non_exhaustive()
    }
}

impl EntrySpec for HostEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::CustomEntry {
            component: self.component.into(),
            entry: self.entry.to_schema(),
            custom: Custom::Entry,
            props: self.props.value(),
        }
        .into()
    }
}

entry!([] HostEntry<M>);
entry_component!([] HostEntry<M>);
form_entry!([] HostEntry<M>);

#[track_caller]
fn component_name(component: &'static str) -> &'static str {
    assert!(
        !component.trim().is_empty(),
        "a custom component's `COMPONENT` is empty: give it the name that the asset module registers"
    );
    component
}

/// A custom component's props, which serialize each time the panel builds a schema, so that a
/// [`Label`] in them reads in the request's locale.
pub(crate) struct HostProps(Box<dyn Fn() -> Value + Send + Sync>);

impl HostProps {
    /// The props, which serialize once here too, so that props that can't keep the panel from
    /// booting.
    #[track_caller]
    pub(crate) fn new<P: Serialize + Send + Sync + 'static>(props: P) -> Self {
        if let Err(error) = serde_json::to_value(&props) {
            panic!("a custom component's props must serialize to JSON: {error}");
        }
        // They serialized above, and a label's text always does.
        Self(Box::new(move || serde_json::to_value(&props).unwrap_or_default()))
    }

    /// The props' JSON, in the request's locale.
    pub(crate) fn value(&self) -> Value {
        (self.0)()
    }
}
