use std::any::{Any, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Map, Value};

use super::fields::repeater::Items;
use super::{
    Field, FieldAccess, FormSpec, FormValue, IntoInput, ItemList, Operation, fields_of_page, item_form_fields,
    relation_name,
};
use crate::icon_nodes;
use crate::model_column::{HasRelation, ModelColumn};
use crate::resource::BoxFuture;
use crate::schema::{FieldPatch, FormStatePatch, SelectOption};
use crate::table::option_text;

/// The state of a form of the model `M` as the browser holds it when one of its live fields
/// changes, which the field's [`after_state_updated`](crate::form::TextInput::after_state_updated)
/// reads and changes: the values of the fields that the user may see, typed by their columns, and
/// how the page shows each field.
///
/// What the hook changes is what the page shows: the save validates by the fields' own rules and
/// expressions, which the server evaluates again. A field that a save must leave out or require
/// takes `visible_when`, `disabled_when` or `required_when`, and a hook sets the values that the
/// expressions read.
pub struct FormState<M> {
    operation: Operation,
    values: Map<String, Value>,
    patch: FormStatePatch,
    lists: Lists,
    model: PhantomData<fn() -> M>,
}

// Those of the repeaters that the user sees in a form, by name.
type Lists = Arc<BTreeMap<&'static str, List>>;

#[derive(Debug)]
struct List {
    // The values that an added item starts with.
    start: Map<String, Value>,
    // Whether the user may not change the list.
    is_locked: bool,
    max: Option<usize>,
    lists: Lists,
}

impl<M> FormState<M> {
    // One whose lists take no item.
    pub(crate) fn empty() -> Self {
        Self::new(Operation::Create, Map::new(), Lists::default())
    }

    fn new(operation: Operation, values: Map<String, Value>, lists: Lists) -> Self {
        Self {
            operation,
            values,
            patch: FormStatePatch::default(),
            lists,
            model: PhantomData,
        }
    }

    /// The page the form is on: the create page or the edit page.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// The value of `column`'s field, as its field writes it, after what the hook set. `None` when
    /// the state has no value for it that the column takes, such as a field the user may not see:
    /// an `Option` column's empty value is `Some(None)`.
    pub fn get<C>(&self, column: C) -> Option<<C::Value as FormValue>::Input>
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        <C::Value as FormValue>::decode(self.values.get(column.name())?.clone())
    }

    /// The items of the [`Repeater`](crate::form::Repeater) of `list`, a has-many relation or a JSON
    /// column, in their order and after what their own hooks set, each the state of its own fields, as
    /// in a repeater's hook that sums them:
    ///
    /// ```ignore
    /// Repeater::has_many(Order::items).schema(order_item).after_state_updated(
    ///     async |state: &mut FormState<Order>, _: &User| {
    ///         let prices = state.items(Order::items).into_iter().filter_map(|item| item.get(OrderItem::price));
    ///         state.set(Order::total, prices.sum::<Decimal>());
    ///         Ok(())
    ///     },
    /// )
    /// ```
    ///
    /// They are copies: [`items_mut`](Self::items_mut) changes them. Empty where the user may not see
    /// the repeater.
    pub fn items<L, By>(&self, list: L) -> Vec<FormState<L::Item>>
    where
        L: ItemsIn<M, By>,
    {
        self.placed_items(list.list_name()).map(|(_, item)| item).collect()
    }

    /// The [`items`](Self::items) of `list`, whose fields the hook sets and to which it
    /// [`add`](ItemsMut::add)s, as in a repeater's hook that numbers its lines:
    ///
    /// ```ignore
    /// Repeater::has_many(Order::lines).schema(line).after_state_updated(
    ///     async |state: &mut FormState<Order>, _: &User| {
    ///         for (line, position) in state.items_mut(Order::lines).iter_mut().zip(1..) {
    ///             line.set(OrderLine::position, position);
    ///         }
    ///         Ok(())
    ///     },
    /// )
    /// ```
    ///
    /// The form takes what the hook set once it lets go of them. Setting an item's field runs no
    /// other hook, and a field that the user may not see or change keeps its own value.
    pub fn items_mut<L, By>(&mut self, list: L) -> ItemsMut<'_, L::Item>
    where
        L: ItemsIn<M, By>,
    {
        let name = list.list_name();
        let (places, items) = self.placed_items(name).map(|(place, item)| (Some(place), item)).unzip();
        ItemsMut {
            items,
            places,
            name,
            operation: self.operation,
            list: self.lists.get(name),
            values: &mut self.values,
            patch: &mut self.patch,
        }
    }

    fn placed_items<R>(&self, name: &str) -> impl Iterator<Item = (usize, FormState<R>)> {
        let operation = self.operation;
        let lists = self
            .lists
            .get(name)
            .map(|list| Arc::clone(&list.lists))
            .unwrap_or_default();
        let items = self.values.get(name).and_then(Value::as_array);
        items
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(move |(place, item)| {
                let values = item.as_object()?.clone();
                Some((place, FormState::new(operation, values, Arc::clone(&lists))))
            })
    }

    /// Sets the value of `column`'s field, of the type its field writes, as in
    /// `set(Meetup::capacity, 120)`. The page shows it as if the user had entered it.
    pub fn set<C>(&mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>)
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        let name = column.name();
        // What was set of the items of a list goes with the items that it replaces.
        drop_items(&mut self.patch, name);
        self.values.insert(name.to_owned(), value.clone());
        self.patch.state.insert(name.to_owned(), value);
    }

    /// Replaces the options that `column`'s select offers with `(value, label)` pairs, as
    /// [`Select::options`](crate::form::Select::options) takes them. The save still checks the
    /// choice against the select's own options, so these narrow them.
    ///
    /// # Errors
    ///
    /// A server error when an option's value doesn't serialize to text or a number.
    pub fn set_options<C, O, L>(&mut self, column: C, options: impl IntoIterator<Item = (O, L)>) -> laravel::Result<()>
    where
        C: ModelColumn<M>,
        O: Serialize,
        L: Into<String>,
    {
        let name = column.name();
        let options = options
            .into_iter()
            .map(|(value, label)| {
                let value = option_text(&serde_json::to_value(value)?).ok_or_else(|| {
                    laravel::abort_with(
                        500,
                        format!("an option of the `{name}` select must serialize to a string or a number"),
                    )
                })?;
                Ok(SelectOption::new(value, label))
            })
            .collect::<laravel::Result<_>>()?;
        self.field(name).options = Some(options);
        Ok(())
    }

    /// Hides `column`'s field from the page, or shows it again, whatever its schema says. Its
    /// expressions still hide it while they hold.
    pub fn set_hidden<C: ModelColumn<M>>(&mut self, column: C, hidden: bool) {
        self.field(column.name()).hidden = Some(hidden);
    }

    /// Shows `column`'s field required on the page, or not. Its rules and expressions still require
    /// it on the save.
    pub fn set_required<C: ModelColumn<M>>(&mut self, column: C, required: bool) {
        self.field(column.name()).required = Some(required);
    }

    /// Shows `column`'s field disabled on the page, or not, so that it submits nothing while
    /// disabled. Its schema and expressions still disable it.
    pub fn set_disabled<C: ModelColumn<M>>(&mut self, column: C, disabled: bool) {
        self.field(column.name()).disabled = Some(disabled);
    }

    fn field(&mut self, name: &str) -> &mut FieldPatch {
        self.patch.fields.entry(name.to_owned()).or_default()
    }

    pub(crate) fn of<N>(self) -> FormState<N> {
        FormState {
            operation: self.operation,
            values: self.values,
            patch: self.patch,
            lists: self.lists,
            model: PhantomData,
        }
    }
}

