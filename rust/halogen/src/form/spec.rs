use std::any::Any;

use schemars::Schema;
use serde_json::{Map, Value};

use super::expr::{any_of, fields_read};
use super::field::FieldAbility;
use super::save_button::SaveButtonSpec;
use super::{Field, FieldAccess, SchemaError, StepSpec, format_items, item_form_fields, json_schema};
use crate::accounts::current_password::takes_password;
use crate::action::form_action::FormActionEntry;
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::{ComponentAbility, Decides};
use crate::entries::{EntrySpec, InfolistAccess, PrivateFiles, entry_states, html_entry, resolving};
use crate::panel::AbilityList;
use crate::resource::{BoxFuture, DeclarationId, ErasedRecord};
use crate::schema::{self, Operation, Responsive, Visibility, Width};

/// What the panel reads of a component of a form: a field, an entry, or a layout that holds them.
pub trait FormComponentSpec: Send + Sync + 'static {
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

    /// Locks the component's fields wherever `layout` locks those of a layout that holds it, as their
    /// own `editable_for` and `disabled_when` would.
    fn lock_with(&mut self, layout: &Lock) {
        let _ = layout;
    }

    /// The entries the component shows: the entry itself, or a layout's entries.
    fn entries(&self) -> Vec<&dyn EntrySpec> {
        Vec::new()
    }

    /// When the component shows, and each one that a layout holds, of those that aren't fields.
    fn visibilities(&self) -> Vec<&Visibility> {
        Vec::new()
    }

    /// The form actions the component shows: a field's, a row's of [`FormActions`](super::FormActions), or a layout's.
    fn form_actions(&self) -> Vec<&FormActionEntry> {
        Vec::new()
    }

    /// The `visible_for` of each layout in the component, the component itself included, with the
    /// fields and the entries that it hides from the users it denies.
    fn restrictions(&self) -> Vec<Restriction<'_>> {
        Vec::new()
    }

    /// The steps of the wizards in the component: a wizard's own, or a layout's.
    fn steps(&self) -> Vec<&StepSpec> {
        Vec::new()
    }
}

/// A layout's `visible_for`, with the fields and the entries that it hides from the users it denies,
/// which [`FormComponentSpec::restrictions`] gives.
pub struct Restriction<'a> {
    pub(crate) ability: &'a FieldAbility,
    pub(crate) fields: Vec<&'a Field>,
    pub(crate) entries: Vec<&'a dyn EntrySpec>,
}

impl std::fmt::Debug for Restriction<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Restriction").finish_non_exhaustive()
    }
}

/// The `editable_for` and the `disabled_when` of a layout, which its fields take on.
#[derive(Clone, Default)]
pub struct Lock {
    pub(crate) editable_for: Vec<FieldAbility>,
    pub(crate) disabled_when: Option<schema::Expr>,
}

impl Lock {
    pub(crate) fn add(&mut self, layout: &Self) {
        self.editable_for.extend(layout.editable_for.iter().cloned());
        if let Some(expr) = &layout.disabled_when {
            self.disabled_when = Some(any_of(self.disabled_when.take().into_iter().chain([expr.clone()])));
        }
    }
}

impl std::fmt::Debug for Lock {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Lock").finish_non_exhaustive()
    }
}

/// What the panel reads of a form.
pub struct FormSpec {
    pub(crate) id: DeclarationId,
    pub(super) columns: Responsive<u8>,
    pub(super) max_width: Option<Width>,
    pub(super) table_of_contents: bool,
    pub(super) components: Vec<Box<dyn FormComponentSpec>>,
    pub(super) disabled_when: Option<schema::Expr>,
    pub(super) save_buttons: Vec<SaveButtonSpec>,
}

impl std::fmt::Debug for FormSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FormSpec")
            .field("table_of_contents", &self.table_of_contents)
            .finish_non_exhaustive()
    }
}

/// What keeps `owner`, a form of its own values, from showing an entry's Markdown or HTML.
pub(crate) fn html_entry_problem(form: &FormSpec, owner: &str) -> Option<String> {
    fn name(entry: &dyn EntrySpec) -> Option<&'static str> {
        let items = entry.items().iter().flat_map(|component| component.entries());
        entry
            .renders_html()
            .then(|| entry.base().name())
            .or_else(|| items.map(|shown| shown.entry).find_map(name))
    }
    form.entries().find_map(name).map(|name| {
        format!(
            "{owner} can't show the `{name}` entry's Markdown or HTML, which only a record's pages render: move the \
             entry out, or show its text"
        )
    })
}

