//! The create and edit form of a resource, built from fields bound to typed model columns.

mod actions;
mod defaults;
mod expr;
pub(crate) mod field;
pub(crate) mod fields;
mod form_data;
pub(crate) mod input;
pub(crate) mod item_passwords;
pub(crate) mod json_schema;
mod layouts;
pub(crate) mod left_empty;
pub(crate) mod live;
pub(crate) mod options;
pub(crate) mod passwords;
pub(crate) mod related;
mod rules;
mod save_button;
mod secret;
pub(crate) mod spec;
pub(crate) mod state;
mod text;
pub(crate) mod translatable;

pub use actions::FormActions;
pub use defaults::FormDefaults;
pub use expr::{Expression, FieldRef, IntoOperand, Ordered, TextOperand, field, outer_field};
pub(crate) use expr::{FieldStates, OUTER};
pub use field::{DefaultWith, Field};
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
    FileStorage, KeptUpload, RecordFile, Rollback, TEMPORARY_DIRECTORY, UPLOAD_LIFETIME_HOURS, UploadTarget,
    ViewableFiles, WaitingUpload, delete_paths, delete_record_files, delete_uploads, detach_files, disk, download_urls,
    file_details, file_urls, has_uploads, holds_private_files, is_older_than, keep_upload, kept_upload, largest_upload,
    opens_files, pending_upload_bytes, record_files, store_files, takes_uploads, upload_rules, uploads,
};
pub use fields::hidden::Hidden;
pub use fields::icon_picker::IconPicker;
pub use fields::key_value::KeyValue;
pub use fields::markdown_editor::MarkdownEditor;
pub use fields::morph_to_select::{IntoMorphToSelectTypes, MorphToSelect, MorphToSelectType};
pub(crate) use fields::morph_to_select::{MorphOptions, Written};
pub use fields::one_time_code_input::OneTimeCodeInput;
#[cfg(feature = "phone")]
pub use fields::phone_input::PhoneInput;
pub use fields::radio::Radio;
pub use fields::relation::OPTIONS_LIMIT;
pub(crate) use fields::relation::option_of;
pub(crate) use fields::relation::relation_name;
pub use fields::repeater::{ItemList, MAX_ITEMS_FOR_PROCESSING, Repeater, TableColumn};
pub(crate) use fields::repeater::{
    Items, RelatedKey, adds_choices, format_items, item_fields, item_fields_of_page, item_form_fields, item_key,
    located, shown_item_fields, with_new_items,
};
pub use fields::repeater_relationship::{Child, ChildHook, ChildMoment, HasMany, ItemKeys};
pub(crate) use fields::repeater_relationship::{
    ChildPolicy, ChildWrite, ChildWrites, Children, RecordValues, item_values, kept_children_error,
};
pub(crate) use fields::rich_editor::sanitize_html;
pub use fields::rich_editor::{
    RichEditor, RichEditorExtension, RichEditorNode, TextColor, ToolbarButtonGroup, ToolbarItem,
};
pub use fields::select::{Codes, Parent, ParentValue, Parents, SearchResults, Select};
pub(crate) use fields::select::{item_search_result_labels, search_result_labels, search_results, texts, value_labels};
pub use fields::slider::Slider;
pub(crate) use fields::slider::json_bound;
pub use fields::tags_input::TagsInput;
pub use fields::text_input::{InputMask, Masked, Money, Pattern, TextInput, TextInputDefault, Unmasked};
pub use fields::textarea::Textarea;
pub use fields::time_picker::TimePicker;
pub use fields::toggle::Toggle;
pub use fields::toggle_buttons::{Tipped, ToggleButtons, Untipped};
pub use fields::tree_select::TreeSelect;
pub use form_data::{FormData, IntoInput};
pub(crate) use input::{FormInput, to_wire};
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
pub use layouts::related::RelatedRecord;
pub use layouts::section::{Section, SectionFooter, SectionHeader};
pub use layouts::tabs::{Tab, Tabs};
pub(crate) use layouts::wizard::StepSpec;
pub use layouts::wizard::{Step, Wizard};
pub(crate) use layouts::{LayoutChild, Shown, hide_within};
pub use related::{
    Change, Check, Offer, Read, RelatedAbility, RelatedOption, RelatedOptions, RelatedValue, Save, Upload,
};
pub use rules::resource::{Rule, Rules};
pub use rules::{RuleKind, SchemaError};
pub(crate) use rules::{Wording, key_of, with_attribute, word};
pub use save_button::SaveButton;
pub(crate) use save_button::save_buttons_problem;
pub use secret::Secret;
pub(crate) use spec::{
    FormComponentSpec, FormSpec, Lock, Restriction, field_of_page, fields_json_schema, fields_of_page, format_states,
    html_entry_problem,
};
pub use state::{ByColumn, ByRelation, FormState, ItemsIn, ItemsMut, StateUpdated};
pub(crate) use state::{hydrate_extra_inputs, update_state};
pub(crate) use text::Rendering;
pub use text::{Slot, Text};
pub use translatable::{Translation, TranslationDriver};