impl<M> fmt::Debug for FormState<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormState")
            .field("operation", &self.operation)
            .field("values", &self.values)
            .field("patch", &self.patch)
            .finish()
    }
}

// Whether `path` is that of a field in an item of the list `name`.
fn is_in(path: &str, name: &str) -> bool {
    path.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'))
}

// Leaves out what `patch` says of the items of the list `name`, as its items are other ones.
fn drop_items(patch: &mut FormStatePatch, name: &str) {
    patch.state.retain(|path, _| !is_in(path, name));
    patch.fields.retain(|path, _| !is_in(path, name));
    patch.items.retain(|path, _| path != name && !is_in(path, name));
}

/// A list that a [`Repeater`](crate::form::Repeater) repeats in a form of `M`: a has-many relation,
/// such as `Order::lines`, or a JSON column of items that derive [`halogen::Input`](crate::Input).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of items in a form of `{M}`",
    label = "expected a has-many relation of `{M}`, or its column that holds a JSON list of items"
)]
pub trait ItemsIn<M, By> {
    /// What an item is: the related model, or the column's item.
    type Item;

    /// The name of the repeater's field.
    fn list_name(&self) -> &'static str;
}

/// The list is a relation.
#[derive(Debug)]
pub struct ByRelation<Q>(PhantomData<fn() -> Q>);

/// The list is a column.
#[derive(Debug)]
pub struct ByColumn;

impl<M, R, Q> ItemsIn<M, ByRelation<Q>> for R
where
    R: Fn(&M) -> Q + 'static,
    M: HasRelation<R>,
{
    type Item = <M as HasRelation<R>>::Related;

    fn list_name(&self) -> &'static str {
        relation_name::<R>()
    }
}

impl<M, C> ItemsIn<M, ByColumn> for C
where
    C: ModelColumn<M>,
    C::Value: ItemList,
{
    type Item = <C::Value as ItemList>::Item;

    fn list_name(&self) -> &'static str {
        self.name()
    }
}

/// The items of a list as a hook changes them, which [`FormState::items_mut`] gives: a slice of their
/// states, to which it [`add`](Self::add)s and of which it [`retain`](Self::retain)s some. The form
/// takes them back when the hook lets go of it.
pub struct ItemsMut<'a, R> {
    items: Vec<FormState<R>>,
    // Where each was in the list, or none for an added one.
    places: Vec<Option<usize>>,
    name: &'static str,
    operation: Operation,
    list: Option<&'a List>,
    values: &'a mut Map<String, Value>,
    patch: &'a mut FormStatePatch,
}

impl<R> ItemsMut<'_, R> {
    /// Adds an item at the end, which starts at its fields' defaults as one that the user adds does,
    /// for the hook to fill:
    ///
    /// ```ignore
    /// if let Some(line) = state.items_mut(Order::lines).add() {
    ///     line.set(OrderLine::product_id, product.id);
    /// }
    /// ```
    ///
    /// `None` when the list already holds its repeater's [`max_items`](crate::form::Repeater::max_items),
    /// or the user may not change it.
    pub fn add(&mut self) -> Option<&mut FormState<R>> {
        let list = self.list.filter(|list| !list.is_locked)?;
        if list.max.is_some_and(|max| self.items.len() >= max) {
            return None;
        }
        let item = FormState::new(self.operation, list.start.clone(), Arc::clone(&list.lists));
        self.places.push(None);
        self.items.push(item);
        self.items.last_mut()
    }

    /// Keeps the items for which `keep` holds and removes the others, as in
    /// `retain(|line| line.get(OrderLine::quantity) != Some(0))`. The save checks what the user may
    /// delete and the repeater's [`min_items`](crate::form::Repeater::min_items), as it does for an
    /// item that the user deletes. A list that the user may not change keeps its items.
    pub fn retain(&mut self, mut keep: impl FnMut(&FormState<R>) -> bool) {
        if self.list.is_none_or(|list| list.is_locked) {
            return;
        }
        let items = self.items.drain(..).zip(self.places.drain(..));
        (self.items, self.places) = items.filter(|(item, _)| keep(item)).unzip();
    }
}

impl<R> Deref for ItemsMut<'_, R> {
    type Target = [FormState<R>];

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<R> DerefMut for ItemsMut<'_, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.items
    }
}

impl<R> fmt::Debug for ItemsMut<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(&self.items).finish()
    }
}

impl<R> Drop for ItemsMut<'_, R> {
    fn drop(&mut self) {
        let sent = match self.values.get_mut(self.name) {
            Some(Value::Array(list)) => std::mem::take(list),
            _ if self.items.is_empty() => return,
            _ => Vec::new(),
        };
        let mut changed = FormStatePatch::default();
        let mut items = self.items.drain(..).zip(self.places.drain(..)).peekable();
        let mut from = Vec::new();
        let mut list = Vec::new();
        let mut put = |place, value, patch| {
            extend(&mut changed, within(&format!("{}.{}", self.name, list.len()), patch));
            from.push(place);
            list.push(value);
        };
        let count = sent.len();
        for (place, value) in sent.into_iter().enumerate() {
            match items.next_if(|(_, kept)| *kept == Some(place)) {
                Some((item, _)) => put(Some(place), Value::Object(item.values), item.patch),
                // What is no item stays, as the save refuses it.
                None if !value.is_object() => put(Some(place), value, FormStatePatch::default()),
                None => {}
            }
        }
        for (item, _) in items {
            put(None, Value::Object(item.values), item.patch);
        }
        if !from.iter().copied().eq((0..count).map(Some)) {
            changed.items.insert(self.name.to_owned(), from);
        }
        self.values.insert(self.name.to_owned(), Value::Array(list));
        then(self.patch, changed, self.values);
    }
}

