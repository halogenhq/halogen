//! Layout components, which arrange the components they hold. A layout writes no column itself:
//! its fields are validated and written as the form's.

pub(super) mod grid;
pub(super) mod section;

use crate::entries::Entry;
use crate::form::{Field, FormComponent};
use crate::schema::{self, Breakpoints};

fn children_schema<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<schema::Component> {
    components.iter().map(|component| component.to_schema()).collect()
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
