//! What a progress column and a progress entry share: the maximum that fills the bar, and the bar's colors.

use serde::Serialize;
use serde_json::{Number, Value};

use crate::form::{json_bound, to_wire};
use crate::model_column::{ModelColumn, Numeric};
use crate::resource::attributes::attribute_of;
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{Color, ProgressThreshold};

/// The colors of a bar that is worse the fuller it is.
pub(crate) const LOWER_IS_BETTER: [(u16, Color); 2] = [(75, Color::Warning), (100, Color::Danger)];

#[derive(Debug, Default)]
pub(crate) struct Bar {
    maximum: Option<Maximum>,
    pub(crate) color: Option<Color>,
    pub(crate) thresholds: Vec<ProgressThreshold>,
}

#[derive(Debug)]
enum Maximum {
    Fixed(Number),
    Column(&'static str, RecordFn<Value>),
    With(RecordFn<Value>),
}

impl Bar {
    pub(crate) fn fill_at_column<M: Serialize + 'static, C: ModelColumn<M>>(&mut self, column: &C) {
        let name = column.name();
        let value = RecordFn::new(move |record: &M| attribute_of(record, name).unwrap_or(Value::Null));
        self.maximum = Some(Maximum::Column(name, value));
    }

    #[track_caller]
    pub(crate) fn fill_at(&mut self, name: &str, max: impl Into<Value>) {
        let max = max.into();
        let max = max.as_f64().filter(|_| max.is_f64()).map_or(max, json_bound);
        match max {
            Value::Number(max) if max.as_f64().is_some_and(|max| max > 0.0) => {
                self.maximum = Some(Maximum::Fixed(max));
            }
            max => panic!("the `{name}` bar fills at a number above zero, not at {max}"),
        }
    }

    pub(crate) fn fill_with<M: 'static, R: Numeric + Serialize>(
        &mut self,
        max: impl Fn(&M) -> R + Send + Sync + 'static,
    ) {
        self.maximum = Some(Maximum::With(RecordFn::new(move |record: &M| {
            serde_json::to_value(max(record)).map_or(Value::Null, to_wire)
        })));
    }

    /// The maximum of every record, for the component's schema.
    #[track_caller]
    pub(crate) fn fixed(&self, name: &str) -> Option<Number> {
        match &self.maximum {
            Some(Maximum::Fixed(max)) => Some(max.clone()),
            Some(_) => None,
            None => {
                panic!(
                    "nothing says what fills the `{name}` bar: set its maximum with `max`, `max_value` or `max_with`"
                )
            }
        }
    }

    /// The column that holds the maximum, which a user may not be allowed to see.
    pub(crate) fn column(&self) -> Option<&'static str> {
        match self.maximum {
            Some(Maximum::Column(name, _)) => Some(name),
            _ => None,
        }
    }

    /// `record`'s own maximum, unless `is_withheld` keeps the column that holds it from the user.
    pub(crate) fn max_value(
        &self,
        record: &ErasedRecord<'_>,
        is_withheld: impl FnOnce(&'static str) -> bool,
    ) -> Option<Value> {
        let (Maximum::Column(_, value) | Maximum::With(value)) = self.maximum.as_ref()? else {
            return None;
        };
        if self.column().is_some_and(is_withheld) {
            return None;
        }
        Some(value.call(record)).filter(|value| !value.is_null())
    }
}

/// Adds `added` to `thresholds`, in the order of their shares. A later color of a share replaces the earlier one.
pub(crate) fn add_thresholds(thresholds: &mut Vec<ProgressThreshold>, added: impl IntoIterator<Item = (u16, Color)>) {
    for (from, color) in added {
        thresholds.retain(|threshold| threshold.from != from);
        thresholds.push(ProgressThreshold { from, color });
    }
    thresholds.sort_by_key(|threshold| threshold.from);
}

macro_rules! bar {
    ([$($param:ident),*] $ty:ty, $base:ident) => {
        impl<M: 'static, $($param),*> $ty {
            /// Fills the bar at the record's value of `column`, as a meetup's capacity fills the bar of its
            /// reserved seats. A user from whom the page withholds `column` sees the value alone.
            pub fn max<C>(mut self, column: C) -> Self
            where
                M: ::serde::Serialize,
                C: $crate::model_column::ModelColumn<M>,
                C::Value: $crate::model_column::Numeric,
            {
                self.spec.bar.fill_at_column(&column);
                self
            }

            /// Fills the bar at `max` on every record, as in `max_value(100)` for a percentage.
            ///
            /// # Panics
            ///
            /// When `max` isn't above zero, so that the panel fails to boot.
            #[track_caller]
            pub fn max_value(mut self, max: V::Number) -> Self
            where
                V: $crate::model_column::Numeric,
            {
                self.spec.bar.fill_at(self.spec.$base.name(), max);
                self
            }

            /// Fills the bar at the number that `max` gives each record, or shows the value alone for
            /// `None`. The server runs it, for every user who sees the bar.
            pub fn max_with<R>(mut self, max: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
            where
                R: $crate::model_column::Numeric + ::serde::Serialize,
            {
                self.spec.bar.fill_with(max);
                self
            }

            /// The color of the bar below its [`thresholds`](Self::thresholds). A bar with neither is
            /// `Color::Primary`, and `Color::Success` once it is full.
            pub fn color(mut self, color: $crate::schema::Color) -> Self {
                self.spec.bar.color = Some(color);
                self
            }

            /// Colors the bar from a share of its maximum up, in percent, as in
            /// `[(50, Color::Warning), (100, Color::Danger)]`. The highest share that the value reaches
            /// wins, and a later color of a share replaces the earlier one.
            pub fn thresholds(
                mut self,
                thresholds: impl IntoIterator<Item = (u16, $crate::schema::Color)>,
            ) -> Self {
                $crate::progress::add_thresholds(&mut self.spec.bar.thresholds, thresholds);
                self
            }

            /// Warns as the bar fills, for a value that is worse the closer it is to its maximum, such as a
            /// quota: `Color::Warning` from 75% and `Color::Danger` once it is full.
            pub fn lower_is_better(self) -> Self {
                self.thresholds($crate::progress::LOWER_IS_BETTER)
            }
        }
    };
}

pub(crate) use bar;
