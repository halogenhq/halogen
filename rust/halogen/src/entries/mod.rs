//! Entries: components that show a value of the record and write nothing. A resource's
//! [`Infolist`] lays them out on its View page, and a form shows them beside its fields, where they
//! are never validated, dehydrated or written.

use std::any::{Any, TypeId};

use laravel::auth::Ability;
use serde_json::{Map, Value};

use crate::action::{ActionName, UrlAction};
use crate::form::field::FieldAbility;
use crate::form::{OPERATIONS, hide_within};
use crate::i18n::Label;
use crate::model_column::{RelationValue, label_for};
use crate::resource::BoxFuture;
pub use crate::schema::Alignment;
use crate::schema::{self, ColumnSpan, Operation, Responsive, Visibility};
use crate::url::is_safe_url;

mod code_entry;
mod color_entry;
mod icon_entry;
mod image_entry;
mod infolist;
mod key_value_entry;
mod relation;
mod repeatable_entry;
mod text_entry;

pub use code_entry::CodeEntry;
pub use color_entry::ColorEntry;
pub use icon_entry::IconEntry;
pub use image_entry::ImageEntry;
pub(crate) use infolist::entry_schema_for;
pub use infolist::{Infolist, InfolistAccess, InfolistComponent, InfolistEntry, InfolistLayout};
pub use key_value_entry::KeyValueEntry;
pub use relation::EntryRelation;
pub use repeatable_entry::{EntryItems, MAX_ITEMS_FOR_PROCESSING, RepeatableEntry, TableColumn};
pub use text_entry::{EntryList, TextEntry};

/// A component that shows a value of the record of the model `M`. The page receives the value in
/// the record, under the entry's name.
pub trait Entry<M>: Send + Sync {
    /// The key of the entry's value in the record. It must differ from the form's fields' names,
    /// whose values the entry would otherwise replace.
    fn name(&self) -> &'static str;

    /// Whether the entry is hidden on `operation`'s page, which then receives no value of it.
    fn is_hidden_on(&self, operation: Operation) -> bool;

    /// Whether `user`, or a guest when `user` is `None`, may see the entry, by the policy method of its
    /// `visible_for`. A user it denies receives neither the entry nor its value.
    fn is_visible_for<'a>(&'a self, user: Option<&'a (dyn Any + Send + Sync)>) -> BoxFuture<'a, bool> {
        let _ = user;
        Box::pin(async { Ok(true) })
    }

    /// Whether the entry shows on `record`, by its `visible_with` closure. A record it hides sends
    /// neither the entry nor its value.
    fn is_visible_on(&self, record: &M) -> bool {
        let _ = record;
        true
    }

    /// The value the entry shows of `record`, whose `attributes` are the record as its model
    /// serializes it. A repeatable entry fails with a `413` when it holds more items than it
    /// processes.
    fn state(&self, record: &M, attributes: &Map<String, Value>) -> laravel::Result<Value>;

    /// Turns `state`, what [`state`](Self::state) gave, into what the View page's infolist shows,
    /// as the URLs of an image entry's files in place of their paths.
    fn resolve<'a>(&'a self, state: &'a mut Value) -> BoxFuture<'a, ()> {
        let _ = state;
        Box::pin(async { Ok(()) })
    }

    /// The URL that the entry links to on `record`: none unless it is relative, or its scheme is
    /// `http`, `https`, `mailto` or `tel`.
    fn url(&self, record: &M) -> Option<String>;

    /// The action beside the entry's value on `record` for `user`, if it has one: a URL action that
    /// its `visible_for` ability hides from the user has no state.
    fn suffix_action<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        record: &M,
    ) -> BoxFuture<'a, Option<SuffixAction>> {
        let _ = (user, record);
        Box::pin(async { Ok(None) })
    }

    /// The relation that the entry shows, which the View page loads with the record: a relationship
    /// entry's relation method, by its type.
    fn relation(&self) -> Option<TypeId> {
        None
    }

    /// The aggregate of a relation's records that the entry shows, which the View page's query
    /// computes with the record: the relation method, by its type, and what it computes.
    fn aggregate(&self) -> Option<(TypeId, RelationValue)> {
        None
    }
}