use std::collections::BTreeMap;
use std::marker::PhantomData;

use schemars::Schema;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use crate::form::field::FieldAbility;
use crate::resource::unseen::Unseen;
use crate::resource::{DeclarationId, RecordOptions};
use crate::schema;
pub use crate::schema::{
    ActionSize, AspectRatio, Autocapitalize, Autocomplete, ColorFormat, ColumnSpan, Columns, ContainerSize, Derive,
    GridDirection, ImageDimensions, Language, MarkdownEditorTool, Operation, PanelLayout, PhoneFormat, Responsive,
    RichEditorTool, SplitKey, Width,
};

/// A component of a `Form<M>`: a field, an entry, or a layout that holds them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a component of a `Form<{M}>`",
    label = "this component isn't bound to a column of `{M}`",
    note = "a form's fields take its own model's columns, as in `TextInput::new(Post::title)` in a `Form<Post>`"
)]
pub trait FormComponent<M>: Send + Sync + 'static {
    /// The component without its model, as the panel reads it.
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec>;
}

impl<M: 'static> FormComponent<M> for Box<dyn FormComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        (*self).into_spec()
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
    pub(crate) spec: FormSpec,
    model: PhantomData<fn() -> M>,
}

impl<M> From<Form<M>> for FormSpec {
    fn from(form: Form<M>) -> Self {
        form.spec
    }
}

