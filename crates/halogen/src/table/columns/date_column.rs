use std::marker::PhantomData;

use crate::model_column::{DateTime, ModelColumn};
use crate::table::{Column, column};

/// Shows a `Timestamp` or `Option<Timestamp>` column in the viewer's locale and time zone, as a
/// date and time unless [`date`](Self::date), [`time`](Self::time) or [`since`](Self::since) says
/// otherwise.
pub struct DateColumn<M> {
    column: Column,
    model: PhantomData<fn() -> M>,
}

impl<M> DateColumn<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTime,
    {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }

    /// Shows the date without the time, as in "Mar 4, 2026".
    pub fn date(self) -> Self {
        self.format("date")
    }

    /// Shows the date and the time, as in "Mar 4, 2026, 2:30 PM". This is the default.
    pub fn date_time(self) -> Self {
        self.format("dateTime")
    }

    /// Shows the time without the date, as in "2:30 PM".
    pub fn time(self) -> Self {
        self.format("time")
    }

    /// Shows how long ago the moment was, or how far ahead it is, as in "3 days ago", with the
    /// date and time on hover.
    pub fn since(self) -> Self {
        self.format("since")
    }

    fn format(mut self, format: &'static str) -> Self {
        self.column.prop("format", format);
        self
    }
}

column!(DateColumn, "DateColumn");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TableColumn;

    #[test]
    fn the_last_format_wins() {
        let format = |column: DateColumn<Post>| column.to_schema().props.get("format").cloned();
        assert_eq!(format(DateColumn::new(Post::CREATED_AT)), None);
        assert_eq!(format(DateColumn::new(Post::CREATED_AT).date()), Some(json!("date")));
        assert_eq!(format(DateColumn::new(Post::PUBLISHED_AT).time()), Some(json!("time")));
        assert_eq!(
            format(DateColumn::new(Post::CREATED_AT).since().date_time()),
            Some(json!("dateTime"))
        );
        assert_eq!(format(DateColumn::new(Post::CREATED_AT).since()), Some(json!("since")));
    }
}