/// What an entry's suffix action is on a record, which [`Entry::suffix_action`] gives.
#[derive(Debug, Clone, PartialEq)]
pub enum SuffixAction {
    /// An action of the resource, by name, which the View page finds among the resource's record
    /// actions and its header's, with its state on the record.
    Named(&'static str),
    /// A URL action, with its state on the record.
    Shown(Box<schema::EntryAction>),
}

/// What `entries` show of `record` on `operation`'s page, which receives nothing of those it hides.
/// `attributes` is the record as its model serializes it.
pub(crate) fn entry_states<'a, M: 'a>(
    entries: impl IntoIterator<Item = &'a dyn Entry<M>>,
    operation: Operation,
    record: &M,
    attributes: &Map<String, Value>,
) -> laravel::Result<schema::EntryStates> {
    let mut states = schema::EntryStates::default();
    for entry in entries.into_iter().filter(|entry| !entry.is_hidden_on(operation)) {
        let name = entry.name().to_owned();
        if let Some(url) = entry.url(record) {
            states.urls.insert(name.clone(), url);
        }
        states.values.insert(name, entry.state(record, attributes)?);
    }
    Ok(states)
}

/// Resolves the `states` that [`entry_states`] gave `entries`, by [`Entry::resolve`].
pub(crate) async fn resolve_states<'a, M: 'a>(
    entries: impl IntoIterator<Item = &'a dyn Entry<M>>,
    states: &mut schema::EntryStates,
) -> laravel::Result<()> {
    for entry in entries {
        if let Some(state) = states.values.get_mut(entry.name()) {
            entry.resolve(state).await?;
        }
    }
    Ok(())
}

/// A closure that gives a record's URL, or none.
type UrlFn<M> = dyn Fn(&M) -> Option<String> + Send + Sync;

/// What a state entry computes from the record, as JSON.
type State<M> = Box<dyn Fn(&M) -> Value + Send + Sync>;

/// A closure that says whether a record shows an entry.
type VisibleFn<M> = dyn Fn(&M) -> bool + Send + Sync;

/// An action that an infolist shows of the record: an entry's suffix action, or one of a section's
/// header actions.
pub(crate) enum ShownAction<M> {
    /// An action of the resource, by name.
    Named(&'static str),
    /// A URL action, which the entry or the section holds.
    Url(Box<UrlAction<M>>),
}

impl<M> ShownAction<M> {
    /// The action's wire ID.
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::Url(action) => &action.name,
        }
    }

    /// What the action is on `record` for `user`: a URL action that its `visible_for` ability hides
    /// from the user has no state, and one without a URL on the record isn't shown.
    pub(crate) fn on_record<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        record: &M,
    ) -> BoxFuture<'a, Option<SuffixAction>> {
        let (action, shown) = match self {
            Self::Named(name) => {
                let name = *name;
                return Box::pin(async move { Ok(Some(SuffixAction::Named(name))) });
            }
            Self::Url(action) => (action, action.on_record(record)),
        };
        Box::pin(async move {
            let Some(mut shown) = shown else {
                return Ok(None);
            };
            if !action.is_visible_for(user).await? {
                shown.state = None;
            }
            Ok(Some(SuffixAction::Shown(Box::new(shown))))
        })
    }
}

/// The resource's record actions that an infolist section shows in its header, beside its heading,
/// as in `Section::new("Publishing").header_actions(InfolistActions::new().add::<Publish>())`. The
/// View page shows each as the record offers it to the user, and runs it as the page's header does.
pub struct InfolistActions<M> {
    actions: Vec<ShownAction<M>>,
}

impl<M> std::fmt::Debug for InfolistActions<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<_> = self.actions.iter().map(ShownAction::name).collect();
        formatter
            .debug_struct("InfolistActions")
            .field("actions", &names)
            .finish()
    }
}

