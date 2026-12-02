use std::any::type_name;

use laravel::event::EventFake;

use crate::events::WriteEvent;

/// Assert that the panel dispatched a write event of type `E` that `matches`, as the framework's
/// event fake recorded it:
///
/// ```ignore
/// use halogen::events::RecordUpdated;
/// use laravel::event;
///
/// let events = event::fake();
/// app.halogen().update::<PostResource>(post.id, json!({ "title": "New" })).acting_as(&ann).await;
/// assert_write_event::<RecordUpdated>(&events, |event| {
///     event.resource == "posts" && event.change("title").is_some_and(|change| change.new == "New")
/// });
/// ```
///
/// Inside a database transaction, the fake records an event when the transaction commits, so a
/// write that rolled back dispatched none.
///
/// # Panics
///
/// Panics when no recorded event of type `E` matches, listing those that were recorded.
#[track_caller]
pub fn assert_write_event<E: WriteEvent>(events: &EventFake, matches: impl Fn(&E) -> bool) {
    let recorded = events.dispatched::<E>();
    assert!(
        recorded.iter().any(|event| matches(event)),
        "expected a `{}` write event matching the predicate; recorded {} of them: {:#?}",
        type_name::<E>(),
        recorded.len(),
        recorded.iter().map(|event| &**event).collect::<Vec<&E>>(),
    );
}
