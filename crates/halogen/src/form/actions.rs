//! A row of actions among a form's components.

use std::marker::PhantomData;

use super::{Field, FormComponent};
use crate::action::form_action::FormActionEntry;
use crate::action::{ClientAction, FormAction};
use crate::schema::{self, Breakpoints, ColumnSpan, Visibility};

/// A row of actions among the components of a form of the model `M`, such as "Locate on map" under
/// a venue's address, which no one field owns:
///
/// ```ignore
/// Fieldset::new("Address").schema((
///     TextInput::new(Venue::address).required(),
///     TextInput::new(Venue::city).required(),
///     Actions::new().add::<LocateOnMap>(),
/// ))
/// ```
///
/// It takes [`FormAction`]s, which run on the server with the form's state, and
/// [`ClientAction`]s, which the browser runs alone. It writes nothing, and the layouts that hold it
/// hide it as they hide their fields.
pub struct Actions<M> {
    actions: Vec<FormActionEntry>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    visibility: Visibility,
    model: PhantomData<fn() -> M>,
}

impl<M: Send + Sync + 'static> Actions<M> {
    /// An empty row.
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            visibility: Visibility::default(),
            model: PhantomData,
        }
    }

    /// Adds the form action `A`.
    pub fn add<A: FormAction<M>>(mut self) -> Self {
        self.actions.push(FormActionEntry::server::<A, M>(None));
        self
    }

    /// Adds `action`, which the browser runs alone.
    pub fn add_client(mut self, action: ClientAction<M>) -> Self {
        self.actions.push(FormActionEntry::client(&action));
        self
    }

    /// Sets how many grid columns the row spans: all of them unless set.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Starts the row at a grid column.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    /// The row's actions, which a layout shows in a place of its own, such as a section's header.
    pub(crate) fn into_entries(self) -> Vec<FormActionEntry> {
        self.actions
    }
}

impl<M: Send + Sync + 'static> Default for Actions<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Send + Sync + 'static> FormComponent<M> for Actions<M> {
    fn to_schema(&self) -> schema::Component {
        schema::Actions {
            actions: self.actions.iter().map(FormActionEntry::to_schema).collect(),
            column_span: self.column_span,
            column_start: self.column_start,
            visibility: self.visibility.clone(),
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        Vec::new()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        super::hide_within(
            &mut self.visibility.hidden_on,
            &mut self.visibility.visible_when,
            &mut self.visibility.hidden_when,
            layout,
        );
        for action in &mut self.actions {
            for operation in &layout.hidden_on {
                action.hide_on(*operation);
            }
        }
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.actions.iter().collect()
    }
}