impl<M> Default for InfolistActions<M> {
    fn default() -> Self {
        Self { actions: Vec::new() }
    }
}

impl<M> InfolistActions<M> {
    /// No actions.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the record action `A`, as in `add::<Publish>()`: hidden or disabled as the action's
    /// `authorize`, `visible_with` and `disabled` say on the record. `A` is one of the resource's
    /// `record_actions` or `view_header_actions`, or the View page fails with a `500` that names it,
    /// as an entry's [`suffix_action`](TextEntry::suffix_action) does.
    pub fn add<A: ActionName>(mut self) -> Self {
        self.actions.push(ShownAction::Named(A::NAME));
        self
    }

    /// Adds the URL action `action`, on the records that give it a URL that it may open.
    ///
    /// # Panics
    ///
    /// When `action` has no URL.
    #[track_caller]
    pub fn add_url(mut self, action: UrlAction<M>) -> Self {
        assert!(
            action.has_url(),
            "the header action `{}` has no URL: give it one with `url_with`",
            action.name
        );
        self.actions.push(ShownAction::Url(Box::new(action)));
        self
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &ShownAction<M>> {
        self.actions.iter()
    }
}

/// What every entry has: its name, label and placement, the pages, users and records that show it,
/// where its value and URL come from, and the action beside it. An entry type holds it as `entry`,
/// and [`entry!`] gives the type its modifiers.
pub(crate) struct EntryBase<M> {
    name: &'static str,
    label: Option<Label>,
    hidden_label: bool,
    inline_label: bool,
    hidden_on: Vec<Operation>,
    visible_on: Vec<Operation>,
    visible_for: Option<FieldAbility>,
    visible: Option<Box<VisibleFn<M>>>,
    placeholder: Option<Label>,
    helper_text: Option<Label>,
    tooltip: Option<Label>,
    alignment: Option<Alignment>,
    url: Option<Box<UrlFn<M>>>,
    open_url_in_new_tab: bool,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    state: Option<State<M>>,
    suffix: Option<ShownAction<M>>,
}

impl<M> EntryBase<M> {
    /// An entry of the record's attribute `name`, as its model serializes it.
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            hidden_label: false,
            inline_label: false,
            hidden_on: Vec::new(),
            visible_on: Vec::new(),
            visible_for: None,
            visible: None,
            placeholder: None,
            helper_text: None,
            tooltip: None,
            alignment: None,
            url: None,
            open_url_in_new_tab: false,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            state: None,
            suffix: None,
        }
    }

    /// An entry of what `state` computes from the record, under `name`.
    pub(crate) fn computed(name: &'static str, state: State<M>) -> Self {
        Self {
            state: Some(state),
            ..Self::new(name)
        }
    }

    /// Names the entry `name`: a relationship entry, once the infolist knows its relation.
    pub(crate) fn set_name(&mut self, name: &'static str) {
        self.name = name;
    }

    /// Shows what `state` computes from the record.
    pub(crate) fn set_state(&mut self, state: State<M>) {
        self.state = Some(state);
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }

    pub(crate) fn hide_label(&mut self) {
        self.hidden_label = true;
    }

    pub(crate) fn set_inline_label(&mut self) {
        self.inline_label = true;
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        push_once(&mut self.hidden_on, operation);
    }

    pub(crate) fn show_on(&mut self, operation: Operation) {
        push_once(&mut self.visible_on, operation);
    }

    pub(crate) fn set_visible_to<U, A, Mk>(&mut self, ability: A)
    where
        U: Send + Sync + 'static,
        A: Ability<U, (), Mk> + 'static,
    {
        self.visible_for = Some(FieldAbility::new(ability));
    }

    pub(crate) fn set_visible(&mut self, visible: Box<VisibleFn<M>>) {
        self.visible = Some(visible);
    }

    pub(crate) fn set_placeholder(&mut self, placeholder: Label) {
        self.placeholder = Some(placeholder);
    }

    pub(crate) fn set_helper_text(&mut self, text: Label) {
        self.helper_text = Some(text);
    }

    pub(crate) fn set_tooltip(&mut self, tooltip: Label) {
        self.tooltip = Some(tooltip);
    }

    pub(crate) fn set_alignment(&mut self, alignment: Alignment) {
        self.alignment = Some(alignment);
    }

    pub(crate) fn set_url(&mut self, url: Box<UrlFn<M>>) {
        self.url = Some(url);
    }

    pub(crate) fn open_url_in_new_tab(&mut self) {
        self.open_url_in_new_tab = true;
    }

    pub(crate) fn set_column_span(&mut self, span: Responsive<ColumnSpan>) {
        self.column_span = span;
    }

    pub(crate) fn set_column_start(&mut self, start: Responsive<u8>) {
        self.column_start = start;
    }

    pub(crate) fn set_column_order(&mut self, order: Responsive<i16>) {
        self.column_order = order;
    }

    pub(crate) fn set_suffix_action<A: ActionName>(&mut self) {
        self.suffix = Some(ShownAction::Named(A::NAME));
    }

    #[track_caller]
    pub(crate) fn set_suffix_url_action(&mut self, action: UrlAction<M>) {
        assert!(
            action.has_url(),
            "the `{}` entry's suffix action `{}` has no URL: give it one with `url_with`",
            self.name,
            action.name
        );
        self.suffix = Some(ShownAction::Url(Box::new(action)));
    }

    /// Whether `operation`'s page leaves the entry out, through `hidden_on` or `visible_on`.
    pub(crate) fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation) || (!self.visible_on.is_empty() && !self.visible_on.contains(&operation))
    }

    /// Hides the entry on the pages that `layout` hides the layout that holds it on. The page hides
    /// the layout itself while its conditions hide it.
    pub(crate) fn hide_with(&mut self, layout: &Visibility) {
        hide_within(&mut self.hidden_on, &mut None, &mut None, layout);
    }

    pub(crate) async fn is_visible_for(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => ability.allows(user).await,
            None => Ok(true),
        }
    }

    pub(crate) fn is_visible_on(&self, record: &M) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(record))
    }

    /// Panics when the entry shows or acts on the View page alone, as `visible_for`, `visible_with` and a
    /// suffix action do, since a form shows its entries to every user who opens it.
    #[track_caller]
    pub(crate) fn assert_in_form(&self) {
        assert!(
            self.visible_for.is_none() && self.visible.is_none() && self.suffix.is_none(),
            "the `{}` entry's `visible_for`, `visible_with` and suffix action apply on the View page: put it in the \
             resource's `infolist()`, or hide it from a form with a layout's `visible_for`",
            self.name
        );
    }

    /// The value the entry shows of `record`: what its state computes, or else the attribute of its
    /// name.
    pub(crate) fn value(&self, record: &M, attributes: &Map<String, Value>) -> Value {
        match &self.state {
            Some(state) => state(record),
            None => attributes.get(self.name).cloned().unwrap_or(Value::Null),
        }
    }

    pub(crate) fn url(&self, record: &M) -> Option<String> {
        self.url
            .as_ref()
            .and_then(|url| url(record))
            .filter(|url| is_safe_url(url))
    }

    pub(crate) fn suffix_action<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        record: &M,
    ) -> BoxFuture<'a, Option<SuffixAction>> {
        match &self.suffix {
            Some(action) => action.on_record(user, record),
            None => Box::pin(async { Ok(None) }),
        }
    }

    pub(crate) fn to_schema(&self) -> schema::EntryBase {
        schema::EntryBase {
            name: self.name.into(),
            label: self.label.as_ref().map_or_else(|| label_for(self.name), Label::text),
            hidden_label: self.hidden_label,
            inline_label: self.inline_label,
            hidden_on: OPERATIONS
                .into_iter()
                .filter(|operation| self.is_hidden_on(*operation))
                .collect(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            helper_text: self.helper_text.as_ref().map(Label::text),
            tooltip: self.tooltip.as_ref().map(Label::text),
            alignment: self.alignment,
            open_url_in_new_tab: self.open_url_in_new_tab,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            suffix_action: None,
        }
    }
}