// Adds to `patch` what a hook changed after it, whose paths name the items by where that one left them, and which left
// the form with `values`.
fn then(patch: &mut FormStatePatch, mut next: FormStatePatch, values: &Map<String, Value>) {
    for list in next.state.keys() {
        drop_items(patch, list);
    }
    let items = std::mem::take(&mut next.items);
    // The outer lists come first, whose places the paths of the others name.
    for (list, from) in &items {
        place_items(patch, list, from);
    }
    let whole: Vec<String> = patch
        .state
        .keys()
        .filter(|list| items.keys().any(|path| path == *list || is_in(path, list)))
        .cloned()
        .collect();
    extend(patch, next);
    // A list that was set whole goes whole again.
    for list in whole {
        drop_items(patch, &list);
        if let Some(value) = value_at(values, &list) {
            patch.state.insert(list, value.clone());
        }
    }
}

fn extend(patch: &mut FormStatePatch, next: FormStatePatch) {
    patch.state.extend(next.state);
    patch.items.extend(next.items);
    patch.icon_nodes.extend(next.icon_nodes);
    for (path, shown) in next.fields {
        let field = patch.fields.entry(path).or_default();
        field.options = shown.options.or(field.options.take());
        field.hidden = shown.hidden.or(field.hidden);
        field.required = shown.required.or(field.required);
        field.disabled = shown.disabled.or(field.disabled);
    }
}

// Names what `patch` says of the items of `list` by the places that they have after a change of them, `from` which each
// comes.
fn place_items(patch: &mut FormStatePatch, list: &str, from: &[Option<usize>]) {
    let moved = |path: &str| {
        let Some(rest) = path.strip_prefix(list).and_then(|rest| rest.strip_prefix('.')) else {
            return Some(path.to_owned());
        };
        let (place, rest) = rest.split_once('.')?;
        let place = Some(place.parse().ok()?);
        let after = from.iter().position(|before| *before == place)?;
        Some(format!("{list}.{after}.{rest}"))
    };
    patch.state = std::mem::take(&mut patch.state)
        .into_iter()
        .filter_map(|(path, value)| Some((moved(&path)?, value)))
        .collect();
    patch.fields = std::mem::take(&mut patch.fields)
        .into_iter()
        .filter_map(|(path, field)| Some((moved(&path)?, field)))
        .collect();
    patch.items = std::mem::take(&mut patch.items)
        .into_iter()
        .filter_map(|(path, items)| Some((moved(&path)?, items)))
        .collect();
    let from = match patch.items.get(list) {
        Some(before) => from.iter().map(|place| before[(*place)?]).collect(),
        None => from.to_vec(),
    };
    patch.items.insert(list.to_owned(), from);
}

fn value_at<'v>(values: &'v Map<String, Value>, path: &str) -> Option<&'v Value> {
    match path.split_once('.') {
        Some((name, rest)) => values.get(name)?.pointer(&pointer(rest)),
        None => values.get(path),
    }
}

fn value_at_mut<'v>(values: &'v mut Map<String, Value>, path: &str) -> Option<&'v mut Value> {
    match path.split_once('.') {
        Some((name, rest)) => values.get_mut(name)?.pointer_mut(&pointer(rest)),
        None => values.get_mut(path),
    }
}

fn pointer(path: &str) -> String {
    format!("/{}", path.replace('.', "/"))
}

/// A field's [`after_state_updated`](crate::form::TextInput::after_state_updated) hook: an
/// `async fn`, or an async closure, that takes the form's state and the user, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an `after_state_updated` hook of a `FormState<{M}>` for a `{U}`",
    label = "expected an async closure or function that takes `&mut FormState<{M}>` and `&{U}`",
    note = "write it as `async |state: &mut FormState<{M}>, user: &{U}| {{ .. }}`, or as an `async fn` of those \
            arguments, returning `laravel::Result<()>`; its future must be `Send`"
)]
pub trait StateUpdated<'s, M: 's, U: 's>: Fn(&'s mut FormState<M>, &'s U) -> Self::Future {
    /// The hook's future.
    type Future: Future<Output = laravel::Result<()>> + Send + 's;
}

impl<'s, M: 's, U: 's, F, Fut> StateUpdated<'s, M, U> for F
where
    F: Fn(&'s mut FormState<M>, &'s U) -> Fut,
    Fut: Future<Output = laravel::Result<()>> + Send + 's,
{
    type Future = Fut;
}

type HookFn = dyn for<'s> Fn(&'s mut FormState<()>, &'s (dyn Any + Send + Sync)) -> BoxFuture<'s, ()> + Send + Sync;

#[derive(Clone)]
pub(crate) struct StateHook(Arc<HookFn>);

impl StateHook {
    pub(crate) fn new<M, U, F>(owner: String, hook: F) -> Self
    where
        M: 'static,
        U: Send + Sync + 'static,
        F: for<'s> StateUpdated<'s, M, U> + Send + Sync + 'static,
    {
        let hook = Arc::new(hook);
        let owner: Arc<str> = owner.into();
        Self(Arc::new(move |state, user| {
            let (hook, owner) = (Arc::clone(&hook), Arc::clone(&owner));
            Box::pin(async move {
                let user = user.downcast_ref::<U>().ok_or_else(|| {
                    laravel::abort_with(
                        500,
                        format!("{owner} takes a `{}`, not the panel's user", type_name::<U>()),
                    )
                })?;
                let mut typed = std::mem::replace(state, FormState::empty()).of::<M>();
                let updated = hook(&mut typed, user).await;
                *state = typed.of();
                updated
            })
        }))
    }
}

impl StateHook {
    pub(crate) async fn run(&self, state: &mut FormState<()>, user: &(dyn Any + Send + Sync)) -> laravel::Result<()> {
        (self.0)(state, user).await
    }
}

impl fmt::Debug for StateHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StateHook")
    }
}

pub(crate) struct Reach<'a> {
    fields: &'a [&'a Field],
    access: &'a FieldAccess,
    operation: Operation,
}

