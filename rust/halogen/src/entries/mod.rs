//! Entries: components that show a value of the record and write nothing. A resource's
//! [`Infolist`] lays them out on its View page, and a form shows them beside its fields, where they
//! are never validated, dehydrated or written.

use std::marker::PhantomData;

use crate::action::{ActionName, UrlAction};
pub use crate::schema::Alignment;

mod code_entry;
mod color_entry;
mod file_entry;
mod icon_entry;
mod image_entry;
pub(crate) mod infolist;
mod key_value_entry;
mod peek;
mod progress_entry;
pub(crate) mod relation;
mod repeatable_entry;
mod sparkline_entry;
mod spec;
mod text_entry;

pub use code_entry::CodeEntry;
pub use color_entry::ColorEntry;
pub use file_entry::{EntryFile, FileEntry};
pub use icon_entry::IconEntry;
pub use image_entry::ImageEntry;
pub use infolist::{Infolist, InfolistAccess, InfolistComponent};
pub(crate) use infolist::{InfolistComponentSpec, InfolistEntry, InfolistLayout, InfolistSpec};
pub use key_value_entry::KeyValueEntry;
pub use peek::Peek;
pub use peek::PeekSpec;
pub use progress_entry::ProgressEntry;
pub use relation::EntryRelation;
pub(crate) use relation::EntryRelationSpec;
pub use repeatable_entry::{EntryItems, MAX_ITEMS_FOR_PROCESSING, RepeatableEntry, TableColumn};
pub use sparkline_entry::SparklineEntry;
pub(crate) use spec::{
    EntryBase, EntryPeek, EntrySpec, ItemReader, PrivateFiles, ShownAction, ShownFiles, SuffixAction, entry_states,
    html_entry, reading_every_path, reading_paths, resolve_states, resolving, translate_states,
};
pub use text_entry::{EntryList, TextEntry};

/// The resource's record actions that an infolist section shows in its header, beside its heading,
/// as in `Section::new("Publishing").header_actions(InfolistActions::new().add::<Publish>())`. The
/// View page shows each as the record offers it to the user, and runs it as the page's header does.
pub struct InfolistActions<M> {
    actions: Vec<ShownAction>,
    model: PhantomData<fn() -> M>,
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
        Self {
            actions: Vec::new(),
            model: PhantomData,
        }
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
        let action = action.into_spec();
        assert!(
            action.has_url(),
            "the header action `{}` has no URL: give it one with `url_with`",
            action.name
        );
        self.actions.push(ShownAction::Url(Box::new(action)));
        self
    }

    pub(crate) fn into_shown(self) -> Vec<ShownAction> {
        self.actions
    }
}

