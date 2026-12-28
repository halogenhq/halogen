use std::marker::PhantomData;

use super::{Field, FormComponent, FormComponentSpec};
use crate::action::form_action::FormActionEntry;
use crate::action::{ClientAction, FormAction};
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// A row of actions among the components of a form of the model `M`, such as "Locate on map" under
/// a venue's address, which no one field owns:
///
/// ```ignore
/// Fieldset::new("Address").schema((
///     TextInput::new(Venue::address).required(),
///     TextInput::new(Venue::city).required(),
///     FormActions::new().add::<LocateOnMap>(),
/// ))
/// ```
///
/// It takes [`FormAction`]s, which run on the server with the form's state, and
/// [`ClientAction`]s, which the browser runs alone. It writes nothing, and the layouts that hold it
/// hide it as they hide their fields.
pub struct FormActions<M> {
    spec: FormActionsSpec,
    model: PhantomData<fn() -> M>,
}

#[derive(Default)]
struct FormActionsSpec {
    actions: Vec<FormActionEntry>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    visibility: Visibility,
}

impl<M> std::fmt::Debug for FormActions<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("FormActions").finish_non_exhaustive()
    }
}

impl<M: Send + Sync + 'static> FormActions<M> {
    /// An empty row.
    pub fn new() -> Self {
        Self {
            spec: FormActionsSpec::default(),
            model: PhantomData,
        }
    }

    /// Adds the form action `A`.
    pub fn add<A: FormAction<M>>(mut self) -> Self {
        self.spec.actions.push(FormActionEntry::server::<A, M>(None));
        self
    }

    /// Adds `action`, which the browser runs alone.
    pub fn add_client(mut self, action: ClientAction<M>) -> Self {
        self.spec.actions.push(FormActionEntry::client(&action));
        self
    }

    /// Sets how many grid columns the row spans: all of them unless set.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.column_span = span.into();
        self
    }

    /// Starts the row at a grid column.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.column_order = order.into();
        self
    }

    pub(crate) fn into_entries(self) -> Vec<FormActionEntry> {
        self.spec.actions
    }
}

impl<M: Send + Sync + 'static> Default for FormActions<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Send + Sync + 'static> FormComponent<M> for FormActions<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for FormActionsSpec {
    fn to_schema(&self) -> schema::Component {
        schema::Actions {
            actions: self.actions.iter().map(FormActionEntry::to_schema).collect(),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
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

    fn visibilities(&self) -> Vec<&Visibility> {
        vec![&self.visibility]
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.actions.iter().collect()
    }
}