impl<'a> Reach<'a> {
    pub(crate) fn new(fields: &'a [&'a Field], access: &'a FieldAccess, operation: Operation) -> Self {
        Self {
            fields,
            access,
            operation,
        }
    }

    pub(crate) fn operation(&self) -> Operation {
        self.operation
    }

    pub(crate) fn is_shown(&self, name: &str) -> bool {
        !self.access.is_hidden(name)
            && self
                .fields
                .iter()
                .any(|field| field.name() == name && !field.is_hidden_on(self.operation))
    }

    pub(crate) fn is_writable(&self, name: &str) -> bool {
        !self.access.is_locked(name)
            && self
                .fields
                .iter()
                .any(|field| field.name() == name && field.is_writable_on(self.operation))
    }

    // A read-only field shows what a hook sets, though no save writes it.
    fn is_settable(&self, name: &str) -> bool {
        !self.access.is_locked(name)
            && self.fields.iter().any(|field| {
                field.name() == name && !field.is_hidden_on(self.operation) && !field.is_disabled_on(self.operation)
            })
    }

    // Whether `is` holds of the field at `path`, and of each list that it is in.
    fn holds(&self, path: &str, is: fn(&Reach<'_>, &str) -> bool) -> bool {
        let Some((list, rest)) = path.split_once('.') else {
            return is(self, path);
        };
        let field = self.shown_fields().find(|field| field.name() == list);
        let items = field.and_then(Field::items);
        let (Some(kind), Some((_, rest))) = (items.and_then(|items| items.kinds().pop()), rest.split_once('.')) else {
            return false;
        };
        let fields: Vec<&Field> = kind.form.fields().collect();
        is(self, list) && Reach::new(&fields, self.access.items(list), self.operation).holds(rest, is)
    }

    /// The form of `input` as a hook of `user`'s reads and changes it.
    pub(crate) async fn state(
        &self,
        input: Map<String, Value>,
        user: &(dyn Any + Send + Sync),
    ) -> laravel::Result<FormState<()>> {
        let values = input.into_iter().filter(|(name, _)| self.is_shown(name)).collect();
        Ok(FormState::new(self.operation, values, self.lists(user, false).await?))
    }

    fn shown_fields(&self) -> impl Iterator<Item = &'a Field> {
        fields_of_page(self.fields.iter().copied(), self.operation)
            .into_iter()
            .filter(|field| self.is_shown(field.name()))
    }

    // Boxed, since an item has lists of its own.
    fn lists<'s>(&'s self, user: &'s (dyn Any + Send + Sync), is_locked: bool) -> BoxFuture<'s, Lists> {
        Box::pin(async move {
            let mut lists = BTreeMap::new();
            for field in self.shown_fields() {
                let items = field.items();
                let (Some(counts), Some(kind)) = (
                    items.and_then(Items::counts),
                    items.and_then(|items| items.kinds().pop()),
                ) else {
                    continue;
                };
                let fields: Vec<&Field> = kind.form.fields().collect();
                let item = Reach::new(&fields, self.access.items(field.name()), self.operation);
                let is_locked = is_locked || !self.is_settable(field.name());
                let nested = item.lists(user, is_locked).await?;
                let list = List {
                    start: item.start(&nested, user).await?,
                    is_locked,
                    max: counts.max,
                    lists: nested,
                };
                lists.insert(field.name(), list);
            }
            Ok(Arc::new(lists))
        })
    }

    // What an added item starts with.
    async fn start(&self, lists: &Lists, user: &(dyn Any + Send + Sync)) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        for field in self.shown_fields() {
            let value = match (lists.get(field.name()), field.items().and_then(Items::counts)) {
                (Some(list), Some(counts)) if counts.start > 0 => {
                    Some(vec![Value::Object(list.start.clone()); counts.start].into())
                }
                _ => match field.hydrated_default(user).await? {
                    Some(value) => Some(value),
                    None => field.default_value().cloned(),
                },
            };
            values.extend(value.map(|value| (field.name().to_owned(), value)));
        }
        Ok(values)
    }

    pub(crate) fn patch(&self, state: FormState<()>) -> FormStatePatch {
        let mut patch = state.patch;
        patch
            .state
            .retain(|path, _| self.holds(path, |reach, name| reach.is_settable(name)));
        for (path, value) in &mut patch.state {
            self.access.leave_out_of_change(path, value);
        }
        patch
            .fields
            .retain(|path, _| self.holds(path, |reach, name| reach.is_shown(name)));
        let options = patch.fields.values().filter_map(|field| field.options.as_ref());
        patch.icon_nodes = icon_nodes::of_icons(options.flatten().filter_map(|option| option.icon));
        patch
    }
}

impl FieldAccess {
    // An item's own list is set whole as the form's are.
    fn leave_out_of_change(&self, path: &str, value: &mut Value) {
        if let Some((list, item)) = path.split_once('.') {
            if let Some((_, name)) = item.split_once('.') {
                self.items(list).leave_out_of_change(name, value);
            }
            return;
        }
        *value = self.unseen().left_out_of_field(path, value.take());
    }
}

pub(crate) async fn update_state(
    fields: &[&Field],
    access: &FieldAccess,
    operation: Operation,
    field: &str,
    mut input: Map<String, Value>,
    user: &(dyn Any + Send + Sync),
) -> laravel::Result<FormStatePatch> {
    access.unseen().leave_out_of(&mut input);
    let (patch, _) = update_in(fields, access, operation, field, input, user, false).await?;
    Ok(patch)
}

impl FormSpec {
    pub(crate) async fn updated_state<U: Send + Sync + 'static>(
        &self,
        user: &U,
        operation: Operation,
        field: &str,
        state: Map<String, Value>,
    ) -> laravel::Result<FormStatePatch> {
        let fields: Vec<_> = self.fields().collect();
        update_state(&fields, &self.field_access(user).await?, operation, field, state, user).await
    }
}