fn push_once(operations: &mut Vec<Operation>, operation: Operation) {
    if !operations.contains(&operation) {
        operations.push(operation);
    }
}

/// What an entry type does beyond its [`EntryBase`]: [`entry_component!`] makes the type an
/// [`Entry`] and an [`InfolistComponent`] through it. `state`, `resolve` and `bind` default to the
/// base's behavior.
pub(crate) trait EntryKind<M> {
    fn base(&self) -> &EntryBase<M>;

    fn base_mut(&mut self) -> &mut EntryBase<M>;

    fn to_builtin(&self) -> schema::Component;

    fn state(&self, record: &M, attributes: &Map<String, Value>) -> laravel::Result<Value> {
        Ok(self.base().value(record, attributes))
    }

    fn resolve<'a>(&'a self, state: &'a mut Value) -> BoxFuture<'a, ()> {
        let _ = state;
        Box::pin(async { Ok(()) })
    }

    /// Takes what `relations` give the entry: a relationship entry's name and value.
    fn bind(&mut self, relations: &[EntryRelation<M>]) {
        let _ = relations;
    }

    fn relation(&self) -> Option<TypeId> {
        None
    }

    fn aggregate(&self) -> Option<(TypeId, RelationValue)> {
        None
    }
}

/// Gives an entry type the modifiers every entry has. It takes the type's parameters other than the
/// model `M`, and the type, which holds an `entry: EntryBase<M>` member.
macro_rules! entry {
    ([$($param:ident),*] $ty:ty) => {
        impl<M, $($param),*> $ty {
            /// Sets the label, as words or a key of the application's
            /// [`Catalog`]($crate::i18n::Catalog). It defaults to the name, as in "Created at".
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.entry.set_label(label.into());
                self
            }

            /// Hides the label, which screen readers still read out.
            pub fn hidden_label(mut self) -> Self {
                self.entry.hide_label();
                self
            }

            /// Shows the label beside the value rather than above it, in a column of labels that
            /// keeps the values of the infolist's inline entries in line.
            pub fn inline_label(mut self) -> Self {
                self.entry.set_inline_label();
                self
            }

            /// Hides the entry on the create, edit or View page, which then receives no value of it.
            pub fn hidden_on(mut self, operation: $crate::schema::Operation) -> Self {
                self.entry.hide_on(operation);
                self
            }

            /// Shows the entry on `operation`'s page only, or with more calls, on their pages only,
            /// and hides it on the others, as [`hidden_on`](Self::hidden_on) does.
            pub fn visible_on(mut self, operation: $crate::schema::Operation) -> Self {
                self.entry.show_on(operation);
                self
            }

            /// Shows the entry only to the users that `ability` allows, a `#[policy]` method without
            /// a record such as `PostPolicy::view_fee`. For any other user, the View page leaves the
            /// entry out, and the server never sends its value. It applies in an infolist: a form
            /// that holds the entry fails the panel's boot.
            pub fn visible_for<U, Mk>(mut self, ability: impl ::laravel::auth::Ability<U, (), Mk> + 'static) -> Self
            where
                U: Send + Sync + 'static,
            {
                self.entry.set_visible_to(ability);
                self
            }

            /// Shows the entry only on the records for which `visible_with` is true, as in
            /// `visible(|post: &Post| post.published)`. On any other record, the View page leaves the
            /// entry out, and the server never sends its value. It applies in an infolist, as
            /// [`visible_for`](Self::visible_for) does.
            pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                self.entry.set_visible(::std::boxed::Box::new(visible));
                self
            }

            /// Sets the text shown when the entry has no value, as on the create page.
            pub fn placeholder(mut self, placeholder: impl Into<$crate::i18n::Label>) -> Self {
                self.entry.set_placeholder(placeholder.into());
                self
            }

            /// Shows a hint below the value.
            pub fn helper_text(mut self, text: impl Into<$crate::i18n::Label>) -> Self {
                self.entry.set_helper_text(text.into());
                self
            }

            /// Shows `tooltip` on hover or focus of the value.
            pub fn tooltip(mut self, tooltip: impl Into<$crate::i18n::Label>) -> Self {
                self.entry.set_tooltip(tooltip.into());
                self
            }

            /// Aligns the value, as in `Alignment::End`. It sits at the start by default.
            pub fn alignment(mut self, alignment: $crate::schema::Alignment) -> Self {
                self.entry.set_alignment(alignment);
                self
            }

            /// Links the value to the URL that `url_with` gives the record, relative to the panel's page
            /// or absolute, or to none. A URL whose scheme isn't `http`, `https`, `mailto` or `tel`,
            /// such as `javascript:`, links nowhere.
            pub fn url_with<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
                self.entry
                    .set_url(::std::boxed::Box::new(move |record| url(record).into()));
                self
            }

            /// Opens the entry's URL in a new tab, which keeps the panel's page open.
            pub fn open_url_in_new_tab(mut self) -> Self {
                self.entry.open_url_in_new_tab();
                self
            }

            /// Shows the record action `A` as a button after the value, as in
            /// `suffix_action::<Publish>()`: the View page shows it as the record offers it to the
            /// user, hidden or disabled as the action's `authorize`, `visible_with` and `disabled` say,
            /// and runs it as the page's header does. `A` is one of the resource's
            /// `record_actions` or `view_header_actions`, or the View page fails with a `500` that
            /// names it. It applies in an infolist, as [`visible_for`](Self::visible_for) does.
            pub fn suffix_action<Act: $crate::action::ActionName>(mut self) -> Self {
                self.entry.set_suffix_action::<Act>();
                self
            }

            /// Shows the URL action `action` as a button after the value, as in
            /// `suffix_url_action(UrlAction::new("Open original").url_with(..))`, on the records that
            /// give it a URL that it may open. It applies in an infolist, as
            /// [`visible_for`](Self::visible_for) does.
            ///
            /// # Panics
            ///
            /// When `action` has no URL.
            #[track_caller]
            pub fn suffix_url_action(mut self, action: $crate::action::UrlAction<M>) -> Self {
                self.entry.set_suffix_url_action(action);
                self
            }

            /// Sets how many grid columns the entry spans: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of numbers or `ColumnSpan`s.
            pub fn column_span(
                mut self,
                span: impl Into<$crate::schema::Responsive<$crate::schema::ColumnSpan>>,
            ) -> Self {
                self.entry.set_column_span(span.into());
                self
            }

            /// Spans every grid column, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.entry
                    .set_column_span($crate::schema::Responsive::all($crate::schema::ColumnSpan::Full));
                self
            }

            /// Starts the entry at a grid column: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Responsive<u8>>) -> Self {
                self.entry.set_column_start(start.into().map(|n| n.max(1)));
                self
            }

            /// Places it in its grid's order at every size, before the components without one below zero and
            /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
            /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
            pub fn column_order(mut self, order: impl Into<$crate::schema::Responsive<i16>>) -> Self {
                self.entry.set_column_order(order.into());
                self
            }
        }
    };
}

