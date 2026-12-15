//! The create and edit form of a resource, built from fields bound to typed model columns.

mod actions;
mod defaults;
mod expr;
pub(crate) mod field;
pub(crate) mod fields;
mod form_data;
pub(crate) mod input;
pub(crate) mod json_schema;
mod layouts;
pub(crate) mod live;
pub(crate) mod options;
mod rules;
pub(crate) mod state;
mod text;

pub use actions::FormActions;
pub use defaults::FormDefaults;
pub(crate) use expr::FieldStates;
pub use expr::{Expression, FieldRef, IntoOperand, Ordered, TextOperand, field};
pub use field::Field;
pub(crate) use field::{OPERATIONS, derived, field, trimmed};
pub use fields::builder::{Block, BlockList, Blocks, Builder};
pub use fields::checkbox::Checkbox;
pub use fields::checkbox_list::CheckboxList;
pub use fields::code_editor::CodeEditor;
pub use fields::color_picker::ColorPicker;
pub use fields::date_range_picker::DateRangePicker;
pub use fields::date_time_picker::{Date, DatePicker, DateTimePicker};
pub use fields::file_upload::{FileRules, FileUpload, FileVisibility, StoredFiles};
pub(crate) use fields::file_upload::{
    FileStorage, TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, UploadTarget, disk, file_urls, has_uploads, is_older_than,
    keep_upload, pending_upload_bytes, store_files, upload_rules,
};
pub use fields::hidden::Hidden;
pub use fields::key_value::KeyValue;
pub use fields::markdown_editor::MarkdownEditor;
pub use fields::one_time_code_input::OneTimeCodeInput;
pub use fields::radio::Radio;
pub use fields::relation::OPTIONS_LIMIT;
pub(crate) use fields::relation::option_of;
pub(crate) use fields::relation::relation_name;
pub use fields::repeater::{ItemList, MAX_ITEMS_FOR_PROCESSING, Repeater, TableColumn};
pub(crate) use fields::repeater::{format_items, item_fields, item_form_fields, located};
pub use fields::repeater_relationship::{
    Child, ChildHook, ChildMoment, ChildPolicy, ChildWrite, ChildWrites, Children, HasMany, ItemKeys,
    kept_children_error,
};
pub(crate) use fields::rich_editor::sanitize_html;
pub use fields::rich_editor::{
    RichEditor, RichEditorNode, RichEditorPlugin, TextColor, ToolbarButtonGroup, ToolbarItem,
};
pub use fields::select::{ParentValue, Parents, SearchResults, Select};
pub(crate) use fields::select::{item_search_result_labels, search_result_labels, search_results};
pub use fields::slider::Slider;
pub use fields::tags_input::TagsInput;
pub use fields::text_input::{InputMask, Masked, Money, Pattern, TextInput, TextInputDefault, Unmasked};
pub use fields::textarea::Textarea;
pub use fields::time_picker::TimePicker;
pub use fields::toggle::Toggle;
pub use fields::toggle_buttons::{Tipped, ToggleButtons, Untipped};
pub use fields::tree_select::TreeSelect;
pub use form_data::{FormData, IntoInput};
pub(crate) use input::{FormInput, save_alone, to_wire};
pub use input::{FormValue, List};
pub use layouts::ai_access::AiAccess;
pub(crate) use layouts::ai_access::places_ai_access;
pub use layouts::callout::Callout;
pub use layouts::custom::HostLayout;
pub use layouts::empty_state::EmptyState;
pub use layouts::fieldset::Fieldset;
pub use layouts::flex::Flex;
pub use layouts::fused_group::FusedGroup;
pub use layouts::grid::Grid;
pub use layouts::group::Group;
pub use layouts::prime;
pub use layouts::section::{Section, SectionFooter, SectionHeader};
pub use layouts::tabs::{Tab, Tabs};
pub use layouts::wizard::{Step, Wizard};
pub(crate) use layouts::{LayoutChild, RecordCheck, Shown, hide_within};
pub(crate) use rules::attribute;
pub use rules::resource::{Rule, Rules};
pub use rules::{RuleKind, SchemaError};
pub use state::{FormState, StateUpdated};
pub(crate) use state::{hydrate_extra_inputs, update_state};
pub use text::{Slot, Text};

use std::any::Any;
use std::collections::BTreeMap;

use schemars::Schema;
use serde_json::{Map, Value};

use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, entry_states};
use crate::form::field::FieldAbility;
use crate::schema::{self, Visibility};
pub use crate::schema::{
    ActionSize, AspectRatio, Autocapitalize, Autocomplete, ColorFormat, ColumnSpan, Columns, ContainerSize, Derive,
    GridDirection, ImageDimensions, Language, MarkdownEditorTool, Operation, PanelLayout, Responsive, RichEditorTool,
    SplitKey, Width,
};