impl FormSpec {
    /// `problem` with the line in front of it that makes the field `name`, of the form or of its items.
    pub(crate) fn placed(&self, name: &str, problem: String) -> String {
        let of_items = || {
            item_form_fields(self.fields())
                .into_iter()
                .find(|(path, field)| path == name || field.name() == name)
                .map(|(_, field)| field)
        };
        match self.fields().find(|field| field.name() == name).or_else(of_items) {
            Some(field) => field.site().of(problem),
            None => problem,
        }
    }

    /// `error` as `owner`'s, with the line that makes the field at fault in front.
    pub(crate) fn problem(&self, owner: &str, error: &SchemaError) -> String {
        let problem = format!("{owner}: {error}");
        match error.fields().first() {
            Some(field) => self.placed(field, problem),
            None => problem,
        }
    }

    pub(crate) fn add(&mut self, components: Vec<Box<dyn FormComponentSpec>>) {
        self.components.extend(components);
    }

    /// Whether the form's `disabled_when` holds over `record`, the stored record that the edit page
    /// opens.
    pub fn is_disabled_for(&self, record: &Map<String, Value>) -> bool {
        let Some(expr) = &self.disabled_when else {
            return false;
        };
        match super::translatable::expression_values(self.fields(), record) {
            Some(values) => expr.evaluate(&values),
            None => expr.evaluate(record),
        }
    }

