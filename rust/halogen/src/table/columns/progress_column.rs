use std::marker::PhantomData;

use serde_json::Value;

use super::CellStates;
use crate::i18n::Label;
use crate::model_column::{HasRelation, Marker, ModelColumn, Numeric, RelationSource, RelationValue};
use crate::progress::{Bar, bar};
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{self, CellState};
use crate::table::summaries::{Summary, add_summaries};
use crate::table::{Aggregated, Column, ColumnSpec, IntoSummarizers, Stored, TableColumn, column};

/// Shows a number as a bar that fills as it nears a maximum, beside both as text, as "6 of 80". A
/// value above the maximum fills the bar and one below zero leaves it empty, and the text keeps the
/// value as it is. A record whose maximum is zero or nothing shows the value alone.
///
/// `V` is the number's type, and `S` is where it comes from: [`Stored`], a model column, as in
/// [`new`](ProgressColumn::new); or [`Aggregated`], the records of a relation or a sum over them, as
/// in [`count`](ProgressColumn::count) and [`sum`](ProgressColumn::sum). The maximum is another
/// column's value with [`max`](Self::max), the same number for every record with
/// [`max_value`](Self::max_value), or what a closure gives each record with
/// [`max_with`](Self::max_with), and the panel fails to boot without one.
///
/// ```ignore
/// ProgressColumn::new(Meetup::reserved_seats).max(Meetup::capacity).lower_is_better()
/// ProgressColumn::new(Task::percent_done).max_value(100)
/// ProgressColumn::count(Issue::deliveries).max_with(|issue: &Issue| issue.readers)
/// ```
pub struct ProgressColumn<M, V, S = Stored> {
    spec: ProgressColumnSpec,
    model: Marker<(M, V, S)>,
}

struct ProgressColumnSpec {
    column: Column,
    bar: Bar,
    placeholder: Option<Label>,
    summaries: Vec<Summary>,
    cells: CellStates,
}

impl<M, V, S> std::fmt::Debug for ProgressColumn<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ProgressColumn").finish_non_exhaustive()
    }
}

impl<M, V: Numeric> ProgressColumn<M, V> {
    /// A bar of `column`'s value, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(Column::new(column.name()))
    }

    /// Summarizes the column's numbers in the table's footer and in each group's row, as
    /// [`TextColumn::summarize`](crate::table::TextColumn::summarize) does, rather than
    /// the maximums that fill its bars.
    ///
    /// # Panics
    ///
    /// When the column summarizes its values twice the same way, or counts its icons, which only an
    /// [`IconColumn`](crate::table::IconColumn) draws, so that the panel fails to boot.
    #[track_caller]
    pub fn summarize(mut self, summaries: impl IntoSummarizers<V>) -> Self {
        add_summaries(&mut self.spec.summaries, summaries, self.spec.column.name());
        self
    }

    /// Lets users sort the table by this column's value, whatever share of its maximum it is.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }
}

impl<M> ProgressColumn<M, i64, Aggregated> {
    /// A bar of how many records `relation` relates to each record, as
    /// [`TextColumn::count`](crate::table::TextColumn::count) counts them.
    #[track_caller]
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of(Column::relation(RelationSource::of::<R>(RelationValue::Count)))
    }
}

impl<M, V> ProgressColumn<M, V, Aggregated> {
    /// A bar of the sum of `column` over the records that `relation` relates to each record, as
    /// [`TextColumn::sum`](crate::table::TextColumn::sum) adds them up.
    #[track_caller]
    pub fn sum<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric<Number = V>,
    {
        Self::of(Column::relation(RelationSource::of::<R>(RelationValue::Sum(
            column.name(),
        ))))
    }

    /// Lets users sort the table by the count or the sum. A cursor-paginated table can't sort by one,
    /// which the panel checks at boot.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }
}

impl<M, V, S> ProgressColumn<M, V, S> {
    fn of(column: Column) -> Self {
        Self {
            spec: ProgressColumnSpec {
                column,
                bar: Bar::default(),
                placeholder: None,
                summaries: Vec::new(),
                cells: CellStates::default(),
            },
            model: PhantomData,
        }
    }

    /// The text of a cell without a value.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }

    /// Shows the text that `tooltip` gives each record on hover or focus of its cell, or none for
    /// `None`. The list runs it on the server, for each row.
    pub fn tooltip_with<R: Into<Option<String>>>(mut self, tooltip: impl Fn(&M) -> R + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.tooltip = Some(RecordFn::new(move |record: &M| tooltip(record).into()));
        self
    }