/// A component of a `Form<M>`: a field, an entry, or a layout that holds them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a component of a `Form<{M}>`",
    label = "this component isn't bound to a column of `{M}`",
    note = "a form's fields take its own model's columns, as in `TextInput::new(Post::title)` in a `Form<Post>`"
)]
pub trait FormComponent<M>: Send + Sync + 'static {
    /// The field's or layout's schema.
    fn to_schema(&self) -> schema::Component;

    /// The component as one user may see it, by their `access`: without the fields hidden from
    /// them, and with those they may not change read-only. `None` when it hides the component.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let _ = access;
        Some(self.to_schema())
    }

    /// The fields the component writes: the field itself, or a layout's fields.
    fn fields(&self) -> Vec<&Field>;

    /// Hides the component wherever `layout`, the visibility of a layout that holds it, hides that
    /// layout, so that a field it hides submits nothing there, and the server neither validates nor
    /// writes it.
    fn hide_with(&mut self, layout: &Visibility);

    /// The entries the component shows: the entry itself, or a layout's entries.
    fn entries(&self) -> Vec<&dyn Entry<M>> {
        Vec::new()
    }

    /// The form actions the component shows: a field's, a row's of [`FormActions`], or a layout's.
    fn form_actions(&self) -> Vec<&FormActionEntry> {
        Vec::new()
    }

    /// The `visible_for` of each layout in the component, the component itself included, with the
    /// fields that it hides from the users it denies.
    fn restrictions(&self) -> Vec<Restriction<'_>> {
        Vec::new()
    }

    /// The steps of the wizards in the component: a wizard's own, or a layout's.
    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        Vec::new()
    }
}

/// A layout's `visible_for`, with the fields that it hides from the users it denies, which
/// [`FormComponent::restrictions`] gives.
pub struct Restriction<'a> {
    pub(crate) ability: &'a FieldAbility,
    pub(crate) fields: Vec<&'a Field>,
}

impl<'a> std::fmt::Debug for Restriction<'a> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Restriction").finish_non_exhaustive()
    }
}

impl<M: 'static> FormComponent<M> for Box<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        (**self).to_schema()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        (**self).to_schema_for(access)
    }

    fn fields(&self) -> Vec<&Field> {
        (**self).fields()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        (**self).hide_with(layout);
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        (**self).entries()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        (**self).form_actions()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        (**self).restrictions()
    }

    fn steps(&self) -> Vec<&Step<dyn FormComponent<M>>> {
        (**self).steps()
    }
}

/// The create and edit form of the model `M`.
///
/// ```ignore
/// Form::new().components((
///     TextInput::new(User::name).required(),
///     TextInput::new(User::password).password().required().hidden_on(Operation::Edit),
/// ))
/// ```
pub struct Form<M> {
    columns: Responsive<u8>,
    max_width: Option<Width>,
    table_of_contents: bool,
    components: Vec<Box<dyn FormComponent<M>>>,
    disabled_when: Option<schema::Expr>,
}