/// Makes an entry type, which implements [`EntryKind`], an [`Entry`] and an [`InfolistComponent`].
/// It takes the type's parameters other than the model `M`, and the type.
macro_rules! entry_component {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param: 'static),*> $crate::entries::Entry<M> for $ty {
            fn name(&self) -> &'static str {
                $crate::entries::EntryKind::base(self).name()
            }

            fn is_hidden_on(&self, operation: $crate::schema::Operation) -> bool {
                $crate::entries::EntryKind::base(self).is_hidden_on(operation)
            }

            fn is_visible_for<'a>(
                &'a self,
                user: ::core::option::Option<&'a (dyn ::std::any::Any + Send + Sync)>,
            ) -> $crate::macro_support::BoxFuture<'a, bool> {
                ::std::boxed::Box::pin($crate::entries::EntryKind::base(self).is_visible_for(user))
            }

            fn is_visible_on(&self, record: &M) -> bool {
                $crate::entries::EntryKind::base(self).is_visible_on(record)
            }

            fn state(
                &self,
                record: &M,
                attributes: &::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ) -> ::laravel::Result<::serde_json::Value> {
                $crate::entries::EntryKind::state(self, record, attributes)
            }

            fn resolve<'a>(&'a self, state: &'a mut ::serde_json::Value) -> $crate::macro_support::BoxFuture<'a, ()> {
                $crate::entries::EntryKind::resolve(self, state)
            }

            fn url(&self, record: &M) -> ::core::option::Option<::std::string::String> {
                $crate::entries::EntryKind::base(self).url(record)
            }

            fn suffix_action<'a>(
                &'a self,
                user: &'a (dyn ::std::any::Any + Send + Sync),
                record: &M,
            ) -> $crate::macro_support::BoxFuture<'a, ::core::option::Option<$crate::entries::SuffixAction>> {
                $crate::entries::EntryKind::base(self).suffix_action(user, record)
            }

            fn relation(&self) -> ::core::option::Option<::std::any::TypeId> {
                $crate::entries::EntryKind::relation(self)
            }

            fn aggregate(
                &self,
            ) -> ::core::option::Option<(::std::any::TypeId, $crate::table::RelationValue)> {
                $crate::entries::EntryKind::aggregate(self)
            }
        }

        impl<M: 'static, $($param: 'static),*> $crate::entries::InfolistComponent<M> for $ty {
            fn to_schema(&self) -> $crate::schema::Component {
                $crate::entries::EntryKind::to_builtin(self)
            }

            fn to_schema_for(
                &self,
                access: &$crate::entries::InfolistAccess,
            ) -> ::core::option::Option<$crate::schema::Component> {
                $crate::entries::entry_schema_for(self, access)
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                $crate::entries::EntryKind::base_mut(self).hide_with(layout);
            }

            fn bind_relations(&mut self, relations: &[$crate::entries::EntryRelation<M>]) {
                $crate::entries::EntryKind::bind(self, relations);
            }

            fn entries(&self) -> ::std::vec::Vec<$crate::entries::InfolistEntry<'_, M>> {
                ::std::vec![$crate::entries::InfolistEntry {
                    lazy: None,
                    entry: self
                }]
            }
        }
    };
}

/// Makes an entry type, which [`entry_component!`] makes an [`Entry`], a
/// [`FormComponent`](crate::form::FormComponent) too, which a form shows beside its fields. The
/// schema of an entry that applies on the View page alone panics, so that the panel fails to boot.
macro_rules! form_entry {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param: 'static),*> $crate::form::FormComponent<M> for $ty {
            fn to_schema(&self) -> $crate::schema::Component {
                $crate::entries::EntryKind::base(self).assert_in_form();
                $crate::entries::EntryKind::to_builtin(self)
            }

            fn fields(&self) -> ::std::vec::Vec<&$crate::form::Field> {
                ::std::vec::Vec::new()
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                $crate::entries::EntryKind::base_mut(self).hide_with(layout);
            }

            fn entries(&self) -> ::std::vec::Vec<&dyn $crate::entries::Entry<M>> {
                ::std::vec![self]
            }
        }
    };
}

pub(crate) use {entry, entry_component, form_entry};

#[cfg(test)]
pub(crate) mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    /// The output of `future`, which must be ready at once, as an entry's state is when it reads no
    /// disk.
    pub(crate) fn ready<T>(future: impl Future<Output = T>) -> T {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waits"),
        }
    }
}