    /// Every field of the form, in order, including those inside layouts.
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.components.iter().flat_map(|component| component.fields())
    }

    /// Every form action of the form, in order, on its fields and in its rows of [`FormActions`](super::FormActions).
    pub fn actions(&self) -> impl Iterator<Item = &FormActionEntry> {
        self.components.iter().flat_map(|component| component.form_actions())
    }

    /// Every name that the form's fields and other components read, each with the field that reads it.
    pub(crate) fn names_read(&self) -> impl Iterator<Item = (Option<&'static str>, &str)> {
        let fields = self
            .fields()
            .flat_map(|field| field.names_read().into_iter().map(|name| (Some(field.name()), name)));
        let others = self.components.iter().flat_map(|component| component.visibilities());
        fields.chain(others.flat_map(|visibility| {
            let mut names = Vec::new();
            for expr in [&visibility.visible_when, &visibility.hidden_when]
                .into_iter()
                .flatten()
            {
                fields_read(expr, &mut names);
            }
            names.into_iter().map(|name| (None, name))
        }))
    }

    pub(crate) fn steps(&self) -> impl Iterator<Item = &StepSpec> {
        self.components.iter().flat_map(|component| component.steps())
    }

    /// What the entries shown on `operation`'s page show of `record`: their values, which the page
    /// receives in the record, and their URLs, without those of the layouts that `access` denies.
    /// `attributes` is the record as its model serializes it, whose private files show to a user who `can_view` it.
    ///
    /// # Errors
    ///
    /// When an entry's state fails.
    pub async fn entry_states(
        &self,
        operation: Operation,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        fields: &FieldAccess,
        can_view: bool,
    ) -> laravel::Result<schema::EntryStates> {
        let entries: Vec<_> = self.entries().collect();
        let access = InfolistAccess::hiding(fields.entries.clone());
        let mut states = entry_states(&entries, &entries, operation, record, attributes, &access)?;
        let private_files = PrivateFiles::shown(can_view);
        for entry in resolving(&entries, &entries, operation) {
            if let Some(state) = states.values.get_mut(entry.base().name()) {
                entry.resolve(state, private_files).await?;
            }
        }
        // A field that shows keeps its own value, which an edit saves.
        let mut beside = Map::new();
        for field in self.fields().filter(|_| operation != Operation::View) {
            let name = field.name();
            let shows = field.is_shown_on(operation) && !fields.is_hidden(name);
            if !shows || html_entry(&entries, name, operation).is_none() {
                continue;
            }
            let html = states.values.remove(name).filter(Value::is_string);
            if let Some(html) = html.filter(|_| !field.is_translatable()) {
                beside.insert(name.to_owned(), html);
            }
        }
        if !beside.is_empty() {
            states
                .values
                .insert(schema::RECORD_HTML.to_owned(), Value::Object(beside));
        }
        Ok(states)
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = &dyn EntrySpec> {
        self.components.iter().flat_map(|component| component.entries())
    }

    /// Whether a layout or what stands in one asks a policy who sees it.
    pub(crate) fn asks_policy(&self) -> bool {
        self.components
            .iter()
            .any(|component| !component.restrictions().is_empty())
    }

    /// Whether the `visible_for` of a layout of the field or the entry `name` keeps it from some users.
    pub(crate) fn is_restricted(&self, name: &str) -> bool {
        self.components
            .iter()
            .flat_map(|component| component.restrictions())
            .any(|layout| {
                layout.fields.iter().any(|field| field.name() == name)
                    || layout.entries.iter().any(|entry| entry.base().name() == name)
            })
    }

    pub(crate) fn entry_names(&self) -> impl Iterator<Item = &'static str> {
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .map(|entry| entry.base().name())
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

    // A has-many repeater's item holds its record's key too, so a list's item isn't closed to other keys.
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

    /// Whether the modal requires a file of a user with `access`, or an item of its lists does.
    pub(crate) fn requires_file(&self, access: &FieldAccess) -> bool {
        let fields: Vec<&Field> = self.fillable(Operation::Create, access).collect();
        item_form_fields(fields.iter().copied())
            .into_iter()
            .map(|(_, field)| field)
            .chain(fields)
            .any(|field| field.is_file_upload() && field.is_required_on(Operation::Create))
    }

    fn fillable<'a>(&'a self, operation: Operation, access: &'a FieldAccess) -> impl Iterator<Item = &'a Field> {
        fillable(self.fields(), operation, access)
    }

    #[cfg(test)]
    pub(crate) fn dehydrate(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<Map<String, Value>> {
        Ok(self
            .resolve(
                operation,
                input,
                record,
                &FieldAccess::default(),
                &[],
                &crate::form::Wording::english(),
            )?
            .1)
    }

    /// What `user` may do with the fields, by the policy methods of their `visible_for` and
    /// `editable_for` called with `user`, and the values their `default_with` starts `user`'s create
    /// page with. A field that asks for a password which the panel doesn't take of `user` is hidden from
    /// them, and a write that requires it asks for a confirmation.
    pub async fn access<U: Send + Sync + 'static>(&self, user: &U) -> laravel::Result<FieldAccess> {
        let mut access = self.field_access(user).await?;
        self.start_for(user, &mut access).await?;
        Ok(access)
    }

    /// [`access`](Self::access) without the values that the create page starts with, for a request that neither shows
    /// the form nor creates a record: a default may ask the database.
    pub(crate) async fn field_access<U: Send + Sync + 'static>(&self, user: &U) -> laravel::Result<FieldAccess> {
        let mut access = self.access_of(Some(user)).await?;
        let asked: Vec<&'static str> = self
            .fields()
            .filter(|field| field.is_current_password() && !access.is_hidden(field.name()))
            .map(|field| field.name())
            .collect();
        if !asked.is_empty() && !takes_password(user).await {
            for field in asked {
                access.confirm(field);
            }
        }
        Ok(access)
    }

    /// What a guest may see of the fields on a View page, by the policy methods of their `visible_for` called with no
    /// user: a guest edits nothing, so no field takes a default.
    pub async fn guest_access(&self) -> laravel::Result<FieldAccess> {
        self.access_of(None).await
    }

    /// Gives `access` the values that the create page starts with for `user`, in the fields that it shows them.
    // Boxed, since an item's form starts its own items too.
    pub(crate) fn start_for<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        access: &'a mut FieldAccess,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            for field in self.fields() {
                if access.is_hidden(field.name()) {
                    continue;
                }
                if let Some(default) = field.hydrated_default(user).await? {
                    access.defaults.insert(field.name(), default);
                }
                if let Some(items) = field.items() {
                    items.start_for(field, user, access).await?;
                }
            }
            Ok(())
        })
    }

    // Boxed, since an item's form asks for its own items' access.
    pub(crate) fn access_of<'a>(&'a self, user: Option<&'a (dyn Any + Send + Sync)>) -> BoxFuture<'a, FieldAccess> {
        Box::pin(self.asked_access(user))
    }

    async fn asked_access(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<FieldAccess> {
        let mut access = FieldAccess::default();
        let buttons: Vec<Restriction<'_>> = self
            .save_buttons
            .iter()
            .filter_map(|button| button.visible_ability())
            .map(|ability| Restriction {
                ability,
                fields: Vec::new(),
                entries: Vec::new(),
            })
            .collect();
        let restrictions = self.components.iter().flat_map(|component| component.restrictions());
        for (position, restriction) in restrictions.chain(buttons).enumerate() {
            if restriction.ability.allows(user).await? {
                continue;
            }
            access.denied.push((position, restriction.ability.clone()));
            for field in restriction.fields {
                access.hide(field.name());
            }
            for entry in restriction.entries {
                let name = entry.base().name();
                access.entries.hide(name);
                if !self.fields().any(|field| field.name() == name) {
                    access.entry_values.push(name);
                }
            }
        }
        for field in self.fields() {
            if access.is_hidden(field.name()) {
                continue;
            }
            if !field.is_visible_for(user).await? {
                access.hide(field.name());
                continue;
            }
            if !field.is_editable_by(user).await? {
                access.read_only.push(field.name());
            }
            if !field.takes_new_tags_of(user).await? {
                access.refuse_new_tags(field.name());
            }
            // A guest is `()`, which is no panel's user.
            if let Some(disabled) = field.disabled_options_for(user.unwrap_or(&())) {
                access.disable_options(field.name(), disabled);
            }
            if user.is_some()
                && let Some(props) = field.request_props().await?
            {
                access.give_props(field.name(), props);
            }
            if let Some(items) = field.items() {
                items.access(field, user, &mut access).await?;
            }
        }
        let entries = self.components.iter().flat_map(|component| component.entries());
        for entry in entries {
            if entry.max_column().is_some_and(|column| access.is_hidden(column)) {
                access.hide_max_value(entry.base().name());
            }
        }
        Ok(access)
    }

    /// Lists in `list` what the form's layouts, fields, entries and actions check: their `visible_for`
    /// and `editable_for`, what their related values ask, and each action's own `authorize`.
    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        for component in &self.components {
            for restriction in component.restrictions() {
                list.field(Some(restriction.ability));
            }
            for entry in component.entries() {
                list.field(entry.base().visible_ability());
            }
            for action in component.form_actions() {
                list.record(action.ability(), action.decider());
            }
        }
        for button in &self.save_buttons {
            list.field(button.visible_ability());
        }
        for field in self.fields() {
            for ability in field.own_abilities() {
                list.field(Some(ability));
            }
            for (ability, decider) in field.related_value().into_iter().flat_map(|value| value.abilities()) {
                list.record(Some(ability), Some(decider));
            }
            if let Some(items) = field.items() {
                items.list_abilities(list);
            }
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn abilities(&self) -> Vec<ComponentAbility> {
        let mut abilities = Vec::new();
        for restriction in self.components.iter().flat_map(|component| component.restrictions()) {
            for field in restriction.fields {
                abilities.extend(ComponentAbility::field(
                    field.name(),
                    Decides::Visible,
                    restriction.ability,
                ));
            }
        }
        for field in self.fields() {
            for (decides, ability) in field.abilities() {
                abilities.extend(ComponentAbility::field(field.name(), decides, ability));
            }
            if let Some(items) = field.items() {
                abilities.extend(items.abilities(field.name()));
            }
        }
        abilities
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
            format_states(self.fields(), attributes)?;
        }
        Ok(record)
    }

    /// The form's schema.
    pub fn to_schema(&self) -> schema::Form {
        self.to_schema_for(&FieldAccess::default())
    }

    /// The form as one user may see it, by their `access` (see [`FormComponentSpec::to_schema_for`]).
    pub fn to_schema_for(&self, access: &FieldAccess) -> schema::Form {
        schema::Form {
            columns: self.columns,
            max_width: self.max_width,
            table_of_contents: self.table_of_contents,
            locked: false,
            locales: self.has_translatable().then(super::translatable::current).flatten(),
            save_buttons: self
                .save_buttons
                .iter()
                .filter_map(|button| button.to_schema(self, access))
                .collect(),
            components: self
                .components
                .iter()
                .filter_map(|component| component.to_schema_for(access))
                .collect(),
        }
    }

    /// The form as `user` may see it, and what they may do with its fields.
    pub async fn schema_for<U: Send + Sync + 'static>(&self, user: &U) -> laravel::Result<(schema::Form, FieldAccess)> {
        let access = self.access(user).await?;
        Ok((self.to_schema_for(&access), access))
    }
}