impl<M> std::fmt::Debug for Form<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Form")
            .field("table_of_contents", &self.table_of_contents)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> Form<M> {
    /// A form with no fields.
    pub fn new() -> Self {
        Self {
            columns: schema::Columns::from(2).into_responsive(),
            max_width: None,
            table_of_contents: false,
            components: Vec::new(),
            disabled_when: None,
        }
    }

    /// Bounds the form's width, as in `max_width(Width::FourExtraLarge)` for a short form whose
    /// fields would otherwise stretch across a wide screen. Without it, the form fills the page's
    /// content width, as its relation managers do.
    pub fn max_width(mut self, width: Width) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Lists the headings of the form's sections that show above them, as links that jump to each
    /// one, for a long form such as an article's.
    pub fn table_of_contents(mut self) -> Self {
        self.table_of_contents = true;
        self
    }

    /// Disables the whole form while `expression` holds over the record that the edit page opens, as
    /// in `disabled_when(field(Issue::status).eq(IssueStatus::Sent))`: the page shows every field
    /// read-only, and an update writes none of them. The create page, which has no record yet, never
    /// disables it. A resource's `form_locked` does the same with a reason that the page shows.
    pub fn disabled_when(mut self, expression: Expression<M>) -> Self {
        self.disabled_when = Some(expression.into());
        self
    }

    /// Whether the form's `disabled_when` holds over `record`, the stored record that the edit page
    /// opens.
    pub fn is_disabled_for(&self, record: &Map<String, Value>) -> bool {
        self.disabled_when.as_ref().is_some_and(|expr| expr.evaluate(record))
    }

    /// Adds components after the ones the form already has. Pass a tuple of up to 32 to mix
    /// component types, or an array or `Vec` of one type.
    pub fn components(mut self, components: impl IntoComponents<dyn FormComponent<M>>) -> Self {
        self.components.extend(components.into_components());
        self
    }

    /// Sets the columns that the form lays its components out in: a number, of which the container
    /// shows as many as keep 14rem each, or [`Responsive`] of them, and as many of two as fit unless
    /// set. Each component spans all of them unless it sets its `column_span`.
    ///
    /// ```ignore
    /// form.columns(Responsive::default().from(ContainerSize::Md, 2).from(ContainerSize::Xl, 3))
    /// ```
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = columns.into().into_responsive();
        self
    }

    /// Every field of the form, in order, including those inside layouts.
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.components.iter().flat_map(|component| component.fields())
    }

    /// Every form action of the form, in order, on its fields and in its rows of [`FormActions`].
    pub fn actions(&self) -> impl Iterator<Item = &FormActionEntry> {
        self.components.iter().flat_map(|component| component.form_actions())
    }

    /// Every step of the form's wizards, in order.
    pub(crate) fn steps(&self) -> impl Iterator<Item = &Step<dyn FormComponent<M>>> {
        self.components.iter().flat_map(|component| component.steps())
    }

    /// What the entries shown on `operation`'s page show of `record`: their values, which the page
    /// receives in the record, and their URLs. `attributes` is the record as its model serializes it.
    ///
    /// # Errors
    ///
    /// When an entry's state fails.
    pub fn entry_states(
        &self,
        operation: Operation,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<schema::EntryStates> {
        let entries = self.components.iter().flat_map(|component| component.entries());
        entry_states(entries, operation, record, attributes)
    }

    /// The names of the form's entries, including those inside layouts.
    pub(crate) fn entry_names(&self) -> impl Iterator<Item = &'static str> {
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .map(|entry| entry.name())
    }

    /// The columns that `operation` may write: the fields that its page shows, neither disabled nor
    /// read-only, and not extra inputs. A request may write fewer: those that a user may change, and that no
    /// expression hides or disables.
    pub fn writable(&self, operation: Operation) -> Vec<&'static str> {
        self.fields()
            .filter(|field| field.is_writable_on(operation) && !field.is_extra_input())
            .map(Field::name)
            .collect()
    }

    /// The JSON Schema 2020-12 of the input that `operation` writes for a user with `access`, which a
    /// client that writes without the panel's pages, such as an MCP client, fills in: an object of
    /// the fields that `operation`'s page lets them change, each by [`Field::json_schema`], extra
    /// inputs among them, closed to any other key, and requiring those that the page requires.
    /// `FieldAccess::default()` gives every user's shape.
    ///
    /// It leaves out what such a client can't send: a file upload, which
    /// [`required_uploads`](Self::required_uploads) names when the page requires it, a current
    /// password, and a field that the server fills on create.
    pub fn json_schema(&self, operation: Operation, access: &FieldAccess) -> Schema {
        self.object_json_schema(operation, access, true)
    }

    /// [`json_schema`](Self::json_schema), closed to other keys when `closed`, which a list's item
    /// isn't, since a has-many repeater's item holds its record's key too.
    pub(crate) fn object_json_schema(&self, operation: Operation, access: &FieldAccess, closed: bool) -> Schema {
        fields_json_schema(self.fields(), operation, access, closed)
    }

    /// The file uploads that `operation`'s page requires of a user with `access`, which
    /// [`json_schema`](Self::json_schema) leaves out, so that a client that writes without the
    /// panel's pages can't make that write.
    pub fn required_uploads(&self, operation: Operation, access: &FieldAccess) -> Vec<&'static str> {
        self.fillable(operation, access)
            .filter(|field| field.is_file_upload() && field.is_required_on(operation))
            .map(Field::name)
            .collect()
    }

    /// The fields that `operation`'s page lets a user with `access` change, but a current password
    /// and a field that the server fills on create.
    fn fillable<'a>(&'a self, operation: Operation, access: &'a FieldAccess) -> impl Iterator<Item = &'a Field> {
        fillable(self.fields(), operation, access)
    }

    /// The input that `operation` writes, as [`resolve`](Self::resolve) keeps it.
    #[cfg(test)]
    pub(crate) fn dehydrate(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<Map<String, Value>> {
        Ok(self.resolve(operation, input, record, &FieldAccess::default(), &[])?.1)
    }

    /// What `user` may do with the fields, by the policy methods of their `visible_for` and
    /// `editable_for` called with `user`, and the values their `default_with` starts `user`'s create
    /// page with.
    pub async fn access<U: Send + Sync + 'static>(&self, user: &U) -> laravel::Result<FieldAccess> {
        self.access_of(user).await
    }

    /// [`access`](Self::access) for a user of any type, with what they may do with the fields of each
    /// list's items.
    pub(crate) async fn access_of(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<FieldAccess> {
        let mut access = FieldAccess::default();
        for restriction in self.components.iter().flat_map(|component| component.restrictions()) {
            if restriction.ability.allows(Some(user)).await? {
                continue;
            }
            access.denied.push(restriction.ability.clone());
            for field in restriction.fields {
                if !access.hidden.contains(&field.name()) {
                    access.hidden.push(field.name());
                }
            }
        }
        for field in self.fields() {
            if access.is_hidden(field.name()) {
                continue;
            }
            if !field.is_visible_for(user).await? {
                access.hidden.push(field.name());
                continue;
            }
            if !field.is_editable_by(user).await? {
                access.read_only.push(field.name());
            }
            if let Some(default) = field.hydrated_default(user)? {
                access.defaults.insert(field.name(), default);
            }
            if let Some(items) = field.items() {
                items.access(field, user, &mut access).await?;
            }
        }
        Ok(access)
    }

    /// The record as the edit and View pages show it: each field's value after its
    /// `after_state_hydrated` and `format_state`, and each item of a repeater after its own fields'.
    /// A field that the record leaves out, such as a password, stays out.
    ///
    /// # Errors
    ///
    /// A `413` when a repeater holds more items than it processes, and a `500` when an
    /// `after_state_hydrated` hook can't read its field's value.
    pub fn format_states(&self, mut record: Value) -> laravel::Result<Value> {
        if let Value::Object(attributes) = &mut record {
            for field in self.fields() {
                if let Some(value) = attributes.get_mut(field.name()) {
                    *value = field.hydrate_state(format_items(field, value.take())?)?;
                }
            }
        }
        Ok(record)
    }

    /// The form's schema.
    pub fn to_schema(&self) -> schema::Form {
        self.to_schema_for(&FieldAccess::default())
    }

    /// The form as one user may see it, by their `access` (see [`FormComponent::to_schema_for`]).
    pub fn to_schema_for(&self, access: &FieldAccess) -> schema::Form {
        schema::Form {
            columns: self.columns,
            max_width: self.max_width,
            table_of_contents: self.table_of_contents,
            locked: false,
            components: self
                .components
                .iter()
                .filter_map(|component| component.to_schema_for(access))
                .collect(),
        }
    }

    /// The form as `user` may see it, and what they may do with its fields, which
    /// [`ResourceSchema::form_for`](crate::ResourceSchema::form_for) returns.
    pub async fn schema_for<U: Send + Sync + 'static>(&self, user: &U) -> laravel::Result<(schema::Form, FieldAccess)> {
        let access = self.access(user).await?;
        Ok((self.to_schema_for(&access), access))
    }
}

