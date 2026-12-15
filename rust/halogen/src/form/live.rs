//! When a live field sends its form's state to the server, for its `after_state_updated` (see
//! [`FormState`](super::FormState)).

use std::time::Duration;

use crate::schema::LiveField;

/// A field that sends its form's state as its value changes, at once.
pub(crate) const ON_CHANGE: LiveField = LiveField {
    on_blur: false,
    debounce: None,
};

/// A field that sends its form's state once the user leaves it.
pub(crate) const ON_BLUR: LiveField = LiveField {
    on_blur: true,
    debounce: None,
};

/// A field that sends its form's state once its value has stopped changing for `delay`.
pub(crate) fn debounced(delay: Duration) -> LiveField {
    LiveField {
        on_blur: false,
        debounce: Some(u32::try_from(delay.as_millis()).unwrap_or(u32::MAX)),
    }
}

/// Gives a field type `live`, `live_on_blur`, `live_debounced` and `after_state_updated`, as
/// [`field!`](super::field::field) gives it the modifiers every field has.
macro_rules! modifiers {
    ($ty:ident $(<$($v:ident),+>)?) => {
        impl<M $($(, $v)+)?> $ty<M $($(, $v)+)?> {
            /// Sends the form's state for the field's
            /// [`after_state_updated`](Self::after_state_updated) as its value changes, at once,
            /// which a field with one does unless told otherwise.
            pub fn live(mut self) -> Self {
                self.field.set_live($crate::form::live::ON_CHANGE);
                self
            }

            /// Sends the form's state for the field's
            /// [`after_state_updated`](Self::after_state_updated) once the user leaves the field,
            /// rather than as they type.
            pub fn live_on_blur(mut self) -> Self {
                self.field.set_live($crate::form::live::ON_BLUR);
                self
            }

            /// Sends the form's state for the field's
            /// [`after_state_updated`](Self::after_state_updated) once its value has stopped
            /// changing for `delay`, as in `live_debounced(500.milliseconds())`.
            pub fn live_debounced(mut self, delay: impl Into<::laravel::time::ZonedDateTimeArithmetic>) -> Self {
                self.field.set_live($crate::form::live::debounced($crate::time::exact(delay)));
                self
            }

            /// Runs `hook` on the server each time the user changes the field, with the form's
            /// state as the browser holds it and the user, without writing the record. `hook` reads
            /// and sets the other fields' values, typed by their columns, and changes how the page
            /// shows them (see [`FormState`](crate::form::FormState)). The page merges what it
            /// changed, and drops an answer that a later change overtook.
            ///
            /// ```ignore
            /// Select::relationship(Meetup::venue_id, Venue::name).after_state_updated(
            ///     async |state: &mut FormState<Meetup>, _: &User| {
            ///         if let Some(venue) = state.get(Meetup::venue_id).flatten() {
            ///             let venue = Venue::find(venue).await?;
            ///             state.set(Meetup::capacity, venue.map(|venue| venue.capacity));
            ///         }
            ///         Ok(())
            ///     },
            /// )
            /// ```
            ///
            /// The field sends the state as its value changes, unless
            /// [`live_on_blur`](Self::live_on_blur) or [`live_debounced`](Self::live_debounced)
            /// says otherwise. The request is authorized as a save of the form is: on a resource's
            /// form, the policy's `create`, or its `update` of the record; on a schema page's, the
            /// page's `authorize_submit`; on a relation manager's, its create or edit action; and
            /// the fields' `visible_for` and `editable_for` on each. `hook` reads only the fields
            /// that the user may see, and sets only those that they may change. A user of another
            /// type than `hook` takes is a server error.
            ///
            /// In a repeater's or a builder's item, `hook` takes the item's own state, typed by
            /// the item's struct, and the page sends and merges it under the item's path, as
            /// `sections.1.data.title`: the hook neither reads nor sets the rest of the form.
            pub fn after_state_updated<U, F>(mut self, hook: F) -> Self
            where
                M: 'static,
                U: Send + Sync + 'static,
                F: for<'s> $crate::form::StateUpdated<'s, M, U> + Send + Sync + 'static,
            {
                let owner = format!("the `{}` field's `after_state_updated`", self.field.name());
                self.field
                    .set_after_state_updated($crate::form::state::StateHook::new(owner, hook));
                self
            }
        }
    };
}

pub(crate) use modifiers;