// What the hooks changed, and the form's values after them.
fn update_in<'a>(
    fields: &'a [&'a Field],
    access: &'a FieldAccess,
    operation: Operation,
    field: &'a str,
    input: Map<String, Value>,
    user: &'a (dyn Any + Send + Sync),
    locked: bool,
) -> BoxFuture<'a, (FormStatePatch, Map<String, Value>)> {
    Box::pin(async move {
        let reach = Reach::new(fields, access, operation);
        let shown = |name: &str| {
            fields_of_page(fields.iter().copied(), operation)
                .into_iter()
                .find(|candidate| candidate.name() == name)
                .filter(|_| reach.is_shown(name))
                .ok_or_else(|| laravel::abort(404))
        };
        let Some((list, path)) = field.split_once('.') else {
            let hook = shown(field)?.state_hook().ok_or_else(|| laravel::abort(404))?;
            if locked || !reach.is_writable(field) {
                return Err(laravel::abort(403));
            }
            return reach.run(hook, input, user).await;
        };
        let field = shown(list)?;
        let items = field.items().ok_or_else(|| laravel::abort(404))?;
        let value = input.get(list).ok_or_else(|| laravel::abort(404))?;
        let (item, name) = items
            .item_at(list, value, path, access)
            .ok_or_else(|| laravel::abort(404))?;
        let item_fields: Vec<&Field> = item.form.fields().collect();
        let locked = locked || !reach.is_writable(list);
        let (patch, values) = update_in(
            &item_fields,
            item.access,
            operation,
            name,
            item.values.clone(),
            user,
            locked,
        )
        .await?;
        let path = item.path;
        let mut patch = within(&path, patch);
        let mut input = input;
        if let Some(item) = value_at_mut(&mut input, &path) {
            *item = Value::Object(values);
        }
        // The change of an item is one of its list too.
        if let Some(hook) = field.state_hook() {
            let (of_list, values) = reach.run(hook, input, user).await?;
            then(&mut patch, of_list, &values);
            input = values;
        }
        Ok((patch, input))
    })
}

impl Reach<'_> {
    async fn run(
        &self,
        hook: &StateHook,
        input: Map<String, Value>,
        user: &(dyn Any + Send + Sync),
    ) -> laravel::Result<(FormStatePatch, Map<String, Value>)> {
        let mut state = self.state(input.clone(), user).await?;
        hook.run(&mut state, user).await?;
        let lists = Arc::clone(&state.lists);
        let patch = self.patch(state);
        let values = applied(input, &patch, &lists);
        Ok((patch, values))
    }
}

// `values` with what `patch` changed in them, as the page shows them.
fn applied(mut values: Map<String, Value>, patch: &FormStatePatch, lists: &Lists) -> Map<String, Value> {
    for (path, from) in &patch.items {
        let start = list_at(lists, path).map(|list| Value::Object(list.start.clone()));
        if let Some(items) = value_at_mut(&mut values, path) {
            let sent = items.take();
            let item = |place: &Option<usize>| place.map_or(start.clone(), |place| sent.get(place).cloned());
            *items = from.iter().filter_map(item).collect();
        }
    }
    for (path, value) in &patch.state {
        let (item, name) = path.rsplit_once('.').unzip();
        let item = match item {
            Some(item) => value_at_mut(&mut values, item).and_then(Value::as_object_mut),
            None => Some(&mut values),
        };
        if let Some(item) = item {
            item.insert(name.unwrap_or(path).to_owned(), value.clone());
        }
    }
    values
}

fn list_at<'l>(lists: &'l Lists, path: &str) -> Option<&'l List> {
    let mut segments = path.splitn(3, '.');
    let list = lists.get(segments.next()?)?;
    match segments.nth(1) {
        Some(rest) => list_at(&list.lists, rest),
        None => Some(list),
    }
}

fn within(path: &str, patch: FormStatePatch) -> FormStatePatch {
    FormStatePatch {
        state: patch
            .state
            .into_iter()
            .map(|(name, value)| (format!("{path}.{name}"), value))
            .collect(),
        fields: patch
            .fields
            .into_iter()
            .map(|(name, field)| (format!("{path}.{name}"), field))
            .collect(),
        items: patch
            .items
            .into_iter()
            .map(|(name, items)| (format!("{path}.{name}"), items))
            .collect(),
        ..patch
    }
}

pub(crate) fn hydrate_extra_inputs(fields: &[&Field], record: &mut Value) -> laravel::Result<()> {
    let Value::Object(values) = record else {
        return Ok(());
    };
    for field in fields.iter().filter(|field| field.is_extra_input()) {
        if let Some(value) = values.get_mut(field.name()) {
            *value = field.hydrate_state(value.take())?;
        }
    }
    Ok(())
}

pub(crate) fn live_fields<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Vec<String> {
    let fields: Vec<&Field> = fields.into_iter().collect();
    fields
        .iter()
        .map(|field| (field.name().to_owned(), *field))
        .chain(item_form_fields(fields.iter().copied()))
        .filter(|(_, field)| field.state_hook().is_some())
        .map(|(path, _)| path)
        .collect()
}

// Only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send
// their state.
pub(crate) fn live_fields_problem(form: &FormSpec, owner: &str) -> Option<String> {
    let names: Vec<String> = live_fields(form.fields())
        .into_iter()
        .map(|path| format!("`{path}`"))
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "{owner} can't run the `after_state_updated` of {}: only the forms of a resource, of a relation manager and \
             of a schema page that submits, and an action's modal, send their state, so remove it",
            names.join(", ")
        )
    })
}