/// [`Form::json_schema`] of the form whose fields are `fields`, as a resource's schema hands them
/// out without the form's type, closed to other keys when `closed`.
pub(crate) fn fields_json_schema<'a>(
    fields: impl Iterator<Item = &'a Field>,
    operation: Operation,
    access: &'a FieldAccess,
    closed: bool,
) -> Schema {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for field in fillable(fields, operation, access).filter(|field| !field.is_file_upload()) {
        properties.insert(field.name().into(), field.json_schema_for(operation, access).to_value());
        if field.is_required_on(operation) {
            required.push(field.name());
        }
    }
    json_schema::object(properties, required, closed)
}

/// Those of `fields` that `operation`'s page lets a user with `access` change, but a current
/// password and a field that the server fills on create.
fn fillable<'a>(
    fields: impl Iterator<Item = &'a Field>,
    operation: Operation,
    access: &'a FieldAccess,
) -> impl Iterator<Item = &'a Field> {
    fields.filter(move |field| {
        field.is_writable_on(operation)
            && !access.is_hidden(field.name())
            && !access.is_read_only(field.name())
            && !field.is_current_password()
            && !field.is_filled_on_create()
    })
}

/// What one user may do with a form's fields, as [`Form::access`] finds it: the fields that
/// `visible_for` hides from them, their own or a layout's, and those that `editable_for` keeps them
/// from changing. The pages leave the hidden ones out, with the layouts whose `visible_for` denies
/// the user, and show the others read-only. The server neither validates nor writes either. It also
/// holds the values that `default_with` starts their create page with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldAccess {
    hidden: Vec<&'static str>,
    read_only: Vec<&'static str>,
    defaults: BTreeMap<&'static str, Value>,
    /// The `visible_for` of the layouts that the user may not see.
    denied: Vec<FieldAbility>,
    /// The relationship selects whose option forms the user may open, with whether they may create
    /// a related record and edit the chosen one, which the related model's resource allows.
    option_forms: BTreeMap<&'static str, OptionFormGrant>,
    /// What the user may do with the fields of each list's items, by the list's name, or for a
    /// builder's blocks of a type, the list's name and the type, as `sections.sponsor`.
    items: BTreeMap<String, FieldAccess>,
}

/// What a relationship select's option forms let one user do, which the related model's resource
/// decides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OptionFormGrant {
    /// Whether the user may create a related record from the select.
    pub create: bool,
    /// Whether the user may edit the chosen related record from the select.
    pub edit: bool,
}

impl FieldAccess {
    /// Whether the layout `visible_for` this ability is hidden from the user.
    fn is_denied(&self, ability: &FieldAbility) -> bool {
        self.denied.contains(ability)
    }

    /// Whether the page leaves out the field `field`.
    pub fn is_hidden(&self, field: &str) -> bool {
        self.hidden.contains(&field)
    }

    /// Whether the page shows the field `field` and writes none of it.
    pub fn is_read_only(&self, field: &str) -> bool {
        self.read_only.contains(&field)
    }

    /// Whether the user may not write the field: it is hidden from them, or read-only.
    pub fn is_locked(&self, field: &str) -> bool {
        self.is_hidden(field) || self.is_read_only(field)
    }

    /// What the user may do with the fields of the items of the list `items`, such as `speakers`, or
    /// of a builder's blocks of one type, as `sections.sponsor`: anything, when no policy of theirs
    /// denies the user.
    pub fn items(&self, items: &str) -> &FieldAccess {
        static ANYTHING: std::sync::LazyLock<FieldAccess> = std::sync::LazyLock::new(FieldAccess::default);
        self.items.get(items).unwrap_or(&ANYTHING)
    }

    /// The value that the field's `default_with`, or the create page's URL, starts the user's create
    /// page with.
    pub fn default_of(&self, field: &str) -> Option<&Value> {
        self.defaults.get(field)
    }

    /// What the option forms of the relationship select `field` let the user do.
    pub fn option_form(&self, field: &str) -> OptionFormGrant {
        self.option_forms.get(field).copied().unwrap_or_default()
    }