impl<M> std::fmt::Debug for Form<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Form")
            .field("table_of_contents", &self.spec.table_of_contents)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> Form<M> {
    /// A form with no fields.
    pub fn new() -> Self {
        Self {
            spec: FormSpec {
                id: DeclarationId::new(),
                columns: schema::Columns::from(2).into_responsive(),
                max_width: None,
                table_of_contents: false,
                components: Vec::new(),
                disabled_when: None,
                save_buttons: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// Bounds the form's width, as in `max_width(Width::FourExtraLarge)` for a short form whose
    /// fields would otherwise stretch across a wide screen. Without it, the form fills the page's
    /// content width, as its relation managers do.
    pub fn max_width(mut self, width: Width) -> Self {
        self.spec.max_width = Some(width);
        self
    }

    /// Lists the headings of the form's sections that show above them, as links that jump to each
    /// one, for a long form such as an article's.
    pub fn table_of_contents(mut self) -> Self {
        self.spec.table_of_contents = true;
        self
    }

    /// Disables the whole form while `expression` holds over the record that the edit page opens, as
    /// in `disabled_when(field(Issue::status).eq(IssueStatus::Sent))`: the page shows every field
    /// read-only, and an update writes none of them. The create page, which has no record yet, never
    /// disables it. A resource's `form_locked` does the same with a reason that the page shows.
    pub fn disabled_when(mut self, expression: Expression<M>) -> Self {
        self.spec.disabled_when = Some(expression.into());
        self
    }

    /// Adds buttons after the form's own save, each of which saves the form with some of its fields
    /// set (see [`SaveButton`]). The Enter key and the save shortcut stay with the form's own. The
    /// form of a resource or of a relation manager takes them.
    pub fn save_buttons(mut self, buttons: impl IntoIterator<Item = SaveButton<M>>) -> Self {
        self.spec
            .save_buttons
            .extend(buttons.into_iter().map(SaveButton::into_spec));
        self
    }

    /// Adds components after the ones the form already has. Pass a tuple of up to 32 to mix
    /// component types, or an array or `Vec` of one type.
    pub fn components(mut self, components: impl IntoComponents<dyn FormComponent<M>>) -> Self {
        self.spec.add(components.into_components());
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
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Every field of the form, in order, including those inside layouts.
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.spec.fields()
    }

    /// The JSON Schema 2020-12 of the input that `operation` writes for a user with `access`, which a
    /// client that writes without the panel's pages, such as an MCP client, fills in: an object of
    /// the fields that `operation`'s page lets them change, each by [`Field::json_schema`], extra
    /// inputs among them, closed to any other key, and requiring those that the page requires.
    /// `FieldAccess::default()` gives every user's shape.
    ///
    /// It leaves out what such a client can't send: a file upload, a current password, and a field
    /// that the server fills on create.
    pub fn json_schema(&self, operation: Operation, access: &FieldAccess) -> Schema {
        self.spec.json_schema(operation, access)
    }

    /// The form's schema.
    pub fn to_schema(&self) -> schema::Form {
        self.spec.to_schema()
    }
}

/// What one user may do with a form's fields: the fields that
/// `visible_for` hides from them, their own or a layout's, and those that `editable_for` keeps them
/// from changing. The pages leave the hidden ones out, with the layouts whose `visible_for` denies
/// the user and their entries, and show the others read-only. The server neither validates nor writes either. It also
/// holds the values that `default_with` starts their create page with, the options that
/// `disabled_options_with` keeps them from choosing, the tags inputs that take only the tags that they suggest and the
/// props that `props_with` gives a custom component.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FieldAccess {
    // The fields hidden whole. Those of the items are their own access's.
    #[serde(skip_serializing_if = "Unseen::is_empty")]
    hidden: Unseen,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    read_only: Vec<&'static str>,
    // Those that only a write of the other fields locks, whose values the expressions still read.
    #[serde(skip)]
    left_out: Vec<&'static str>,
    // Those hidden because they ask for a password that the panel doesn't take of the user.
    #[serde(skip)]
    confirmed: Vec<&'static str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    defaults: BTreeMap<&'static str, Value>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    disabled_options: BTreeMap<&'static str, Vec<String>>,
    // The values that the edited record holds of each choice field, which a save may write again though their options
    // are disabled or gone.
    #[serde(skip)]
    kept: BTreeMap<&'static str, Vec<String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    without_new_tags: Vec<&'static str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    props: BTreeMap<&'static str, Value>,
    // The entries of the layouts that deny the user, which the layouts' positions name in a key.
    #[serde(skip)]
    entries: Unseen,
    // Those of them whose values leave a record, since no field shows one under the same name.
    #[serde(skip)]
    entry_values: Vec<&'static str>,
    // Each with its layout's position in the form, by which a resource's `SchemaAnswer` names it.
    #[serde(skip_serializing_if = "Vec::is_empty", serialize_with = "positions")]
    denied: Vec<(usize, FieldAbility)>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    select_modals: BTreeMap<&'static str, SelectModals>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    type_modals: BTreeMap<&'static str, BTreeMap<&'static str, SelectModals>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    items: BTreeMap<String, FieldAccess>,
}

/// The modals that a relationship select opens for one user, which the related model's resource
/// decides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SelectModals {
    /// Whether the user may create a related record from the select.
    pub create_option_form: bool,
    /// Whether the user may edit the chosen related record from the select.
    pub edit_option_form: bool,
    /// Whether the user may choose from the related resource's table.
    pub table_select: bool,
}

impl SelectModals {
    fn or(self, other: Self) -> Self {
        Self {
            create_option_form: self.create_option_form || other.create_option_form,
            edit_option_form: self.edit_option_form || other.edit_option_form,
            table_select: self.table_select || other.table_select,
        }
    }

    /// Those of them that a select of `options` declares: another one on its column may declare others.
    pub(crate) fn declared_by(self, options: &RecordOptions) -> Self {
        Self {
            create_option_form: self.create_option_form && options.has_create_option_form(),
            edit_option_form: self.edit_option_form && options.has_edit_option_form(),
            table_select: self.table_select && options.has_table_select(),
        }
    }
}

pub(crate) fn positions<C, S: Serializer>(checks: &[(usize, C)], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(checks.iter().map(|(position, _)| position))
}

impl FieldAccess {
    fn is_denied(&self, ability: &FieldAbility) -> bool {
        self.denied.iter().any(|(_, denied)| denied == ability)
    }

    /// Whether the page leaves out the field `field`.
    pub fn is_hidden(&self, field: &str) -> bool {
        self.hidden.hides(field)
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
    pub(crate) fn default_of(&self, field: &str) -> Option<&Value> {
        self.defaults.get(field)
    }

    /// The values of the options of `field` that the user may see but not choose, as its
    /// `disabled_options_with` decides for them: none for a field that doesn't decide them for a request.
    pub(crate) fn disabled_options_of(&self, field: &str) -> Option<&[String]> {
        self.disabled_options.get(field).map(Vec::as_slice)
    }

    pub(crate) fn disable_options(&mut self, field: &'static str, values: Vec<String>) {
        self.disabled_options.insert(field, values);
    }

    /// Lets a save write the choices that `record` holds of `fields`. An item may move, so it keeps a choice that any
    /// item of its list holds.
    pub(crate) fn keep_choices<'f>(
        &mut self,
        fields: impl IntoIterator<Item = &'f Field>,
        record: &Map<String, Value>,
    ) {
        for field in fields {
            let Some(value) = record.get(field.name()) else {
                continue;
            };
            if field.field_rules().is_choice() {
                self.kept.entry(field.name()).or_default().extend(texts(value));
            }
            let Some(items) = field.items() else {
                continue;
            };
            for (kind, values) in items.entries(value).iter().filter_map(|item| items.kind_of(item)) {
                let access = self.items.entry(item_key(field.name(), kind.block)).or_default();
                access.keep_choices(kind.form.fields(), values);
            }
        }
    }

    pub(crate) fn kept_choices(&self, field: &str) -> &[String] {
        self.kept.get(field).map(Vec::as_slice).unwrap_or_default()
    }

    pub(crate) fn show_disabled_options(&self, field: &str, props: &mut Map<String, Value>) {
        match self.disabled_options_of(field) {
            Some([]) => {
                props.remove("disabledOptions");
            }
            Some(values) => {
                props.insert("disabledOptions".into(), values.into());
            }
            None => {}
        }
    }

    pub(crate) fn refuse_new_tags(&mut self, field: &'static str) {
        self.without_new_tags.push(field);
    }

    /// Whether the tags input at `path`, such as `topics` or an item's `sections.sponsor.topics`, takes only the tags
    /// that it suggests.
    pub(crate) fn refuses_new_tags(&self, path: &str) -> bool {
        let Some((list, rest)) = path.split_once('.') else {
            return self.without_new_tags.contains(&path);
        };
        if let Some(items) = self.items.get(list) {
            return items.refuses_new_tags(rest);
        }
        let Some((block, rest)) = rest.split_once('.') else {
            return false;
        };
        self.items
            .get(&format!("{list}.{block}"))
            .is_some_and(|items| items.refuses_new_tags(rest))
    }

    pub(crate) fn show_new_tags(&self, field: &str, props: &mut Map<String, Value>) {
        if self.refuses_new_tags(field) {
            props.insert("withoutNewTags".into(), true.into());
        }
    }

    pub(crate) fn give_props(&mut self, field: &'static str, props: Value) {
        self.props.insert(field, props);
    }

    pub(crate) fn show_props(&self, field: &str, props: &mut Map<String, Value>) {
        if let Some(own) = self.props.get(field) {
            props.insert("props".into(), own.clone());
        }
    }

    /// The modals that the relationship selects on `field` open for the user.
    pub(crate) fn select_modals(&self, field: &str) -> SelectModals {
        self.select_modals.get(field).copied().unwrap_or_default()
    }

    pub(crate) fn grant_select_modals(&mut self, field: &'static str, modals: SelectModals) {
        if modals == SelectModals::default() {
            return;
        }
        let granted = self.select_modals.entry(field).or_default();
        *granted = granted.or(modals);
    }

    /// The modals that the record selects `field` of a polymorphic relation open for the user while the type is
    /// `kind`, the type's morph name.
    pub fn type_modals(&self, field: &str, kind: &str) -> SelectModals {
        self.type_modals
            .get(field)
            .and_then(|types| types.get(kind))
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn grant_type_modals(&mut self, field: &'static str, kind: &'static str, modals: SelectModals) {
        if modals == SelectModals::default() {
            return;
        }
        let granted = self.type_modals.entry(field).or_default().entry(kind).or_default();
        *granted = granted.or(modals);
    }

    pub(crate) fn show_type_modals(&self, field: &Field, props: &mut Map<String, Value>) {
        let Some(morph) = field.morph() else {
            return;
        };
        let mut shown = Map::new();
        for (kind, options) in &morph.types {
            let modals = self.type_modals(field.name(), kind).declared_by(options);
            let mut granted = Map::new();
            for (key, open) in [
                ("createOptionForm", modals.create_option_form),
                ("editOptionForm", modals.edit_option_form),
                ("tableSelect", modals.table_select),
            ] {
                if open {
                    granted.insert(key.into(), Value::Bool(true));
                }
            }
            if !granted.is_empty() {
                shown.insert((*kind).to_owned(), Value::Object(granted));
            }
        }
        if !shown.is_empty() {
            props.insert("typeModals".into(), Value::Object(shown));
        }
    }

    pub(crate) fn show_select_modals(&self, field: &Field, props: &mut Map<String, Value>) {
        let Some(options) = field.relationship() else {
            return;
        };
        let modals = self.select_modals(field.name()).declared_by(options);
        for (key, granted) in [
            ("createOptionForm", modals.create_option_form),
            ("editOptionForm", modals.edit_option_form),
            ("tableSelect", modals.table_select),
        ] {
            if granted {
                props.insert(key.into(), Value::Bool(true));
            }
        }
    }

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

    pub(crate) fn hide(&mut self, field: &'static str) {
        self.hidden.hide(field);
    }

    pub(crate) fn confirm(&mut self, field: &'static str) {
        self.hide(field);
        self.confirmed.push(field);
    }

    /// The fields that a confirmation stands for, without those that the user may not write.
    pub(crate) fn confirmed(&self) -> Vec<&'static str> {
        let fields = self.confirmed.iter().copied();
        fields.filter(|field| !self.is_read_only(field)).collect()
    }

    /// Keeps from the user the maximum of the progress entry `entry`, which a hidden field holds.
    pub(crate) fn hide_max_value(&mut self, entry: &str) {
        self.hidden.hide_max_value(entry);
    }

    pub(crate) fn lock(&mut self, field: &'static str) {
        if !self.read_only.contains(&field) {
            self.read_only.push(field);
        }
    }

    /// Keeps the value under `name` in the records, whatever entry shows it.
    pub(crate) fn keep_value(&mut self, name: &str) {
        self.entry_values.retain(|entry| *entry != name);
    }

    /// Hides and locks the fields that `other` does.
    pub(crate) fn narrow(&mut self, other: &FieldAccess) {
        self.hidden.add(other.hidden.clone());
        for field in &other.read_only {
            self.lock(field);
        }
    }

    /// Locks the fields that a write of `part` alone leaves out.
    pub(crate) fn leave_out_others(&mut self, form: &FormSpec, part: &[String]) {
        let left_out: Vec<_> = form
            .fields()
            .map(Field::name)
            .filter(|name| !part.iter().any(|sent| sent == name) && !self.is_locked(name))
            .collect();
        self.left_out.extend(left_out);
        self.lock_others(form, part);
    }

    /// Locks the fields that `keeps` names, whose value the page didn't show.
    pub(crate) fn keep(&mut self, form: &FormSpec, keeps: impl Fn(&str) -> bool) {
        for field in form.fields().filter(|field| keeps(field.name())) {
            if !self.is_locked(field.name()) {
                self.left_out.push(field.name());
                self.lock(field.name());
            }
        }
    }

    pub(crate) fn left_out(&self) -> &[&'static str] {
        &self.left_out
    }

    /// Whether the other fields' expressions read `field` as `null`.
    pub(crate) fn is_unread(&self, field: &str) -> bool {
        self.is_locked(field) && !self.left_out.contains(&field)
    }

    pub(crate) fn lock_others(&mut self, form: &FormSpec, fields: &[String]) {
        for field in form.fields() {
            if !fields.iter().any(|name| name == field.name()) && !self.read_only.contains(&field.name()) {
                self.read_only.push(field.name());
            }
        }
    }

    /// What the page leaves out of a record: the hidden fields, the values that only hidden entries show, and those of
    /// the items of each list.
    pub(crate) fn unseen(&self) -> Unseen {
        let mut unseen = self.hidden.clone();
        self.entry_values.iter().for_each(|entry| unseen.hide(entry));
        for (items, access) in &self.items {
            unseen.hide_items(items, access.unseen());
        }
        unseen
    }
}

#[cfg(test)]
impl FieldAccess {
    pub(crate) fn hiding_item_fields(items: &[&str], fields: &[&'static str]) -> Self {
        let hidden = || Self {
            hidden: Unseen::hiding(fields),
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
    note = "write the components as a tuple to mix types: `(TextInput::new(Post::title), \
            Toggle::new(Post::published))`",
    note = "for one component, write `[component]`",
    note = "a tuple holds up to 32 components: call `.components(..)` or `.schema(..)` again with the rest"
)]
pub trait IntoComponents<C: LayoutChild + ?Sized> {
    /// The components, as a form, an infolist or a layout keeps them.
    fn into_components(self) -> Vec<Box<C::Spec>>;
}

impl<M: 'static, C: FormComponent<M>, const N: usize> IntoComponents<dyn FormComponent<M>> for [C; N] {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        Vec::from(self).into_components()
    }
}

impl<M: 'static, C: FormComponent<M>> IntoComponents<dyn FormComponent<M>> for Vec<C> {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        self.into_iter()
            .map(|component| Box::new(component).into_spec())
            .collect()
    }
}

