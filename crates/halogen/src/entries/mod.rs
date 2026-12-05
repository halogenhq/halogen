//! Entries: components that show a value of the record and write nothing. A resource's
//! [`Infolist`] lays them out on its View page, and a form shows them beside its fields, where they
//! are never validated, dehydrated or written.

use std::any::TypeId;

use serde_json::{Map, Value};

use crate::form::{OPERATIONS, hide_within};
use crate::i18n::Label;
use crate::model_column::label_for;
use crate::resource::BoxFuture;
pub use crate::schema::Alignment;
use crate::schema::{self, Breakpoints, ColumnSpan, Operation, Visibility};
use crate::url::is_safe_url;

mod icon_entry;
mod image_entry;
mod infolist;
mod key_value_entry;
mod relation;
mod repeatable_entry;
mod text_entry;

pub use icon_entry::IconEntry;
pub use image_entry::ImageEntry;
pub use infolist::{Infolist, InfolistComponent, InfolistEntry};
pub use key_value_entry::KeyValueEntry;
pub use relation::EntryRelation;
pub use repeatable_entry::{MAX_ITEMS_FOR_PROCESSING, RepeatableEntry};
pub use text_entry::{EntryList, TextEntry};

/// A component that shows a value of the record of the model `M`. The page receives the value in
/// the record, under the entry's name.
pub trait Entry<M>: Send + Sync {
    /// The key of the entry's value in the record. It must differ from the form's fields' names,
    /// whose values the entry would otherwise replace.
    fn name(&self) -> &'static str;

    /// Whether the entry is hidden on `operation`'s page, which then receives no value of it.
    fn is_hidden_on(&self, operation: Operation) -> bool;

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

    /// The relation that the entry shows, which the View page loads with the record: a relationship
    /// entry's relation method, by its type.
    fn relation(&self) -> Option<TypeId> {
        None
    }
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

/// What every entry has: its name, label and placement, the pages that show it, and where its value
/// and URL come from. An entry type holds it as `entry`, and [`entry!`] gives the type its modifiers.
pub(crate) struct EntryBase<M> {
    name: &'static str,
    label: Option<Label>,
    hidden_label: bool,
    inline_label: bool,
    hidden_on: Vec<Operation>,
    visible_on: Vec<Operation>,
    placeholder: Option<String>,
    helper_text: Option<String>,
    tooltip: Option<String>,
    alignment: Option<Alignment>,
    url: Option<Box<UrlFn<M>>>,
    open_url_in_new_tab: bool,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    state: Option<State<M>>,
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
            placeholder: None,
            helper_text: None,
            tooltip: None,
            alignment: None,
            url: None,
            open_url_in_new_tab: false,
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            state: None,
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

    pub(crate) fn set_placeholder(&mut self, placeholder: String) {
        self.placeholder = Some(placeholder);
    }

    pub(crate) fn set_helper_text(&mut self, text: String) {
        self.helper_text = Some(text);
    }

    pub(crate) fn set_tooltip(&mut self, tooltip: String) {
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

    pub(crate) fn set_column_span(&mut self, span: Breakpoints<ColumnSpan>) {
        self.column_span = span;
    }

    pub(crate) fn set_column_start(&mut self, start: Breakpoints<u8>) {
        self.column_start = start;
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
            placeholder: self.placeholder.clone(),
            helper_text: self.helper_text.clone(),
            tooltip: self.tooltip.clone(),
            alignment: self.alignment,
            should_open_url_in_new_tab: self.open_url_in_new_tab,
            column_span: self.column_span,
            column_start: self.column_start,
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

            /// Shows the label beside the value rather than above it.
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

            /// Sets the text shown when the entry has no value, as on the create page.
            pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
                self.entry.set_placeholder(placeholder.into());
                self
            }

            /// Shows a hint below the value.
            pub fn helper_text(mut self, text: impl Into<String>) -> Self {
                self.entry.set_helper_text(text.into());
                self
            }

            /// Shows `tooltip` on hover or focus of the value.
            pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
                self.entry.set_tooltip(tooltip.into());
                self
            }

            /// Aligns the value, as in `Alignment::End`. It sits at the start by default.
            pub fn alignment(mut self, alignment: $crate::schema::Alignment) -> Self {
                self.entry.set_alignment(alignment);
                self
            }

            /// Links the value to the URL that `url` gives the record, relative to the panel's page
            /// or absolute, or to none. A URL whose scheme isn't `http`, `https`, `mailto` or `tel`,
            /// such as `javascript:`, links nowhere.
            pub fn url<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
                self.entry
                    .set_url(::std::boxed::Box::new(move |record| url(record).into()));
                self
            }

            /// Opens the entry's URL in a new tab, which keeps the panel's page open.
            pub fn open_url_in_new_tab(mut self) -> Self {
                self.entry.open_url_in_new_tab();
                self
            }

            /// Sets how many grid columns the entry spans: a number from the `sm` breakpoint up, or
            /// [`Breakpoints`](crate::schema::Breakpoints) of numbers or `ColumnSpan`s.
            pub fn column_span(
                mut self,
                span: impl Into<$crate::schema::Breakpoints<$crate::schema::ColumnSpan>>,
            ) -> Self {
                self.entry.set_column_span(span.into());
                self
            }

            /// Spans every grid column, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.entry
                    .set_column_span($crate::schema::Breakpoints::all($crate::schema::ColumnSpan::Full));
                self
            }

            /// Starts the entry at a grid column: a number from the `sm` breakpoint up, or
            /// [`Breakpoints`](crate::schema::Breakpoints) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Breakpoints<u8>>) -> Self {
                self.entry.set_column_start(start.into());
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

            fn relation(&self) -> ::core::option::Option<::std::any::TypeId> {
                $crate::entries::EntryKind::relation(self)
            }
        }

        impl<M: 'static, $($param: 'static),*> $crate::entries::InfolistComponent<M> for $ty {
            fn to_schema(&self) -> $crate::schema::Component {
                $crate::entries::EntryKind::to_builtin(self)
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
/// [`FormComponent`](crate::form::FormComponent) too, which a form shows beside its fields.
macro_rules! form_entry {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param: 'static),*> $crate::form::FormComponent<M> for $ty {
            fn to_schema(&self) -> $crate::schema::Component {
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
