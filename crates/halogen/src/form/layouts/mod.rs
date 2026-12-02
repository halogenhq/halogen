//! Layout components, which arrange the components they hold. A layout writes no column itself:
//! its fields are validated and written as the form's.

pub(super) mod grid;
pub(super) mod section;
pub(super) mod tabs;
pub(super) mod wizard;

use crate::entries::Entry;
use crate::form::{Field, FieldAccess, FormComponent};
use crate::schema::{self, Breakpoints};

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

fn children_entries<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&dyn Entry<M>> {
    components.iter().flat_map(|component| component.entries()).collect()
}

/// `columns` with each breakpoint's number of columns at least one.
pub(super) fn at_least_one(columns: Breakpoints<u8>) -> Breakpoints<u8> {
    columns.map(|columns| columns.max(1))
}