// Only the forms of a resource, a relation manager, a schema page with a submit and an action's modal run it.
pub(crate) fn after_validation_problem(form: &FormSpec, owner: &str) -> Option<String> {
    let steps: Vec<String> = form
        .steps()
        .filter(|step| step.after_validation_hook().is_some())
        .map(|step| format!("`{}`", step.label()))
        .collect();
    (!steps.is_empty()).then(|| {
        format!(
            "{owner} can't run the `after_validation` of the step {}: only the forms of a resource, a relation \
             manager, a schema page with a submit and an action's modal run it, so remove it",
            steps.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use laravel::db::Json;
    use serde::Deserialize;

    use super::*;
    use crate::action::{Input, InputField};
    use crate::form::{Form, FormComponent, Repeater, Select, Step, TextInput, Toggle, Wizard};
    use crate::model_column::fixtures::{Comment, Post};
    use crate::ready::ready;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    struct Editor;

    async fn fill_views(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        let title = state.get(Post::TITLE).unwrap_or_default();
        let views = state.get(Post::VIEWS).unwrap_or_default();
        state.set(Post::VIEWS, views + i32::try_from(title.len()).unwrap());
        state.set(Post::BODY, "Filled in");
        state.set_hidden(Post::PUBLISHED, true);
        state.set_required(Post::BODY, true);
        state.set_options(Post::ID, [(1, "One"), (2, "Two")])?;
        Ok(())
    }

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE).after_state_updated(fill_views),
            TextInput::new(Post::VIEWS),
            TextInput::new(Post::BODY).read_only(),
            Select::new(Post::ID).options([(1, "One"), (2, "Two"), (3, "Three")]),
            Toggle::new(Post::PUBLISHED).live_on_blur(),
        ))
    }

    fn update(form: &Form<Post>, access: &FieldAccess, field: &str, input: Value) -> laravel::Result<FormStatePatch> {
        let fields: Vec<&Field> = form.fields().collect();
        ready(update_state(
            &fields,
            access,
            Operation::Create,
            field,
            object(input),
            &Editor,
        ))
    }

    #[test]
    fn a_list_that_a_hook_sets_whole_keeps_out_what_the_user_may_not_see() {
        let mut access = FieldAccess::hiding_item_fields(&["items"], &[]);
        let nested = FieldAccess::hiding_item_fields(&["parts"], &["cost"]);
        access.items.insert("items".to_owned(), nested);
        let mut value = json!([{ "name": "Lens", "cost": 5 }]);

        access.leave_out_of_change("items.0.parts", &mut value);

        assert_eq!(value, json!([{ "name": "Lens" }]));
    }

    #[test]
    fn a_live_field_says_when_it_sends_the_state() {
        let form = form();
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["live"], json!({}));
        assert!(
            schema["components"][4].get("live").is_none(),
            "a field without a hook has nothing to send"
        );
        let debounced = TextInput::new(Post::TITLE)
            .live_debounced(std::time::Duration::from_millis(500))
            .after_state_updated(fill_views);
        assert_eq!(
            serde_json::to_value(Box::new(debounced).into_spec().to_schema()).unwrap()["live"],
            json!({ "debounce": 500 })
        );
    }

    #[test]
    fn the_hook_answers_with_what_the_user_may_see_and_change() {
        let form = form();
        let input = json!({ "title": "Hello", "views": "2", "unknown": true });
        let patch = update(&form, &FieldAccess::default(), "title", input).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "state": { "body": "Filled in", "views": 7 },
                "fields": {
                    "body": { "required": true },
                    "published": { "hidden": true },
                    "id": { "options": [{ "value": "1", "label": "One" }, { "value": "2", "label": "Two" }] },
                },
            }),
            "a read-only field shows what the hook set"
        );

        let access = FieldAccess {
            hidden: crate::resource::unseen::Unseen::hiding(&["views", "published"]),
            ..FieldAccess::default()
        };
        let patch = update(&form, &access, "title", json!({ "title": "Hello", "views": 2 })).unwrap();
        assert_eq!(
            Value::Object(patch.state),
            json!({ "body": "Filled in" }),
            "a field hidden from the user is neither read nor set"
        );
        assert!(!patch.fields.contains_key("published"), "nor shown");
    }

    #[test]
    fn a_field_without_a_hook_or_that_the_user_may_not_change_is_refused() {
        let form = form();
        let access = FieldAccess::default();
        assert_eq!(update(&form, &access, "views", json!({})).unwrap_err().status(), 404);
        assert_eq!(update(&form, &access, "missing", json!({})).unwrap_err().status(), 404);
        let locked =
            Form::<Post>::new().components((TextInput::new(Post::TITLE).read_only().after_state_updated(fill_views),));
        assert_eq!(update(&locked, &access, "title", json!({})).unwrap_err().status(), 403);
    }

    #[test]
    fn a_hook_of_another_user_type_is_a_server_error() {
        let form = form();
        let fields: Vec<&Field> = form.fields().collect();
        let other = ready(update_state(
            &fields,
            &FieldAccess::default(),
            Operation::Create,
            "title",
            Map::new(),
            &"guest",
        ));
        assert_eq!(other.unwrap_err().status(), 500);
    }

    #[test]
    fn a_form_that_sends_no_state_names_its_live_fields() {
        assert_eq!(
            live_fields_problem(&form().spec, "the record page `seo`'s form").unwrap(),
            "the record page `seo`'s form can't run the `after_state_updated` of `title`: only the forms of a \
             resource, of a relation manager and of a schema page that submits, and an action's modal, send their \
             state, so remove it"
        );
        assert_eq!(
            live_fields_problem(&agenda().spec, "the record page `seo`'s form").unwrap(),
            "the record page `seo`'s form can't run the `after_state_updated` of `speakers.name`: only the forms of a \
             resource, of a relation manager and of a schema page that submits, and an action's modal, send their \
             state, so remove it",
            "a live field of a list's items is named by its path"
        );
        assert!(
            live_fields_problem(
                &Form::<Post>::new().components((TextInput::new(Post::TITLE),)).spec,
                "x"
            )
            .is_none()
        );
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Speaker {
        name: String,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        bio: Option<String>,
    }

    impl Speaker {
        const NAME: InputField<Self, String> = InputField::new("name");
        const ROLE: InputField<Self, Option<String>> = InputField::new("role");
        const BIO: InputField<Self, Option<String>> = InputField::new("bio");
    }

    impl Input for Speaker {}

    impl FormValue for Speaker {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Speakers;

    impl ModelColumn<Post> for Speakers {
        type Value = Json<Vec<Speaker>>;

        fn name(&self) -> &'static str {
            "speakers"
        }
    }

    async fn fill_role(state: &mut FormState<Speaker>, _: &Editor) -> laravel::Result<()> {
        let name = state.get(Speaker::NAME).unwrap_or_default();
        state.set(Speaker::ROLE, Some(format!("{name} speaks")));
        state.set(Speaker::BIO, Some("written".to_owned()));
        state.set_hidden(Speaker::BIO, true);
        Ok(())
    }

    fn agenda() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE),
            Repeater::new(Speakers).schema(|item| {
                item.components((
                    TextInput::new(Speaker::NAME).after_state_updated(fill_role),
                    TextInput::new(Speaker::ROLE),
                    TextInput::new(Speaker::BIO).read_only(),
                ))
            }),
        ))
    }

    fn speakers() -> Value {
        json!({
            "title": "Rust meetup",
            "speakers": [{ "name": "Ada" }, { "name": "Grace", "role": "host" }],
        })
    }

    #[test]
    fn an_items_hook_reads_and_sets_the_items_own_fields_by_their_paths() {
        let form = agenda();
        let patch = update(&form, &FieldAccess::default(), "speakers.1.name", speakers()).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "state": { "speakers.1.role": "Grace speaks", "speakers.1.bio": "written" },
                "fields": { "speakers.1.bio": { "hidden": true } },
            }),
            "the patch is keyed by the item's path"
        );
    }

    async fn announce(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        let ada = Speaker {
            name: "Ada".to_owned(),
            role: Some("host".to_owned()),
            bio: Some("Unpublished".to_owned()),
        };
        state.set(Speakers, vec![ada]);
        Ok(())
    }

    #[test]
    fn a_hook_answers_no_field_of_an_item_that_the_user_may_not_see() {
        let access = FieldAccess::hiding_item_fields(&["speakers"], &["bio"]);
        let of_item = update(&agenda(), &access, "speakers.1.name", speakers()).unwrap();
        assert_eq!(
            serde_json::to_value(&of_item).unwrap(),
            json!({ "state": { "speakers.1.role": "Grace speaks" } })
        );
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).after_state_updated(announce),
            Repeater::new(Speakers)
                .schema(|item| item.components((TextInput::new(Speaker::NAME), TextInput::new(Speaker::BIO)))),
        ));
        let of_list = update(&form, &access, "title", speakers()).unwrap();
        assert_eq!(
            serde_json::to_value(&of_list).unwrap(),
            json!({ "state": { "speakers": [{ "name": "Ada", "role": "host" }] } }),
            "a list that the hook sets whole leaves it out too"
        );
    }

    async fn shout(state: &mut FormState<Comment>, _: &Editor) -> laravel::Result<()> {
        let pin = state.get(Comment::PIN).unwrap_or_default();
        state.set(Comment::PIN, pin.to_uppercase());
        Ok(())
    }

    async fn sum_up(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        let pins = state.items(Post::comments).into_iter();
        let pins: Vec<String> = pins.filter_map(|comment| comment.get(Comment::PIN)).collect();
        state.set(Post::VIEWS, i32::try_from(pins.len()).unwrap());
        state.set(Post::TITLE, pins.join(" "));
        Ok(())
    }

    #[test]
    fn a_lists_hook_reads_its_items_after_their_own_hooks() {
        let form: Form<Post> = Form::new().components((
            TextInput::new(Post::TITLE).read_only(),
            TextInput::new(Post::VIEWS),
            Repeater::has_many(Post::comments)
                .schema(|comment| comment.components((TextInput::new(Comment::PIN).after_state_updated(shout),)))
                .after_state_updated(sum_up),
        ));
        let state = json!({ "title": "", "comments": [{ "pin": "one" }, { "pin": null }, { "pin": "two" }] });
        let of_list = update(&form, &FieldAccess::default(), "comments", state.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&of_list).unwrap(),
            json!({ "state": { "title": "one two", "views": 2 } }),
            "a value that isn't the column's is blank, and a read-only field shows what the hook set"
        );
        let of_item = update(&form, &FieldAccess::default(), "comments.0.pin", state.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&of_item).unwrap(),
            json!({ "state": { "comments.0.pin": "ONE", "title": "ONE two", "views": 2 } }),
        );
        let access = FieldAccess {
            read_only: vec!["title"],
            ..FieldAccess::hiding_item_fields(&["comments"], &["pin"])
        };
        assert_eq!(
            serde_json::to_value(update(&form, &access, "comments", state).unwrap()).unwrap(),
            json!({ "state": { "views": 0 } }),
            "an item's field that the user may not see is no value, and one that they may not change keeps its own"
        );
    }

    async fn number(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        for (comment, votes) in state.items_mut(Post::comments).iter_mut().zip(1..) {
            comment.set(Comment::VOTES, votes);
            comment.set_disabled(Comment::PIN, true);
        }
        let votes = state.items(Post::comments).into_iter();
        state.set(
            Post::VIEWS,
            votes.filter_map(|comment| comment.get(Comment::VOTES)).sum::<i32>(),
        );
        Ok(())
    }

    #[test]
    fn a_lists_hook_sets_the_fields_of_its_items() {
        let form: Form<Post> = Form::new().components((
            TextInput::new(Post::VIEWS),
            Repeater::has_many(Post::comments)
                .schema(|comment| {
                    comment.components((
                        TextInput::new(Comment::PIN).after_state_updated(shout),
                        TextInput::new(Comment::VOTES),
                    ))
                })
                .after_state_updated(number),
        ));
        let state = json!({ "comments": [{ "pin": "one", "votes": 9 }, { "pin": "two", "votes": 9 }] });
        let of_list = update(&form, &FieldAccess::default(), "comments", state.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&of_list).unwrap(),
            json!({
                "state": { "comments.0.votes": 1, "comments.1.votes": 2, "views": 3 },
                "fields": { "comments.0.pin": { "disabled": true }, "comments.1.pin": { "disabled": true } },
            }),
        );
        let of_item = update(&form, &FieldAccess::default(), "comments.0.pin", state.clone()).unwrap();
        assert_eq!(of_item.state["comments.0.pin"], "ONE", "the item's own hook runs first");
        let access = FieldAccess::hiding_item_fields(&["comments"], &["votes"]);
        assert_eq!(
            serde_json::to_value(update(&form, &access, "comments", state).unwrap().state).unwrap(),
            json!({ "views": 3 }),
            "an item's field that the user may not see keeps its own value"
        );
    }

    async fn greet(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        for speaker in state.items_mut(Speakers).iter_mut() {
            let name = speaker.get(Speaker::NAME).unwrap_or_default();
            speaker.set(Speaker::ROLE, Some(format!("Welcome, {name}")));
        }
        Ok(())
    }

    #[test]
    fn a_json_lists_hook_sets_the_fields_of_its_items() {
        let form: Form<Post> = Form::new().components((Repeater::new(Speakers)
            .schema(|item| item.components((TextInput::new(Speaker::NAME), TextInput::new(Speaker::ROLE))))
            .after_state_updated(greet),));
        let patch = update(&form, &FieldAccess::default(), "speakers", speakers()).unwrap();
        assert_eq!(
            Value::Object(patch.state),
            json!({ "speakers.0.role": "Welcome, Ada", "speakers.1.role": "Welcome, Grace" })
        );
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Talk {
        title: String,
    }

    impl Talk {
        const TITLE: InputField<Self, String> = InputField::new("title");
    }

    impl Input for Talk {}

    impl FormValue for Talk {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    impl Speaker {
        const TALKS: InputField<Self, Json<Vec<Talk>>> = InputField::new("talks");
    }

    fn split(names: &str, mut add: impl FnMut(&str) -> bool) {
        for name in names.split(',').map(str::trim) {
            if !add(name) {
                break;
            }
        }
    }

    // Gives each name of a row its own, and drops the rows without one.
    async fn tidy(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        let typed = state.get(Post::TITLE).unwrap_or_default();
        let mut speakers = state.items_mut(Speakers);
        speakers.retain(|speaker| speaker.get(Speaker::NAME).is_some_and(|name| !name.is_empty()));
        split(&typed, |name| {
            let Some(speaker) = speakers.add() else { return false };
            speaker.set(Speaker::NAME, name);
            speaker.set_required(Speaker::ROLE, true);
            speaker
                .items_mut(Speaker::TALKS)
                .add()
                .is_some_and(|talk| talk.get(Talk::TITLE).as_deref() == Some("Untitled"))
        });
        drop(speakers);
        let roles = state.items(Speakers).into_iter();
        let roles: Vec<String> = roles.filter_map(|speaker| speaker.get(Speaker::ROLE)?).collect();
        state.set(Post::BODY, roles.join(" "));
        Ok(())
    }

    fn tidied() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE).after_state_updated(tidy),
            TextInput::new(Post::BODY),
            Repeater::new(Speakers)
                .max_items(3)
                .schema(|item| {
                    item.components((
                        TextInput::new(Speaker::NAME).after_state_updated(fill_role),
                        TextInput::new(Speaker::ROLE).default("guest"),
                        TextInput::new(Speaker::BIO),
                        Repeater::new(Speaker::TALKS)
                            .default_items(1)
                            .schema(|talk| talk.components((TextInput::new(Talk::TITLE).default("Untitled"),))),
                    ))
                })
                .after_state_updated(tidy),
        ))
    }

    #[test]
    fn a_hook_adds_items_up_to_the_lists_most_and_removes_some() {
        let state = json!({
            "title": "Ada, Grace, Linus",
            "speakers": [{ "name": "" }, { "name": "Niklaus", "role": "host" }],
        });
        let patch = update(&tidied(), &FieldAccess::default(), "title", state.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "items": { "speakers": [1, null, null], "speakers.1.talks": [0, null], "speakers.2.talks": [0, null] },
                "state": { "speakers.1.name": "Ada", "speakers.2.name": "Grace", "body": "host guest guest" },
                "fields": { "speakers.1.role": { "required": true }, "speakers.2.role": { "required": true } },
            }),
            "an added item starts at its fields' defaults"
        );

        let locked = FieldAccess {
            read_only: vec!["speakers"],
            ..FieldAccess::default()
        };
        assert_eq!(
            serde_json::to_value(update(&tidied(), &locked, "title", state.clone()).unwrap()).unwrap(),
            json!({ "state": { "body": "host" } }),
            "a list that the user may not change keeps its items"
        );
        let hidden = FieldAccess {
            hidden: crate::resource::unseen::Unseen::hiding(&["speakers"]),
            ..FieldAccess::default()
        };
        assert_eq!(
            serde_json::to_value(update(&tidied(), &hidden, "title", state).unwrap()).unwrap(),
            json!({ "state": { "body": "" } }),
            "a list that the user may not see takes none"
        );
    }

    #[test]
    fn a_lists_hook_moves_what_its_items_own_set() {
        let state = json!({ "title": "Ada", "speakers": [{ "name": "" }, { "name": "Grace" }] });
        let patch = update(&tidied(), &FieldAccess::default(), "speakers.1.name", state.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "items": { "speakers": [1, null], "speakers.1.talks": [0, null] },
                "state": {
                    "speakers.0.role": "Grace speaks",
                    "speakers.0.bio": "written",
                    "speakers.1.name": "Ada",
                    "body": "Grace speaks guest",
                },
                "fields": { "speakers.0.bio": { "hidden": true }, "speakers.1.role": { "required": true } },
            }),
        );
        let of_removed = update(&tidied(), &FieldAccess::default(), "speakers.0.name", state).unwrap();
        assert_eq!(
            of_removed.state.keys().collect::<Vec<_>>(),
            ["speakers.1.name", "body"],
            "what it set goes with an item that the list's hook removes"
        );
    }

    async fn replace(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        announce(state, &Editor).await?;
        let mut speakers = state.items_mut(Speakers);
        let grace = speakers.add().unwrap();
        grace.set(Speaker::NAME, "Grace");
        grace.set_disabled(Speaker::BIO, true);
        Ok(())
    }

    #[test]
    fn a_list_that_a_hook_sets_whole_goes_whole_with_the_items_that_it_adds_then() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).after_state_updated(replace),
            Repeater::new(Speakers).schema(|item| item.components((TextInput::new(Speaker::NAME),))),
        ));
        let patch = update(&form, &FieldAccess::default(), "title", speakers()).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "state": { "speakers": [{ "name": "Ada", "role": "host", "bio": "Unpublished" }, { "name": "Grace" }] },
            }),
        );
    }

    #[test]
    fn an_items_field_is_refused_as_a_forms_own() {
        let form = agenda();
        let access = FieldAccess::default();
        for missing in [
            "speakers.5.name",
            "speakers.x.name",
            "speakers.1.role",
            "speakers.1",
            "title.0.name",
        ] {
            assert_eq!(
                update(&form, &access, missing, speakers()).unwrap_err().status(),
                404,
                "{missing}"
            );
        }
        let hidden = FieldAccess::hiding_item_fields(&["speakers"], &["name"]);
        assert_eq!(
            update(&form, &hidden, "speakers.1.name", speakers())
                .unwrap_err()
                .status(),
            404,
            "a field hidden from the user within the items"
        );
        let locked = Form::<Post>::new().components((Repeater::new(Speakers)
            .read_only()
            .schema(|item| item.components((TextInput::new(Speaker::NAME).after_state_updated(fill_role),))),));
        assert_eq!(
            update(&locked, &access, "speakers.0.name", speakers())
                .unwrap_err()
                .status(),
            403,
            "an item of a list that the user may not change"
        );
    }

    #[test]
    fn a_form_that_sends_no_state_names_its_steps_after_validation() {
        let wizard = Wizard::new().step(
            Step::new("Write")
                .schema((TextInput::new(Post::TITLE),))
                .after_validation(fill_views),
        );
        assert_eq!(
            after_validation_problem(
                &Form::<Post>::new().components((wizard,)).spec,
                "the page `settings`'s form"
            )
            .unwrap(),
            "the page `settings`'s form can't run the `after_validation` of the step `Write`: only the forms of a \
             resource, a relation manager, a schema page with a submit and an action's modal run it, so remove it"
        );
    }
}
