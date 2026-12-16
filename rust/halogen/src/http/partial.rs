use laravel::prelude::*;

use super::middleware::SHARED_PROPS;
use crate::schema::PageComponent;

// The props that a partial reload names, by their first segment, or none for a whole visit and a reload of all props but
// some.
pub(crate) fn named(request: &Request) -> Option<impl Iterator<Item = &str>> {
    request.header("x-inertia-partial-component")?;
    let props = request.header("x-inertia-partial-data")?;
    Some(props.split(',').filter_map(|prop| prop.trim().split('.').next()))
}

// Inertia answers a reload of another page as a whole visit.
fn named_of(request: &Request, page: PageComponent) -> Option<impl Iterator<Item = &str>> {
    named(request).filter(|_| request.header("x-inertia-partial-component") == Some(page.as_str()))
}

// Whether the answer to `request` holds `prop` of `page`.
pub(crate) fn takes(request: &Request, page: PageComponent, prop: &str) -> bool {
    named_of(request, page).is_none_or(|mut props| props.any(|named| named == prop))
}

// Whether `request` reloads only props that every page of the panel shares, as the bell's count is.
pub(crate) fn takes_shared_alone(request: &Request, page: PageComponent) -> bool {
    named_of(request, page).is_some_and(|mut props| props.all(|named| SHARED_PROPS.contains(&named)))
}
