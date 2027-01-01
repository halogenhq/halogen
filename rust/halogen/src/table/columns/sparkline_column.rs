use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

use serde_json::Value;

use super::{Loader, keyed_loader};
use crate::i18n::Label;
use crate::model_column::{DateTime, HasRelation, Marker, ModelColumn, RelationSource, RelationValue};
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::{self, Color};
use crate::sparkline::{RelatedRows, RelatedTrend, Trended, trend_setters, write_points};
use crate::table::{Column, ColumnSpec, Loaded, TableColumn, column};
use crate::widgets::Moment;

/// Draws a record's numbers, in the order of time, as a line without axes: how its related records
/// come in, or numbers that another service holds.
///
/// `S` is where the numbers come from: [`Trended`], the related records `N` per bucket of a date, as
/// in [`trend`](SparklineColumn::trend), or [`Loaded`], as in [`loaded`](SparklineColumn::loaded).
///
/// ```ignore
/// SparklineColumn::trend(Category::posts, Post::published_at).per(Interval::Week).last(12)
/// SparklineColumn::loaded("page_views", |post: &Post| post.id, analytics::daily_views)
/// ```
pub struct SparklineColumn<M, N = (), S = Loaded> {
    spec: SparklineColumnSpec,
    model: Marker<(M, N, S)>,
}

struct SparklineColumnSpec {
    column: Column,
    source: Source,
    color: Option<Color>,
    placeholder: Option<Label>,
}

enum Source {
    Trend(RelatedTrend),
    Loaded(Loader),
}

impl<M, N, S> std::fmt::Debug for SparklineColumn<M, N, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SparklineColumn").finish_non_exhaustive()
    }
}

impl<M: Send + Sync + 'static, N: 'static> SparklineColumn<M, N, Trended> {
    /// Draws the records that `relation` relates to each record per bucket of `date`, their date
    /// column: how many there are, unless [`sum`](Self::sum), [`avg`](Self::avg), [`min`](Self::min) or
    /// [`max`](Self::max) computes a column of theirs. One query reads the values of every record of the
    /// page. The column is named after both, as `posts_trend_published_at`, so a table has one trend of
    /// a relation by a date.
    #[track_caller]
    pub fn trend<R, Q, D>(relation: R, date: D) -> Self
    where
        R: Fn(&M) -> Q + Send + Sync + 'static,
        Q: RelatedRows,
        M: HasRelation<R, Related = N>,
        D: ModelColumn<N>,
        D::Value: DateTime,
    {
        let column = Column::relation(RelationSource::of::<R>(RelationValue::Trend(date.name())));
        let trend = RelatedTrend::new::<M, R, Q, N>(relation, date.name(), Moment::of::<D::Value>);
        Self::of(column, Source::Trend(trend))
    }
}

trend_setters!(SparklineColumn);

impl<M> SparklineColumn<M> {
    /// Draws the numbers that `load` reads at once for the records of a page, under `name`, which also
    /// gives the default label, as [`TextColumn::loaded`](crate::table::TextColumn::loaded) shows a
    /// value: `load` takes the keys that `key` gives the page's records and answers a map from each key
    /// to its numbers. The cell shows a placeholder until the table shows and asks for them.
    #[track_caller]
    pub fn loaded<K, F, L, Fut>(name: &'static str, key: F, load: L) -> Self
    where
        M: 'static,
        K: Eq + Hash + Clone + Send + Sync + 'static,
        F: Fn(&M) -> K + Send + Sync + 'static,
        L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<HashMap<K, Vec<f64>>>> + Send + 'static,
    {
        Self::of(Column::computed(name), Source::Loaded(keyed_loader(key, load)))
    }
}

impl<M, N, S> SparklineColumn<M, N, S> {
    fn of(column: Column, source: Source) -> Self {
        Self {
            spec: SparklineColumnSpec {
                column,
                source,
                color: None,
                placeholder: None,
            },
            model: PhantomData,
        }
    }

    /// The color of the line, `Color::Primary` unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }

    /// The text of a cell without numbers.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.placeholder = Some(placeholder.into());
        self
    }
}

column!(SparklineColumn<N, S>);

impl ColumnSpec for SparklineColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::SparklineColumn {
            column: self.column.base(),
            color: self.color,
            placeholder: self.placeholder.as_ref().map(Label::text),
            lazy: self.is_lazy(),
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn render_value(&self, value: &mut Value) {
        write_points(value);
    }

    fn is_lazy(&self) -> bool {
        matches!(self.source, Source::Loaded(_))
    }

    fn load(&self, records: &[ErasedRecord<'_>]) -> Option<BoxFuture<'static, Vec<Value>>> {
        match &self.source {
            Source::Loaded(load) => Some(load(records)),
            Source::Trend(_) => None,
        }
    }

    fn trend(&self) -> Option<&RelatedTrend> {
        match &self.source {
            Source::Trend(trend) => Some(trend),
            Source::Loaded(_) => None,
        }
    }
}

impl<M: 'static, N: 'static, S: 'static> TableColumn<M> for SparklineColumn<M, N, S> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}