// Turns the values of `fields` in `attributes` from what the record stores into what the form starts with.
pub(crate) fn format_states<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    attributes: &mut Map<String, Value>,
) -> laravel::Result<()> {
    for field in fields {
        if let Some(value) = attributes.get_mut(field.name()) {
            *value = field.hydrate_state(format_items(field, value.take())?)?;
        }
    }
    Ok(())
}

/// `fields` with one for each column: of two that write it, each on a page of its own, the one that `operation`'s page
/// shows.
pub(crate) fn fields_of_page<'a>(fields: impl IntoIterator<Item = &'a Field>, operation: Operation) -> Vec<&'a Field> {
    let mut chosen: Vec<&Field> = Vec::new();
    for field in fields {
        match chosen.iter_mut().find(|other| other.name() == field.name()) {
            Some(other) if other.is_hidden_on(operation) => *other = field,
            Some(_) => {}
            None => chosen.push(field),
        }
    }
    chosen
}

/// The first field of `fields` on the column `name`: of two, the one that `operation`'s page shows.
pub(crate) fn field_of_page<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    name: &str,
    operation: Operation,
) -> Option<&'a Field> {
    fields
        .into_iter()
        .filter(|field| field.name() == name)
        .min_by_key(|field| field.is_hidden_on(operation))
}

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