macro_rules! tuple_components {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: FormComponent<M>),+> IntoComponents<dyn FormComponent<M>> for ($($c,)+) {
            fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c).into_spec()),+]
            }
        }
    };
}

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
    use laravel::time::civil;
    use laravel::validation::Rule;
    use serde_json::{Value, json};

    use super::*;
    use crate::Icon;
    use crate::entries::TextEntry;
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::resource::ErasedRecord;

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
        assert_eq!(form.spec.writable(Operation::Create), all);
        assert!(!form.spec.writable(Operation::Edit).contains(&"secret"));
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
                form.spec
                    .dehydrate(Operation::Create, input(json!("hunter22")), None)
                    .unwrap()
            ),
            json!({ "title": "", "body": null, "secret": "hunter22", "published": false })
        );
        for blank in [json!(""), json!("  "), Value::Null] {
            assert!(
                !form
                    .spec
                    .dehydrate(Operation::Create, input(blank), None)
                    .unwrap()
                    .contains_key("secret")
            );
        }
        assert!(
            !form
                .spec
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

        assert_eq!(
            form.spec.writable(Operation::Create),
            ["body", "secret", "published_at"]
        );
        assert_eq!(form.spec.writable(Operation::Edit), ["published_at"]);
        let sent = || object(json!({ "title": "x", "body": "y", "published": true, "published_at": null }));
        assert_eq!(
            Value::Object(form.spec.dehydrate(Operation::Edit, sent(), None).unwrap()),
            json!({}),
            "a read-only switch submits nothing, so the picker it shows is hidden"
        );
        assert_eq!(
            Value::Object(form.spec.dehydrate(Operation::Create, sent(), None).unwrap()),
            json!({ "body": "y" }),
            "nor does its default count"
        );
        assert_eq!(
            form.spec.check(&["title"]),
            Err(SchemaError::RequiredColumns(vec!["title"]))
        );
    }

    #[test]
    fn a_shorter_create_form_keeps_the_columns_that_the_model_requires() {
        let own = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            TextInput::new(Post::VIEWS).required().hidden_on(Operation::Create),
            TextInput::new(Post::BODY).required(),
        ));
        let shorter = Form::<Post>::new().components((TextInput::new(Post::TITLE).required(),));
        assert_eq!(
            own.spec.left_out_of(&shorter.spec, &["title", "views", "body"]),
            ["body"]
        );
        assert!(own.spec.left_out_of(&shorter.spec, &["title"]).is_empty());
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
        let schema = serde_json::to_value(Box::new(input).into_spec().to_schema()).unwrap();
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
            serde_json::to_value(Box::new(slug).into_spec().to_schema()).unwrap()["deriveFrom"],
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
            form.spec
                .format_states(json!({ "id": 1, "views": 1250, "title": " A " }))
                .unwrap(),
            json!({ "id": 1, "views": 12.5, "title": " A " })
        );
        assert_eq!(
            Value::Object(
                form.spec
                    .dehydrate(Operation::Edit, object(json!({ "views": 12.5, "title": " A " })), None)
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
        let admin = ready(form.spec.access(&Editor { admin: true })).unwrap();
        assert!(!admin.is_hidden("published") && !admin.is_locked("body"));
        assert!(admin.is_hidden("secret"));
        let access = ready(form.spec.access(&Editor { admin: false })).unwrap();
        assert!(access.is_hidden("published") && access.is_read_only("body") && access.is_locked("body"));

        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(components.len(), 2, "a section whose every field is hidden is left out");
        assert_eq!(components[1]["children"].as_array().unwrap().len(), 1);
        assert_eq!(components[1]["children"][0]["readOnly"], json!(true));

        let mut record = object(json!({ "title": "A", "published": true, "body": "B" }));
        access.unseen().leave_out_of(&mut record);
        assert_eq!(Value::Object(record), json!({ "title": "A", "body": "B" }));

        let input = object(json!({ "title": "A", "published": true, "body": "B" }));
        let (_, written) = form
            .spec
            .resolve(
                Operation::Edit,
                input,
                None,
                &access,
                &[],
                &crate::form::Wording::english(),
            )
            .unwrap();
        assert_eq!(Value::Object(written), json!({ "title": "A" }));
        assert!(form.spec.check(&["body"]).is_err(), "a user may not change the field");
    }

    #[test]
    fn a_layout_locks_its_fields_as_their_own_lock_does() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Toggle::new(Post::PUBLISHED),
            Section::new("Notes")
                .editable_for(is_admin)
                .schema((
                    Group::new().schema((Textarea::new(Post::BODY),)),
                    TextInput::new(Post::SHARES).editable_for(never),
                ))
                .disabled_when(field(Post::PUBLISHED).is_true()),
            Tabs::new()
                .tab(
                    Tab::new("Numbers")
                        .schema((TextInput::new(Post::VIEWS).disabled_when(field(Post::TITLE).filled()),)),
                )
                .disabled_when(field(Post::PUBLISHED).is_true())
                .editable_for(is_admin),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let published = json!({ "op": "isTrue", "field": "published" });
        let section = &schema["components"][2];
        assert_eq!(section["children"][0]["children"][0]["disabledWhen"], published);
        assert_eq!(section["children"][1]["disabledWhen"], published);
        assert!(section.get("disabledWhen").is_none());
        assert_eq!(
            schema["components"][3]["children"][0]["children"][0]["disabledWhen"],
            json!({ "op": "or", "exprs": [{ "op": "filled", "field": "title" }, published] })
        );

        let admin = ready(form.spec.access(&Editor { admin: true })).unwrap();
        assert!(!admin.is_locked("body") && !admin.is_locked("views"));
        assert!(
            admin.is_locked("shares"),
            "the field's own ability must allow the user too"
        );
        let editor = ready(form.spec.access(&Editor { admin: false })).unwrap();
        assert!(!editor.is_locked("title"));
        for name in ["body", "shares", "views"] {
            assert!(editor.is_read_only(name) && !editor.is_hidden(name), "{name}");
        }

        let written = |access: &FieldAccess, published: bool| {
            let input = object(json!({ "title": "A", "published": published, "body": "B" }));
            let wording = crate::form::Wording::english();
            let resolved = form.spec.resolve(Operation::Edit, input, None, access, &[], &wording);
            Value::Object(resolved.unwrap().1)
        };
        assert_eq!(
            written(&admin, false),
            json!({ "title": "A", "published": false, "body": "B" })
        );
        assert_eq!(written(&admin, true), json!({ "title": "A", "published": true }));
        assert_eq!(written(&editor, false), json!({ "title": "A", "published": false }));
        assert!(
            form.spec.check(&["views"]).is_err(),
            "a create may leave out a field that its layout locks"
        );
    }

    #[test]
    fn content_shows_to_the_users_that_its_ability_allows() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Callout::new("Ask a lead first").visible_for(is_admin),
            Section::new("Help").schema((prime::Text::new("How to price").visible_for(is_admin),)),
        ));
        let shown = |admin: bool| {
            let access = ready(form.spec.access(&Editor { admin })).unwrap();
            let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
            schema["components"].as_array().unwrap().len()
        };
        assert_eq!((shown(true), shown(false)), (3, 1));
    }

    #[test]
    #[should_panic(expected = "a text with `visible_with` reads the record of an infolist")]
    fn a_form_shows_no_content_by_its_record() {
        let text = prime::Text::new("How to price").visible_with(|_: &Post| true);
        let _ = Form::<Post>::new().components((text,));
    }

    #[test]
    fn a_layout_that_denies_the_user_takes_its_entries_along_and_leaves_a_fields_own_value() {
        let shows = |name, value: &'static str| TextEntry::computed(name, move |_: &Post| value);
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Section::new("Costs").visible_for(is_admin).schema((
                shows("fee", "300").url_with(|_: &Post| "/fee".to_owned()),
                Group::new().schema((shows("title", "Masked"),)),
            )),
            Tabs::new().tab(
                Tab::new("Notes")
                    .visible_for(is_admin)
                    .schema((shows("notes", "Too long"),)),
            ),
            Wizard::new().step(
                Step::new("Board")
                    .visible_for(is_admin)
                    .schema((shows("board", "Closed"),)),
            ),
        ));
        let sees = |user: Option<Editor>| {
            let access = match &user {
                Some(user) => ready(form.spec.access(user)).unwrap(),
                None => ready(form.spec.guest_access()).unwrap(),
            };
            let record = ErasedRecord::new("posts", &Post);
            let shown = ready(
                form.spec
                    .entry_states(Operation::Edit, &record, &Map::new(), &access, true),
            );
            let mut values = object(json!({ "title": "Own", "fee": 300 }));
            access.unseen().leave_out_of(&mut values);
            (serde_json::to_value(shown.unwrap()).unwrap(), Value::Object(values))
        };
        let (shown, values) = sees(Some(Editor { admin: true }));
        assert_eq!(
            shown["values"],
            json!({ "fee": "300", "title": "Masked", "notes": "Too long", "board": "Closed" })
        );
        assert_eq!(shown["urls"], json!({ "fee": "/fee" }));
        assert_eq!(values, json!({ "title": "Own", "fee": 300 }));
        for user in [Some(Editor { admin: false }), None] {
            let (shown, values) = sees(user);
            assert_eq!(shown, serde_json::to_value(schema::EntryStates::default()).unwrap());
            assert_eq!(values, json!({ "title": "Own" }));
        }
    }

    #[test]
    fn a_default_with_the_user_starts_their_create_page_and_fills_a_create() {
        let views = async |editor: &Editor| Ok(if editor.admin { 100 } else { 1 });
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Select::new(Post::VIEWS)
                .options([(1, "One"), (5, "Five"), (100, "A hundred")])
                .default_with(views),
        ));
        assert_eq!(
            form.spec.check(&["views"]),
            Ok(()),
            "the user's default gives the column a value"
        );
        let access = ready(form.spec.access(&Editor { admin: false })).unwrap();
        assert_eq!(access.default_of("views"), Some(&json!("1")));
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        assert_eq!(schema["components"][1]["default"], json!("1"));
        assert!(
            serde_json::to_value(form.to_schema()).unwrap()["components"][1]
                .get("default")
                .is_none()
        );

        let (_, written) = form
            .spec
            .resolve(
                Operation::Create,
                object(json!({ "title": "A" })),
                None,
                &access,
                &[],
                &crate::form::Wording::english(),
            )
            .unwrap();
        assert_eq!(Value::Object(written), json!({ "title": "A", "views": "1" }));
        let input = object(json!({ "title": "A", "views": "5" }));
        let (_, written) = form
            .spec
            .resolve(
                Operation::Create,
                input,
                None,
                &access,
                &[],
                &crate::form::Wording::english(),
            )
            .unwrap();
        assert_eq!(written["views"], json!("5"), "the user's choice wins");
    }

    #[test]
    fn a_default_with_another_user_type_or_column_is_a_server_error() {
        let form =
            Form::<Post>::new().components((Select::new(Post::VIEWS).default_with(async |_: &Editor| Ok("many")),));
        assert_eq!(
            ready(form.spec.access(&Editor { admin: true })).unwrap_err().status(),
            500
        );
        assert_eq!(ready(form.spec.access(&"guest")).unwrap_err().status(), 500);
    }

    #[test]
    fn a_default_that_fails_answers_the_page_alone() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .default_with(async |_: &Editor| Err::<String, _>(laravel::abort_with(503, "The desk is closed."))),));
        let editor = Editor { admin: true };
        assert_eq!(ready(form.spec.access(&editor)).unwrap_err().status(), 503);
        assert_eq!(
            ready(form.spec.field_access(&editor)).unwrap().default_of("title"),
            None,
            "a request that shows no form asks for no default"
        );
    }

    #[test]
    fn every_field_takes_a_default_per_user() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .default_with(async |editor: &Editor| Ok(if editor.admin { "Notes" } else { "Draft" })),
            Toggle::new(Post::PUBLISHED).default_with(async |editor: &Editor| Ok(editor.admin)),
            DateTimePicker::new(Post::EXPIRES_ON).default_with(async |_: &Editor| Ok(civil::date(2026, 12, 7))),
        ));
        let access = ready(form.spec.access(&Editor { admin: true })).unwrap();
        assert_eq!(access.default_of("title"), Some(&json!("Notes")));
        assert_eq!(access.default_of("published"), Some(&json!(true)));
        assert_eq!(access.default_of("expires_on"), Some(&json!("2026-12-07")));
        let form = Form::<Post>::new().components((
            KeyValue::new(Post::DETAILS)
                .default_with(async |_: &Editor| Ok(BTreeMap::from([("Color", "Black"), ("Size", "M")]))),
            KeyValue::new(Post::LINKS).default_with(async |_: &Editor| Ok([("Site", "https://theforge.test")])),
            Slider::new(Post::VIEWS).default_with(async |editor: &Editor| Ok(if editor.admin { 40 } else { 10 })),
            Slider::new(Post::PRICES).default_with(async |_: &Editor| Ok([10.0, 40.0])),
            CodeEditor::new(Post::BODY).default_with(async |_: &Editor| Ok("fn main() {}")),
            RichEditor::new(Post::TITLE).default_with(async |_: &Editor| Ok("<p>Dear reader,</p>")),
            RichEditor::new(Post::CONTENT).default_with(async |_: &Editor| Ok(json!({ "type": "doc", "content": [] }))),
        ));
        let access = ready(form.spec.access(&Editor { admin: true })).unwrap();
        for (name, value) in [
            ("details", json!({ "Color": "Black", "Size": "M" })),
            ("links", json!([["Site", "https://theforge.test"]])),
            ("views", json!(40)),
            ("prices", json!([10.0, 40.0])),
            ("body", json!("fn main() {}")),
            ("title", json!("<p>Dear reader,</p>")),
            ("content", json!({ "type": "doc", "content": [] })),
        ] {
            assert_eq!(access.default_of(name), Some(&value), "{name}");
        }
        let form = Form::<Post>::new()
            .components((KeyValue::new(Post::DETAILS).default_with(async |_: &Editor| Ok("Black")),));
        assert!(
            ready(form.spec.access(&Editor { admin: true })).is_err(),
            "a text is no map"
        );
    }

    #[test]
    fn typed_hooks_change_the_shown_and_the_written_values_as_their_columns_type() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .after_state_hydrated(|title: String| title.to_uppercase())
            .mutate_dehydrated_state_with(|title: String| format!("{title}!")),));
        assert_eq!(
            form.spec.format_states(json!({ "title": "rust" })).unwrap(),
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
        let access = ready(form.spec.access(&())).unwrap();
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
        assert!(form.spec.is_disabled_for(&published) && !form.spec.is_disabled_for(&draft));
    }

    #[test]
    fn a_policy_method_of_another_user_type_is_a_server_error() {
        let form = Form::<Post>::new().components((Toggle::new(Post::PUBLISHED).visible_for(is_admin),));
        assert_eq!(ready(form.spec.access(&"guest")).unwrap_err().status(), 500);
    }

    #[test]
    fn components_can_be_listed_as_an_array_or_a_vec() {
        let form = Form::<Post>::new()
            .components([Toggle::new(Post::PUBLISHED)])
            .components(vec![
                Box::new(TextInput::new(Post::TITLE)) as Box<dyn FormComponent<Post>>
            ]);
        assert_eq!(form.spec.writable(Operation::Edit), ["published", "title"]);
    }

    #[test]
    fn a_form_has_as_many_of_two_columns_as_fit_unless_set() {
        let columns = |form: Form<Post>| serde_json::to_value(form.to_schema()).unwrap()["columns"].clone();
        assert_eq!(columns(Form::new()), json!({ "default": 1, "md": 2 }));
        let responsive = Form::new().columns(Responsive::new(0).from(ContainerSize::Lg, 3));
        assert_eq!(columns(responsive), json!({ "default": 1, "lg": 3 }));
    }
}
