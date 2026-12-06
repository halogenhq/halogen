use std::marker::PhantomData;

use laravel::time::civil;

use crate::form::{Field, FormDefaults, field};
use crate::model_column::{ModelColumn, Time};
use crate::schema;

/// A time of day input, bound to a `civil::Time` column or an `Option` of one. The browser sends the
/// time as `HH:MM:SS`, or `HH:MM` without seconds, which no time zone shifts. An empty input sends
/// `null`.
///
/// ```ignore
/// TimePicker::new(Meetup::starts_at).without_seconds().default(civil::time(18, 30, 0, 0))
/// ```
pub struct TimePicker<M> {
    field: Field,
    seconds: Option<bool>,
    model: PhantomData<fn() -> M>,
}

impl<M> TimePicker<M> {
    /// A time picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Time,
    {
        Self {
            field: Field::of(&column, <C::Value as Time>::NULLABLE),
            seconds: None,
            model: PhantomData,
        }
    }

    /// Sets the time the create page starts with, which a create also writes when the input
    /// leaves the field out.
    pub fn default(mut self, time: civil::Time) -> Self {
        self.field.set_default(time.to_string().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.opens_at)`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U: Send + Sync + 'static>(
        mut self,
        default: impl Fn(&U) -> civil::Time + Send + Sync + 'static,
    ) -> Self {
        self.field
            .set_default_with(default, |time| Some(time.to_string().into()));
        self
    }

    /// Picks hours and minutes only. The time written then has no seconds.
    pub fn without_seconds(mut self) -> Self {
        self.seconds = Some(false);
        self
    }

    /// Picks the seconds too, even when the panel's [`FormDefaults`] leave them out, which they don't
    /// unless told to.
    pub fn seconds(mut self) -> Self {
        self.seconds = Some(true);
        self
    }

    fn to_builtin(&self) -> schema::TimePicker {
        schema::TimePicker {
            field: self.field.base(),
            without_seconds: !self.seconds.unwrap_or_else(|| FormDefaults::current().has_seconds()),
        }
    }
}

field!(TimePicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{FormComponent, FormValue};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_time_picker_starts_with_a_time_its_column_takes() {
        let picker = TimePicker::new(Post::STARTS_AT)
            .default(civil::time(18, 30, 0, 0))
            .without_seconds();
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap();
        assert_eq!(schema["component"], json!("TimePicker"));
        assert_eq!(schema["default"], json!("18:30:00"));
        assert_eq!(schema["withoutSeconds"], json!(true));
        assert!(civil::Time::decode(schema["default"].clone()).is_some());
        assert!(!picker.field.is_nullable());
        assert!(TimePicker::<Post>::new(Post::ENDS_AT).field.is_nullable());
    }
}