macro_rules! entry {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param),*> $ty {
            /// Sets the label. It defaults to the name, as in "Created at".
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.entry.set_label(label.into());
                self
            }

            /// Hides the label, which screen readers still read out.
            pub fn hidden_label(mut self) -> Self {
                self.spec.entry.hide_label();
                self
            }

            /// Shows the label beside the value rather than above it, in a column of labels that
            /// keeps the values of the infolist's inline entries in line.
            pub fn inline_label(mut self) -> Self {
                self.spec.entry.set_inline_label();
                self
            }

            /// Hides the entry on the create, edit or View page, which then receives no value of it.
            pub fn hidden_on(mut self, operation: $crate::schema::Operation) -> Self {
                self.spec.entry.hide_on(operation);
                self
            }

            /// Shows the entry on `operation`'s page only, or with more calls, on their pages only,
            /// and hides it on the others, as [`hidden_on`](Self::hidden_on) does.
            pub fn visible_on(mut self, operation: $crate::schema::Operation) -> Self {
                self.spec.entry.show_on(operation);
                self
            }

            /// Shows the entry only to the users that `ability` allows, a `#[policy]` method without
            /// a record such as `PostPolicy::view_fee`. For any other user, the View page leaves the
            /// entry out, and the server never sends its value. It applies in an infolist: a form
            /// that holds the entry fails the panel's boot.
            pub fn visible_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                self.spec.entry.set_visible_to(ability);
                self
            }

            /// Shows the entry only on the records for which `visible_with` is true, as in
            /// `visible_with(|post: &Post| post.published)`. It applies in an infolist, as
            /// [`visible_for`](Self::visible_for) does. On any other record, these answers leave the
            /// entry out with its value:
            ///
            /// - the View page, a row's expansion and an action's modal, each for its own infolist
            /// - the HTTP API's record and the MCP server's `get-record`, as the View page does
            /// - a `representation`, one record's and each of a list's, as the View page and the
            ///   rows' expansions do
            ///
            /// The table, an export and the record's timeline don't ask it: `visible_for` keeps a value
            /// from a user wherever the record shows.
            ///
            /// The closure may read the relations that the infolist's entries show. For a user who may
            /// not list the related records, such a relation isn't loaded: read it with
            /// `try_loaded()`, or the View page fails for them. A representation doesn't ask the closures
            /// of such a page, nor one of a lens's expansion or of a list whose items the representation
            /// changed, and leaves each of those values out.
            pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                self.spec.entry.set_visible($crate::resource::RecordFn::new(visible));
                self
            }

            /// Sets the text shown when the entry has no value, as on the create page.
            pub fn placeholder(mut self, placeholder: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.entry.set_placeholder(placeholder.into());
                self
            }

            /// Shows a hint below the value.
            pub fn helper_text(mut self, text: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.entry.set_helper_text(text.into());
                self
            }

            /// Shows `tooltip` on hover or focus of the value.
            pub fn tooltip(mut self, tooltip: impl Into<$crate::i18n::Label>) -> Self {
                self.spec.entry.set_tooltip(tooltip.into());
                self
            }

            /// Shows the text that `tooltip` gives the record on hover or focus of the value, or none for
            /// `None`, in place of [`tooltip`](Self::tooltip)'s.
            pub fn tooltip_with<T: Into<Option<String>>>(
                mut self,
                tooltip: impl Fn(&M) -> T + Send + Sync + 'static,
            ) -> Self {
                self.spec.entry.set_record_tooltip($crate::resource::RecordFn::new(move |record: &M| {
                    tooltip(record).into()
                }));
                self
            }

            /// Aligns the value, as in `Alignment::End`. It sits at the start by default.
            pub fn alignment(mut self, alignment: $crate::schema::Alignment) -> Self {
                self.spec.entry.set_alignment(alignment);
                self
            }

            /// Links the value to the URL that `url_with` gives the record, relative to the panel's page
            /// or absolute, or to none. A URL whose scheme isn't `http`, `https`, `mailto` or `tel`,
            /// such as `javascript:`, links nowhere.
            pub fn url_with<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
                self.spec.entry.set_url($crate::resource::RecordFn::new(move |record: &M| url(record).into()));
                self
            }

            /// Opens the entry's URL in a new tab, which keeps the panel's page open.
            pub fn open_url_in_new_tab(mut self) -> Self {
                self.spec.entry.open_url_in_new_tab();
                self
            }

            /// Shows the record action `A` as a button after the value, as in
            /// `suffix_action::<Publish>()`: the View page shows it as the record offers it to the
            /// user, hidden or disabled as the action's `authorize`, `visible_with` and `disabled` say,
            /// and runs it as the page's header does. `A` is one of the resource's
            /// `record_actions` or `view_header_actions`, or the View page fails with a `500` that
            /// names it. It applies in an infolist, as [`visible_for`](Self::visible_for) does.
            pub fn suffix_action<Act: $crate::action::ActionName>(mut self) -> Self {
                self.spec.entry.set_suffix_action::<Act>();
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
                self.spec.entry.set_suffix_url_action(action);
                self
            }

            /// Sets how many grid columns the entry spans: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of numbers or `ColumnSpan`s.
            pub fn column_span(
                mut self,
                span: impl Into<$crate::schema::Responsive<$crate::schema::ColumnSpan>>,
            ) -> Self {
                self.spec.entry.set_column_span(span.into());
                self
            }

            /// Spans every grid column, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.spec.entry
                    .set_column_span($crate::schema::Responsive::all($crate::schema::ColumnSpan::Full));
                self
            }

            /// Starts the entry at a grid column: a number at every container size, or
            /// [`Responsive`](crate::schema::Responsive) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Responsive<u8>>) -> Self {
                self.spec.entry.set_column_start(start.into().map(|n| n.max(1)));
                self
            }

            /// Places it in its grid's order at every size, before the components without one below zero and
            /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
            /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
            pub fn column_order(mut self, order: impl Into<$crate::schema::Responsive<i16>>) -> Self {
                self.spec.entry.set_column_order(order.into());
                self
            }
        }
    };
}

macro_rules! entry_component {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param: 'static),*> $crate::entries::InfolistComponent<M> for $ty {
            fn into_spec(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn $crate::entries::InfolistComponentSpec> {
                ::std::boxed::Box::new(self.spec)
            }
        }
    };
}

macro_rules! form_entry {
    ([$($param:ident),*] $ty:ty) => {
        impl<M: 'static, $($param: 'static),*> $crate::form::FormComponent<M> for $ty {
            fn into_spec(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn $crate::form::FormComponentSpec> {
                ::std::boxed::Box::new(self.spec)
            }
        }
    };
}

pub(crate) use {entry, entry_component, form_entry};

#[cfg(test)]
pub(crate) mod tests {
    use crate::model_column::fixtures::Post;
    use crate::resource::ErasedRecord;

    pub(crate) fn record(post: &Post) -> ErasedRecord<'_> {
        ErasedRecord::new("posts", post)
    }
}