    /// Lets the user open the option forms of the relationship select `field` as `grant` says.
    pub(crate) fn grant_option_form(&mut self, field: &'static str, grant: OptionFormGrant) {
        self.option_forms.insert(field, grant);
    }

    /// Marks the option forms that the user may open on the props of the field `field`.
    pub(crate) fn show_option_forms(&self, field: &str, props: &mut Map<String, Value>) {
        let grant = self.option_form(field);
        for (key, granted) in [("createOptionForm", grant.create), ("editOptionForm", grant.edit)] {
            if granted {
                props.insert(key.into(), Value::Bool(true));
            }
        }
    }

    /// Starts the user's create page with `value` for the field `field`, which the create page's URL
    /// asks for.
    pub(crate) fn fill(&mut self, field: &'static str, value: Value) {
        self.defaults.insert(field, value);
    }

    /// The values that the fields' `default_with`, or the create page's URL, start the user's create
    /// page with, by field.
    pub fn defaults(&self) -> Map<String, Value> {
        self.defaults
            .iter()
            .map(|(field, value)| ((*field).to_owned(), value.clone()))
            .collect()
    }

    /// Keeps the user from writing any field of `form` other than `fields`, as a section's save
    /// writes its own alone.
    pub(crate) fn lock_others<M: 'static>(&mut self, form: &Form<M>, fields: &[String]) {
        for field in form.fields() {
            if !fields.iter().any(|name| name == field.name()) && !self.read_only.contains(&field.name()) {
                self.read_only.push(field.name());
            }
        }
    }

    /// `value`, a value of the field `field`, without the values of its items' fields that the user
    /// may not see, or null when the field itself is hidden from them.
    pub(crate) fn shown_value(&self, field: &str, value: Value) -> Value {
        let mut record = Map::from_iter([(field.to_owned(), value)]);
        self.hide_in(&mut record);
        record.remove(field).unwrap_or_default()
    }

    /// Removes the hidden fields' values from `record`, such as the record of an edit page.
    pub fn hide_in(&self, record: &mut Map<String, Value>) {
        for field in &self.hidden {
            record.remove(*field);
        }
        for (items, access) in &self.items {
            let (list, block) = match items.split_once('.') {
                Some((list, block)) => (list, Some(block)),
                None => (items.as_str(), None),
            };
            let Some(Value::Array(list)) = record.get_mut(list) else {
                continue;
            };
            for item in list.iter_mut().filter_map(Value::as_object_mut) {
                let values = match block {
                    None => Some(item),
                    Some(block) if item.get("type").and_then(Value::as_str) == Some(block) => {
                        item.get_mut("data").and_then(Value::as_object_mut)
                    }
                    Some(_) => None,
                };
                if let Some(values) = values {
                    access.hide_in(values);
                }
            }
        }
    }
}

#[cfg(test)]
impl FieldAccess {
    /// What a user may do who may not see `fields` within the items of each list of `items`, such
    /// as `members`, or of a builder's blocks of one type, as `sections.sponsor`.
    pub(crate) fn hiding_item_fields(items: &[&str], fields: &[&'static str]) -> Self {
        let hidden = || Self {
            hidden: fields.to_vec(),
            ..Self::default()
        };
        Self {
            items: items.iter().map(|items| ((*items).to_owned(), hidden())).collect(),
            ..Self::default()
        }
    }
}

impl<M: 'static> Default for Form<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// Components that [`Form::components`], [`Infolist::components`](crate::entries::Infolist::components)
/// and a layout's `schema` accept as boxed `C`s, such as `dyn FormComponent<M>`: a tuple of up to
/// 32 components, or an array or `Vec` of one component type.
///
/// Each shape has an implementation of its own, which Rust picks by the list's type alone, so that
/// a component bound to another model is an error at that component rather than at the list.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of components for this form or infolist",
    label = "expected a tuple, array or `Vec` of components bound to its model: fields, entries and layouts in a form, \
             entries and layouts in an infolist",
    note = "write the components as a tuple to mix types: `(TextInput::new(Post::title), Toggle::new(Post::published))`",
    note = "a tuple holds up to 32 components: call `.components(..)` or `.schema(..)` again with the rest"
)]
pub trait IntoComponents<C: ?Sized> {
    /// The components, boxed.
    fn into_components(self) -> Vec<Box<C>>;
}

impl<M: 'static, C: FormComponent<M>, const N: usize> IntoComponents<dyn FormComponent<M>> for [C; N] {
    fn into_components(self) -> Vec<Box<dyn FormComponent<M>>> {
        Vec::from(self).into_components()
    }
}

impl<M: 'static, C: FormComponent<M>> IntoComponents<dyn FormComponent<M>> for Vec<C> {
    fn into_components(self) -> Vec<Box<dyn FormComponent<M>>> {
        self.into_iter()
            .map(|component| Box::new(component) as Box<dyn FormComponent<M>>)
            .collect()
    }
}

macro_rules! tuple_components {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: FormComponent<M>),+> IntoComponents<dyn FormComponent<M>> for ($($c,)+) {
            fn into_components(self) -> Vec<Box<dyn FormComponent<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }
    };
}

