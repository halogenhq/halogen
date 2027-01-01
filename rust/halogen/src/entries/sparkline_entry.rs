use std::any::TypeId;
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::relation::aggregate_key;
use super::text_entry::{Loader, key_state, keyed_loader};
use super::{EntryBase, EntryRelationSpec, EntrySpec, PrivateFiles, entry, entry_component};
use crate::model_column::{DateTime, HasRelation, Marker, ModelColumn, RelationValue};
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::{self, Color};
use crate::sparkline::{RelatedRows, RelatedTrend, Trended, trend_setters, write_points};
use crate::table::Loaded;
use crate::widgets::Moment;

/// Draws the record's numbers on its View page as a line without axes, as a
/// [`SparklineColumn`](crate::table::SparklineColumn) does.
///
/// ```ignore
/// SparklineEntry::trend(Category::posts, Post::published_at).per(Interval::Week).last(12)
/// SparklineEntry::loaded("page_views", |post: &Post| post.id, analytics::daily_views)
/// ```
pub struct SparklineEntry<M, N = (), S = Loaded> {
    spec: SparklineEntrySpec,
    model: Marker<(M, N, S)>,
}

struct SparklineEntrySpec {
    entry: EntryBase,
    source: Source,
    color: Option<Color>,
    aggregate: Option<(TypeId, RelationValue)>,
}

enum Source {
    Trend(RelatedTrend),
    Loaded(Loader),
}

impl<M, N, S> std::fmt::Debug for SparklineEntry<M, N, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SparklineEntry").finish_non_exhaustive()
    }
}

impl<M: Send + Sync + 'static, N: 'static> SparklineEntry<M, N, Trended> {
    /// Draws the records that `relation` relates to the record per bucket of `date`, their date column,
    /// as [`SparklineColumn::trend`](crate::table::SparklineColumn::trend) does. It counts the records
    /// that the related model's resource lets the user see, and draws nothing for a user who may not
    /// list them.
    #[track_caller]
    pub fn trend<R, Q, D>(relation: R, date: D) -> Self
    where
        R: Fn(&M) -> Q + Send + Sync + 'static,
        Q: RelatedRows,
        M: HasRelation<R, Related = N>,
        D: ModelColumn<N>,
        D::Value: DateTime,
    {
        let trend = RelatedTrend::new::<M, R, Q, N>(relation, date.name(), Moment::of::<D::Value>);
        let aggregate = (TypeId::of::<R>(), RelationValue::Trend(date.name()));
        Self::of(EntryBase::new(""), Source::Trend(trend), Some(aggregate))
    }
}

trend_setters!(SparklineEntry);

impl<M: 'static> SparklineEntry<M> {
    /// Draws the numbers that `load` reads for the record, under `name`, which also gives the default
    /// label, as [`TextEntry::loaded`](super::TextEntry::loaded) shows a value. One function serves this
    /// and [`SparklineColumn::loaded`](crate::table::SparklineColumn::loaded).
    #[track_caller]
    pub fn loaded<K, F, L, Fut>(name: &'static str, key: F, load: L) -> Self
    where
        K: Serialize + DeserializeOwned + Eq + Hash + Clone + Send + Sync + 'static,
        F: Fn(&M) -> K + Send + Sync + 'static,
        L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<HashMap<K, Vec<f64>>>> + Send + 'static,
    {
        let entry = EntryBase::computed(name, key_state(key));
        Self::of(entry, Source::Loaded(keyed_loader(load)), None)
    }
}

impl<M, N, S> SparklineEntry<M, N, S> {
    fn of(entry: EntryBase, source: Source, aggregate: Option<(TypeId, RelationValue)>) -> Self {
        Self {
            spec: SparklineEntrySpec {
                entry,
                source,
                color: None,
                aggregate,
            },
            model: PhantomData,
        }
    }

    /// The color of the line, `Color::Primary` unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }
}

impl EntrySpec for SparklineEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::SparklineEntry {
            entry: self.entry.to_schema(),
            color: self.color,
        }
        .into()
    }

    fn state(&self, record: &ErasedRecord<'_>, attributes: &Map<String, Value>) -> laravel::Result<Value> {
        Ok(match &self.source {
            Source::Trend(_) => record.trend(self.entry.name()),
            Source::Loaded(_) => self.entry.value(record, attributes),
        })
    }

    fn resolve<'a>(&'a self, state: &'a mut Value, _: PrivateFiles) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if let Source::Loaded(load) = &self.source {
                *state = load(state.take()).await?;
                write_points(state);
            }
            Ok(())
        })
    }

    fn bind(&mut self, relations: &[EntryRelationSpec]) {
        let Some((relation, value)) = self.aggregate else {
            return;
        };
        let Some(key) = aggregate_key(relations, relation, value) else {
            panic!(
                "an infolist can't name a sparkline entry of a relation: write its relation as a path, as in \
                 `SparklineEntry::trend(Category::posts, Post::published_at)`, in the `infolist()` of a \
                 `#[halogen::resource]`"
            );
        };
        self.entry.set_name(key);
    }

    fn trend(&self) -> Option<&RelatedTrend> {
        match &self.source {
            Source::Trend(trend) => Some(trend),
            Source::Loaded(_) => None,
        }
    }
}

entry!([N, S] SparklineEntry<M, N, S>);
entry_component!([N, S] SparklineEntry<M, N, S>);
