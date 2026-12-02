use std::marker::PhantomData;

use serde_json::Value;

use crate::form::input::is_date;
use crate::form::{Field, field};
use crate::model_column::{DateTime, ModelColumn};
use crate::schema;

/// A date and time input, bound to a `Timestamp` or `civil::Date` column, or an `Option` of one.
///
/// On a `Timestamp` column, the browser shows the instant in its own time zone, which it names next
/// to the input, and sends it back as an RFC 3339 string. On a `Date` column, or with
/// [`without_time`](Self::without_time), it picks a date only and sends it as `YYYY-MM-DD`, which no
/// time zone shifts. An empty input sends `null`.
pub struct DateTimePicker<M> {
    field: Field,
    without_time: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> DateTimePicker<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTime,
    {
        Self {
            field: Field::new(column.name(), <C::Value as DateTime>::NULLABLE),
            without_time: <C::Value as DateTime>::WITHOUT_TIME,
            model: PhantomData,
        }
    }

    /// Picks a date only. On a `Timestamp` column, the field writes midnight UTC of the chosen date,
    /// so that the date reads the same in every time zone. A `Date` column picks a date only anyway.
    pub fn without_time(mut self) -> Self {
        if !self.without_time {
            self.without_time = true;
            self.field.dehydrate_using(midnight_utc);
        }
        self
    }

    pub fn is_without_time(&self) -> bool {
        self.without_time
    }

    fn to_builtin(&self) -> schema::DateTimePicker {
        schema::DateTimePicker {
            field: self.field.base(),
            without_time: self.without_time,
        }
    }
}

field!(DateTimePicker);

/// The instant a `Timestamp` column stores for the date `YYYY-MM-DD`: its midnight in UTC. Any other
/// value is left for the column to reject.
fn midnight_utc(value: Value) -> Value {
    match value {
        Value::String(date) if is_date(&date) => Value::String(format!("{date}T00:00:00Z")),
        value => value,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn schema(picker: DateTimePicker<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap()
    }

    #[test]
    fn a_date_column_picks_a_date_only() {
        let expires = DateTimePicker::new(Post::EXPIRES_ON);
        assert!(expires.is_without_time() && expires.field.is_nullable());
        assert_eq!(schema(expires)["withoutTime"], json!(true));

        let published = schema(DateTimePicker::new(Post::PUBLISHED_AT));
        assert_eq!(published.get("withoutTime"), None);
        assert_eq!(published["label"], json!("Published at"));
    }

    #[test]
    fn a_timestamp_without_time_writes_midnight_utc() {
        let form = Form::<Post>::new().schema((DateTimePicker::new(Post::PUBLISHED_AT).without_time(),));
        assert_eq!(
            schema(DateTimePicker::new(Post::PUBLISHED_AT).without_time())["withoutTime"],
            json!(true)
        );
        let Value::Object(input) = json!({ "published_at": "2026-12-02" }) else {
            unreachable!()
        };
        assert_eq!(
            form.dehydrate(Operation::Edit, input, None).unwrap()["published_at"],
            json!("2026-12-02T00:00:00Z")
        );
        for kept in [json!(null), json!("2026-12-02T10:00:00Z"), json!("soon")] {
            let Value::Object(input) = json!({ "published_at": kept.clone() }) else {
                unreachable!()
            };
            assert_eq!(
                form.dehydrate(Operation::Edit, input, None).unwrap()["published_at"],
                kept
            );
        }

        let Value::Object(input) = json!({ "expires_on": "2026-12-02" }) else {
            unreachable!()
        };
        let dates = Form::<Post>::new().schema((DateTimePicker::new(Post::EXPIRES_ON).without_time(),));
        assert_eq!(
            dates.dehydrate(Operation::Edit, input, None).unwrap()["expires_on"],
            json!("2026-12-02")
        );
    }
}