/// Calls `$m!` for every tuple arity from 1 to 32, with the type parameters `T1` to `T32`.
macro_rules! tuples {
    ($m:ident) => {
        $crate::form::tuples!(@ $m [T1] [
            T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14 T15 T16 T17 T18 T19 T20 T21 T22 T23 T24 T25 T26 T27
            T28 T29 T30 T31 T32
        ]);
    };
    (@ $m:ident [$($done:ident)+] []) => {
        $m!($($done),+);
    };
    (@ $m:ident [$($done:ident)+] [$next:ident $($rest:ident)*]) => {
        $m!($($done),+);
        $crate::form::tuples!(@ $m [$($done)+ $next] [$($rest)*]);
    };
}

pub(crate) use tuples;

tuples!(tuple_components);

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::time::civil;
    use laravel::validation::Rule;
    use serde_json::{Value, json};

    use super::*;
    use crate::Icon;
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    struct Editor {
        admin: bool,
    }

    fn is_admin(editor: &Editor) -> bool {
        editor.admin
    }

    async fn never(_: &Editor) -> laravel::Result<bool> {
        Ok(false)
    }

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .placeholder("Hello")
                .helper_text("Shown in lists")
                .rule(Rule::max_length(255)),
            Textarea::new(Post::BODY).label("Content").column_span_full(),
            TextInput::new(Post::SECRET).password().hidden_on(Operation::Edit),
            Toggle::new(Post::PUBLISHED).column_span(1),
            DateTimePicker::new(Post::PUBLISHED_AT),
            Select::relationship(Post::ID, Post::TITLE),
        ))
    }

    #[test]
    fn fields_serialize_to_open_components() {
        let schema = serde_json::to_value(form().to_schema()).unwrap();
        assert_eq!(
            schema["components"][0],
            json!({
                "component": "TextInput",
                "name": "title",
                "label": "Title",
                "required": true,
                "placeholder": "Hello",
                "helperText": "Shown in lists",
            })
        );
        assert_eq!(schema["components"][1]["label"], json!("Content"));
        assert_eq!(schema["components"][1]["columnSpan"], json!({ "default": "full" }));
        assert_eq!(schema["components"][1]["nullable"], json!(true));
        assert_eq!(schema["components"][2]["type"], json!("password"));
        assert_eq!(schema["components"][2]["hiddenOn"], json!(["edit"]));
        assert_eq!(schema["components"][3]["component"], json!("Toggle"));
        assert_eq!(schema["components"][3]["columnSpan"], json!({ "default": 1 }));
        assert_eq!(schema["components"][4]["label"], json!("Published at"));
        assert_eq!(
            schema["components"][5]["relationship"],
            json!({ "titleAttribute": "title" })
        );
    }

    #[test]
    fn hidden_fields_are_not_writable() {
        let form = form();
        let all = ["title", "body", "secret", "published", "published_at", "id"];
        assert_eq!(form.writable(Operation::Create), all);
        assert!(!form.writable(Operation::Edit).contains(&"secret"));
        assert_eq!(form.fields().count(), all.len());
    }

    #[test]
    fn dehydrating_keeps_what_the_operation_writes() {
        let input = |secret: Value| {
            let json = json!({ "title": "", "body": null, "secret": secret, "published": false, "author": "x" });
            match json {
                Value::Object(map) => map,
                _ => unreachable!(),
            }
        };
        let form = form();
        assert_eq!(
            Value::Object(
                form.dehydrate(Operation::Create, input(json!("hunter22")), None)
                    .unwrap()
            ),
            json!({ "title": "", "body": null, "secret": "hunter22", "published": false })
        );
        for blank in [json!(""), json!("  "), Value::Null] {
            assert!(
                !form
                    .dehydrate(Operation::Create, input(blank), None)
                    .unwrap()
                    .contains_key("secret")
            );
        }
        assert!(
            !form
                .dehydrate(Operation::Edit, input(json!("hunter22")), None)
                .unwrap()
                .contains_key("secret")
        );
    }

    #[test]
    fn required_comes_first_in_the_rules() {
        let form = form();
        let title = form.fields().next().unwrap();
        assert!(title.is_required());
        let rules = title.rules();
        assert_eq!(rules.len(), 2);
        assert_eq!(format!("{:?}", rules[0]), format!("{:?}", Rule::required()));
        assert!(form.fields().nth(1).unwrap().rules().is_empty());
    }

    #[test]
    fn disabled_and_read_only_fields_are_shown_but_never_written() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required().disabled(),
            Textarea::new(Post::BODY).disabled_on(Operation::Edit),
            Toggle::new(Post::PUBLISHED).read_only().default(true),
            TextInput::new(Post::SECRET).visible_on(Operation::Create),
            DateTimePicker::new(Post::PUBLISHED_AT).visible_when(field(Post::PUBLISHED).is_true()),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["disabled"], json!(true));
        assert!(schema["components"][0].get("disabledOn").is_none());
        assert_eq!(schema["components"][1]["disabledOn"], json!(["edit"]));
        assert_eq!(schema["components"][2]["readOnly"], json!(true));
        assert_eq!(schema["components"][3]["hiddenOn"], json!(["edit", "view"]));

        assert_eq!(form.writable(Operation::Create), ["body", "secret", "published_at"]);
        assert_eq!(form.writable(Operation::Edit), ["published_at"]);
        let sent = || object(json!({ "title": "x", "body": "y", "published": true, "published_at": null }));
        assert_eq!(
            Value::Object(form.dehydrate(Operation::Edit, sent(), None).unwrap()),
            json!({}),
            "a read-only switch submits nothing, so the picker it shows is hidden"
        );
        assert_eq!(
            Value::Object(form.dehydrate(Operation::Create, sent(), None).unwrap()),
            json!({ "body": "y" }),
            "nor does its default count"
        );
        assert_eq!(form.check(&["title"]), Err(SchemaError::RequiredColumns(vec!["title"])));
    }

    #[test]
    fn presentation_reaches_the_schema() {
        let input = TextInput::new(Post::TITLE)
            .hint("Shown in lists")
            .hint_icon(Icon::Info)
            .hidden_label()
            .autofocus()
            .prefix_icon(Icon::Pencil)
            .suffix_icon(Icon::Check);
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap();
        assert_eq!(
            (
                &schema["hint"],
                &schema["hintIcon"],
                &schema["prefixIcon"],
                &schema["suffixIcon"]
            ),
            (
                &json!("Shown in lists"),
                &json!("info"),
                &json!("pencil"),
                &json!("check")
            )
        );
        assert_eq!(
            (&schema["hiddenLabel"], &schema["autofocus"]),
            (&json!(true), &json!(true))
        );
        let slug = Textarea::new(Post::BODY).derive_from(Post::TITLE, Derive::Copy);
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&slug)).unwrap()["deriveFrom"],
            json!({ "field": "title", "using": "copy" })
        );
    }

    #[test]
    fn state_hooks_format_the_record_and_dehydrate_the_input() {
        let cents = |value: Value| json!(value.as_f64().map(|price| (price * 100.0).round() as i64));
        let form = Form::<Post>::new().components((
            TextInput::new(Post::VIEWS)
                .format_state_with(|value| json!(value.as_i64().map(|cents| cents as f64 / 100.0)))
                .dehydrate_state_with(cents),
            TextInput::new(Post::TITLE).dehydrate_state_with(|value| json!(value.as_str().map(str::trim))),
        ));
        assert_eq!(
            form.format_states(json!({ "id": 1, "views": 1250, "title": " A " }))
                .unwrap(),
            json!({ "id": 1, "views": 12.5, "title": " A " })
        );
        assert_eq!(
            Value::Object(
                form.dehydrate(Operation::Edit, object(json!({ "views": 12.5, "title": " A " })), None)
                    .unwrap()
            ),
            json!({ "views": 1250, "title": "A" })
        );
    }

    #[test]
    fn field_authorization_hides_and_locks_fields_per_user() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Section::new("Admin").schema((
                Toggle::new(Post::PUBLISHED).visible_for(is_admin),
                Textarea::new(Post::BODY).editable_for(is_admin),
            )),
            Section::new("Never").schema((TextInput::new(Post::SECRET).visible_for(never),)),
        ));
        let admin = ready(form.access(&Editor { admin: true })).unwrap();
        assert!(!admin.is_hidden("published") && !admin.is_locked("body"));
        assert!(admin.is_hidden("secret"));
        let access = ready(form.access(&Editor { admin: false })).unwrap();
        assert!(access.is_hidden("published") && access.is_read_only("body") && access.is_locked("body"));

        let schema = serde_json::to_value(form.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(components.len(), 2, "a section whose every field is hidden is left out");
        assert_eq!(components[1]["children"].as_array().unwrap().len(), 1);
        assert_eq!(components[1]["children"][0]["readOnly"], json!(true));

        let mut record = object(json!({ "title": "A", "published": true, "body": "B" }));
        access.hide_in(&mut record);
        assert_eq!(Value::Object(record), json!({ "title": "A", "body": "B" }));

        let input = object(json!({ "title": "A", "published": true, "body": "B" }));
        let (_, written) = form.resolve(Operation::Edit, input, None, &access, &[]).unwrap();
        assert_eq!(Value::Object(written), json!({ "title": "A" }));
        assert!(form.check(&["body"]).is_err(), "a user may not change the field");
    }

    #[test]
    fn a_default_with_the_user_starts_their_create_page_and_fills_a_create() {
        let views = |editor: &Editor| if editor.admin { 100 } else { 1 };
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Select::new(Post::VIEWS).default_with(views),
        ));
        assert_eq!(
            form.check(&["views"]),
            Ok(()),
            "the user's default gives the column a value"
        );
        let access = ready(form.access(&Editor { admin: false })).unwrap();
        assert_eq!(access.default_of("views"), Some(&json!("1")));
        let schema = serde_json::to_value(form.to_schema_for(&access)).unwrap();
        assert_eq!(schema["components"][1]["default"], json!("1"));
        assert!(
            serde_json::to_value(form.to_schema()).unwrap()["components"][1]
                .get("default")
                .is_none()
        );

        let (_, written) = form
            .resolve(Operation::Create, object(json!({ "title": "A" })), None, &access, &[])
            .unwrap();
        assert_eq!(Value::Object(written), json!({ "title": "A", "views": "1" }));
        let input = object(json!({ "title": "A", "views": "5" }));
        let (_, written) = form.resolve(Operation::Create, input, None, &access, &[]).unwrap();
        assert_eq!(written["views"], json!("5"), "the user's choice wins");
    }

    #[test]
    fn a_default_with_another_user_type_or_column_is_a_server_error() {
        let form = Form::<Post>::new().components((Select::new(Post::VIEWS).default_with(|_: &Editor| "many"),));
        assert_eq!(ready(form.access(&Editor { admin: true })).unwrap_err().status(), 500);
        assert_eq!(ready(form.access(&"guest")).unwrap_err().status(), 500);
    }

    #[test]
    fn every_field_takes_a_default_per_user() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).default_with(|editor: &Editor| if editor.admin { "Notes" } else { "Draft" }),
            Toggle::new(Post::PUBLISHED).default_with(|editor: &Editor| editor.admin),
            DateTimePicker::new(Post::EXPIRES_ON).default_with(|_: &Editor| civil::date(2026, 12, 7)),
        ));
        let access = ready(form.access(&Editor { admin: true })).unwrap();
        assert_eq!(access.default_of("title"), Some(&json!("Notes")));
        assert_eq!(access.default_of("published"), Some(&json!(true)));
        assert_eq!(access.default_of("expires_on"), Some(&json!("2026-12-07")));
    }

    #[test]
    fn typed_hooks_change_the_shown_and_the_written_values_as_their_columns_type() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .after_state_hydrated(|title: String| title.to_uppercase())
            .mutate_dehydrated_state_with(|title: String| format!("{title}!")),));
        assert_eq!(
            form.format_states(json!({ "title": "rust" })).unwrap(),
            json!({ "title": "RUST" })
        );
        let title = form.fields().next().unwrap();
        assert_eq!(title.mutate_dehydrated_state(json!("Rust")).unwrap(), json!("Rust!"));
        assert_eq!(title.hydrate_state(json!(1)).unwrap_err().status(), 500);
    }

    #[test]
    fn a_create_page_starts_with_its_defaults_hydrated() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .default("draft")
                .after_state_hydrated(|title: String| title.to_uppercase()),
            TextInput::new(Post::BODY).default("as it is"),
        ));
        let access = ready(form.access(&())).unwrap();
        assert_eq!(access.default_of("title"), Some(&json!("DRAFT")));
        assert_eq!(access.default_of("body"), None);
    }

    #[test]
    fn an_extra_inputs_value_is_hydrated_on_the_record_page() {
        struct Note;
        impl crate::ModelColumn<Post> for Note {
            type Value = String;

            fn name(&self) -> &'static str {
                "note"
            }

            fn is_extra_input(&self) -> bool {
                true
            }
        }
        let form = Form::<Post>::new()
            .components((TextInput::new(Note).after_state_hydrated(|note: String| note.to_uppercase()),));
        let fields: Vec<&Field> = form.fields().collect();
        let mut record = json!({ "note": "from the fill", "title": "kept" });
        hydrate_extra_inputs(&fields, &mut record).unwrap();
        assert_eq!(record, json!({ "note": "FROM THE FILL", "title": "kept" }));
    }

    #[test]
    #[should_panic(expected = "the `title` field's `after_state_hydrated` takes a `bool`, not its column's")]
    fn a_typed_hook_of_another_type_than_its_column_fails_the_boot() {
        let _ = TextInput::new(Post::TITLE).after_state_hydrated(|published: bool| !published);
    }

    #[test]
    fn a_form_disabled_over_its_record_locks_every_field_of_the_edit() {
        let form = Form::<Post>::new()
            .components((TextInput::new(Post::TITLE), Toggle::new(Post::PUBLISHED)))
            .disabled_when(field(Post::PUBLISHED).is_true());
        let record = |published: bool| json!({ "title": "A", "published": published });
        let Value::Object(published) = record(true) else {
            unreachable!()
        };
        let Value::Object(draft) = record(false) else {
            unreachable!()
        };
        assert!(form.is_disabled_for(&published) && !form.is_disabled_for(&draft));
    }

    #[test]
    fn a_policy_method_of_another_user_type_is_a_server_error() {
        let form = Form::<Post>::new().components((Toggle::new(Post::PUBLISHED).visible_for(is_admin),));
        assert_eq!(ready(form.access(&"guest")).unwrap_err().status(), 500);
    }

    #[test]
    fn components_can_be_listed_as_an_array_or_a_vec() {
        let form = Form::<Post>::new()
            .components([Toggle::new(Post::PUBLISHED)])
            .components(vec![
                Box::new(TextInput::new(Post::TITLE)) as Box<dyn FormComponent<Post>>
            ]);
        assert_eq!(form.writable(Operation::Edit), ["published", "title"]);
    }

    #[test]
    fn a_form_has_as_many_of_two_columns_as_fit_unless_set() {
        let columns = |form: Form<Post>| serde_json::to_value(form.to_schema()).unwrap()["columns"].clone();
        assert_eq!(columns(Form::new()), json!({ "default": 1, "md": 2 }));
        let responsive = Form::new().columns(Responsive::new(0).from(ContainerSize::Lg, 3));
        assert_eq!(columns(responsive), json!({ "default": 1, "lg": 3 }));
    }
}