    /// Shows the text that `description` gives each record under its bar, or none for `None`. The list
    /// runs it on the server, for each row.
    pub fn description_with<R: Into<Option<String>>>(
        mut self,
        description: impl Fn(&M) -> R + Send + Sync + 'static,
    ) -> Self
    where
        M: 'static,
    {
        self.spec.cells.description = Some(RecordFn::new(move |record: &M| description(record).into()));
        self
    }
}

column!(ProgressColumn<V, S>);
bar!([V, S] ProgressColumn<M, V, S>, column);

impl ColumnSpec for ProgressColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::ProgressColumn {
            column: self.column.base(),
            max_value: self.bar.fixed(self.column.name()),
            color: self.bar.color,
            thresholds: self.bar.thresholds.clone(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            summarizers: self.summaries.iter().map(Summary::to_schema).collect(),
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<CellState> {
        self.cells.of(record)
    }

    fn summaries(&self) -> &[Summary] {
        &self.summaries
    }

    fn max_value(&self, record: &ErasedRecord<'_>, is_withheld: &dyn Fn(&str) -> bool) -> Option<Value> {
        self.bar.max_value(record, is_withheld)
    }
}

impl<M: 'static, V: 'static, S: 'static> TableColumn<M> for ProgressColumn<M, V, S> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::schema::Color;
    use crate::table::{Average, Count, Sum};

    fn schema<V: 'static, S: 'static>(column: ProgressColumn<Post, V, S>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_bar_carries_its_maximum_and_colors() {
        assert_eq!(
            schema(
                ProgressColumn::new(Post::ID)
                    .max_value(100)
                    .color(Color::Info)
                    .lower_is_better()
                    .thresholds([(50, Color::Gray), (100, Color::Warning)])
                    .placeholder("Not started")
                    .sortable()
            ),
            json!({
                "component": "ProgressColumn",
                "name": "id",
                "label": "Id",
                "sortable": true,
                "searchable": false,
                "toggleable": false,
                "maxValue": 100,
                "color": "info",
                "thresholds": [
                    { "from": 50, "color": "gray" },
                    { "from": 75, "color": "warning" },
                    { "from": 100, "color": "warning" },
                ],
                "placeholder": "Not started",
            })
        );
    }

    #[test]
    fn a_bar_sums_up_its_numbers() {
        let views = ProgressColumn::new(Post::VIEWS)
            .max_value(100)
            .summarize((Sum::new().label("Views"), Average::new()));
        assert_eq!(views.spec.summaries().len(), 2);
        assert_eq!(
            schema(views)["summarizers"],
            json!([{ "kind": "sum", "label": "Views" }, { "kind": "average" }])
        );
    }

    #[test]
    #[should_panic(expected = "the `views` column counts its icons, which only an `IconColumn` draws")]
    fn a_bar_has_no_icons_to_count() {
        let _ = ProgressColumn::new(Post::VIEWS).summarize(Count::new().icons());
    }

    #[derive(serde::Serialize)]
    struct Meetup {
        capacity: Option<i32>,
    }

    struct Seats(&'static str);

    impl ModelColumn<Meetup> for Seats {
        type Value = Option<i32>;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    #[test]
    fn a_records_own_maximum_leaves_the_schema_and_a_row_that_withholds_its_column() {
        let meetup = |capacity| Meetup { capacity };
        let of = |column: &ProgressColumn<Meetup, Option<i32>>, meetup: &Meetup, withheld: &[&str]| {
            let record = ErasedRecord::new("meetups", meetup);
            column.spec.max_value(&record, &|name| withheld.contains(&name))
        };
        let seats = || ProgressColumn::new(Seats("reserved_seats"));
        let own = seats().max(Seats("capacity"));
        assert_eq!(of(&own, &meetup(Some(80)), &["reserved_seats"]), Some(json!(80)));
        assert_eq!(of(&own, &meetup(Some(80)), &["capacity"]), None);
        assert_eq!(of(&own, &meetup(None), &[]), None);

        let with = seats().max_with(|meetup: &Meetup| meetup.capacity.map(|capacity| capacity / 2));
        assert_eq!(of(&with, &meetup(Some(80)), &["capacity"]), Some(json!(40)));
        assert_eq!(of(&seats().max_value(60), &meetup(Some(80)), &[]), None);
        let schema = serde_json::to_value(own.spec.to_schema()).unwrap();
        assert!(schema.get("maxValue").is_none());
    }

    #[test]
    #[should_panic(expected = "nothing says what fills the `id` bar")]
    fn a_bar_without_a_maximum_fails_the_boot() {
        schema(ProgressColumn::new(Post::ID));
    }

    #[test]
    #[should_panic(expected = "the `id` bar fills at a number above zero, not at 0")]
    fn a_bar_fills_at_a_number_above_zero() {
        let _ = ProgressColumn::new(Post::ID).max_value(0);
    }
}
