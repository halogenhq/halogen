//! Layout components, which arrange the components they hold. A layout writes no column itself:
//! its fields are validated and written as the form's.

pub(super) mod callout;
pub(super) mod fieldset;
pub(super) mod grid;
pub(super) mod group;
pub(super) mod section;
pub(super) mod tabs;
pub(super) mod wizard;

use crate::action::form_action::FormActionEntry;
use crate::entries::{Entry, EntryRelation, InfolistComponent, InfolistEntry};
use crate::form::expr::{all_of, any_of};
use crate::form::{Field, FieldAccess, FormComponent};
use crate::schema::{self, Breakpoints, Expr, Operation, Visibility};

/// The schemas of a layout's components as one user may see them, by their `access`. `None` when
/// it hides every one of them, so that the layout isn't shown empty.
fn children_schema<M: 'static>(
    components: &[Box<dyn FormComponent<M>>],
    access: &FieldAccess,
) -> Option<Vec<schema::Component>> {
    let children: Vec<_> = components
        .iter()
        .filter_map(|component| component.to_schema_for(access))
        .collect();
    (!children.is_empty() || components.is_empty()).then_some(children)
}

fn children_fields<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&Field> {
    components.iter().flat_map(|component| component.fields()).collect()
}

fn children_actions<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&FormActionEntry> {
    components
        .iter()
        .flat_map(|component| component.form_actions())
        .collect()
}

fn children_entries<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&dyn Entry<M>> {
    components.iter().flat_map(|component| component.entries()).collect()
}

/// `columns` with each breakpoint's number of columns at least one.
pub(super) fn at_least_one(columns: Breakpoints<u8>) -> Breakpoints<u8> {
    columns.map(|columns| columns.max(1))
}

/// Hides each of `components` wherever `layout` hides the layout that holds them.
fn hide_children<C: LayoutChild + ?Sized>(components: &mut [Box<C>], layout: &Visibility) {
    for component in components {
        component.hide_with(layout);
    }
}

/// Adds `layout`, the visibility of a layout, to that of a component it holds, given as its
/// `hidden_on`, `visible_when` and `hidden_when`: the component is hidden on the layout's pages too,
/// and while the layout's conditions hide it.
pub(crate) fn hide_within(
    hidden_on: &mut Vec<Operation>,
    visible_when: &mut Option<Expr>,
    hidden_when: &mut Option<Expr>,
    layout: &Visibility,
) {
    for operation in &layout.hidden_on {
        if !hidden_on.contains(operation) {
            hidden_on.push(*operation);
        }
    }
    if let Some(expr) = &layout.visible_when {
        *visible_when = Some(all_of(visible_when.take().into_iter().chain([expr.clone()])));
    }
    if let Some(expr) = &layout.hidden_when {
        *hidden_when = Some(any_of(hidden_when.take().into_iter().chain([expr.clone()])));
    }
}

/// What a layout holds its components as: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// or [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`. The layout's visibility
/// adds to that of each component it holds.
pub trait LayoutChild {
    /// Hides the component wherever `layout` hides the layout that holds it.
    fn hide_with(&mut self, layout: &Visibility);
}

impl<M: 'static> LayoutChild for dyn FormComponent<M> {
    fn hide_with(&mut self, layout: &Visibility) {
        FormComponent::hide_with(self, layout);
    }
}

/// The schemas of an infolist layout's components.
fn infolist_schema<M: 'static>(components: &[Box<dyn InfolistComponent<M>>]) -> Vec<schema::Component> {
    components.iter().map(|component| component.to_schema()).collect()
}

/// Gives the relationship entries of an infolist layout's components their relations.
fn bind_children<M: 'static>(components: &mut [Box<dyn InfolistComponent<M>>], relations: &[EntryRelation<M>]) {
    for component in components {
        component.bind_relations(relations);
    }
}

/// The entries of an infolist layout's components.
fn infolist_entries<M: 'static>(components: &[Box<dyn InfolistComponent<M>>]) -> Vec<InfolistEntry<'_, M>> {
    components.iter().flat_map(|component| component.entries()).collect()
}
