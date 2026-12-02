//! Relation-typed builders without a database driver: what `crates/halogen` would add for D21.
//!
//! `halogen` can't name `laravel::model::Relation`, because `laravel::model` only exists with the
//! `database` feature. [`HasRelation`] is the bridge, the same way [`ModelColumn`] bridges
//! `laravel::model::Column`: the host implements both for a model with one [`columns!`] line, and
//! builders read the related model from it. This crate doesn't even depend on `laravel-rust`.
//!
//! [`ModelColumn`], [`Searchable`] and [`columns!`] copy `crates/halogen/src/model_column.rs`, so
//! that the compile-fail snapshots only point into this workspace. `ModelColumn` adds the
//! `on_unimplemented` message that `halogen` should adopt with D21.

use std::any::TypeId;
use std::marker::PhantomData;

/// A typed column of the model `M`, such as `Post::title`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of `{M}`",
    label = "expected a column of `{M}`",
    note = "a relationship's title is a column of its related model, as in `SelectFilter::relationship(Post::user, User::name)`"
)]
pub trait ModelColumn<M> {
    type Value;

    fn name(&self) -> &'static str;
}

/// A column type that a search can look in.
pub trait Searchable {}

impl Searchable for String {}
impl Searchable for Option<String> {}

/// A relation of the model `Self`, such as `Post::comments` for `Post`, where `R` is the type of
/// the relation method.
///
/// The bridge is implemented on the model rather than on the relation, because the orphan rule
/// rejects `impl<R: Relation<Post>> HasRelation<Post> for R` in the host (E0210): the uncovered `R`
/// would come before the local `Post`.
///
/// Builders also bound `R: Fn(&M) -> Q`, which only needs `std`. `Table::filters` and
/// `Table::columns` take `impl Trait` arguments, so the table's `M` isn't known yet when a builder's
/// call is checked. The `Fn` bound infers `M` from the relation method's signature, so that
/// `Related` is known before the title column is checked against it. Without it, a title of the
/// wrong model inferred `Related` from the title and failed with an E0271 over the whole call.
pub trait HasRelation<R> {
    /// The related model: `<R as laravel::model::Relation<Self>>::Related`.
    type Related: 'static;
}

/// Binds the typed columns and the relations of one or more models to Halogen's builders. The
/// relation impl is the one line that D21 adds to `halogen::columns!`.
#[macro_export]
macro_rules! columns {
    ($($model:ty),+ $(,)?) => {
        $(
            impl<T: 'static> $crate::ModelColumn<$model> for ::laravel::model::Column<$model, T> {
                type Value = T;

                fn name(&self) -> &'static str {
                    ::laravel::model::Column::name(self)
                }
            }

            impl<R: ::laravel::model::Relation<$model>> $crate::HasRelation<R> for $model {
                type Related = <R as ::laravel::model::Relation<$model>>::Related;
            }
        )+
    };
}

/// A relation as a builder keeps it. `method` identifies the relation method, whose name only its
/// path spells, and `related` is the related model, by which the panel finds the related resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelationId {
    pub method: TypeId,
    pub related: TypeId,
}

impl RelationId {
    fn of<M: HasRelation<R>, R: 'static>() -> Self {
        Self {
            method: TypeId::of::<R>(),
            related: TypeId::of::<M::Related>(),
        }
    }
}

/// The name of a relation, such as `comments`. No public laravel-rust item gives it, so
/// `#[halogen::resource]` reads it from the path it already parses, `Post::comments`, and emits one
/// `RelationName` per relation that the resource's builders take.
#[derive(Clone, Copy, Debug)]
pub struct RelationName {
    method: TypeId,
    name: &'static str,
}

impl RelationName {
    pub fn new<R: 'static>(_relation: R, name: &'static str) -> Self {
        Self {
            method: TypeId::of::<R>(),
            name,
        }
    }

    /// The name of `relation` among `names`. None when the relation wasn't written as a path in the
    /// resource, which the panel reports at boot, as it does for a column that isn't a path.
    pub fn find(names: &[Self], relation: RelationId) -> Option<&'static str> {
        names
            .iter()
            .find(|name| name.method == relation.method)
            .map(|name| name.name)
    }
}

/// A table's columns and filters.
pub struct Table<M> {
    pub columns: Vec<TextColumn<M>>,
    pub filters: Vec<SelectFilter<M>>,
}

impl<M> Table<M> {
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            filters: Vec::new(),
        }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TextColumn<M>>) -> Self {
        self.columns.extend(columns);
        self
    }

    pub fn filters(mut self, filters: impl IntoIterator<Item = SelectFilter<M>>) -> Self {
        self.filters.extend(filters);
        self
    }
}

impl<M> Default for Table<M> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct TextColumn<M> {
    source: Source,
    model: PhantomData<fn() -> M>,
}

enum Source {
    Column(&'static str),
    Count(RelationId),
}

impl<M> TextColumn<M> {
    pub fn new<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            source: Source::Column(column.name()),
            model: PhantomData,
        }
    }

    /// The number of related records, as in `TextColumn::count(Post::comments)`.
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self {
            source: Source::Count(RelationId::of::<M, R>()),
            model: PhantomData,
        }
    }

    pub fn relation(&self) -> Option<RelationId> {
        match self.source {
            Source::Column(_) => None,
            Source::Count(relation) => Some(relation),
        }
    }

    /// The record attribute that the column shows: its column, or `<relation>_count`, the key that
    /// laravel-rust's `with_count` serializes.
    pub fn attribute(&self, names: &[RelationName]) -> Option<String> {
        match self.source {
            Source::Column(name) => Some(name.to_owned()),
            Source::Count(relation) => RelationName::find(names, relation).map(|name| format!("{name}_count")),
        }
    }
}

/// A filter on the related record of a relation.
pub struct SelectFilter<M> {
    pub relation: RelationId,
    pub title: &'static str,
    model: PhantomData<fn() -> M>,
}

impl<M> SelectFilter<M> {
    /// Filters on the related record of `relation`, whose options `title` labels, as in
    /// `SelectFilter::relationship(Post::user, User::name)`. `title` must be a text column of the
    /// related model.
    pub fn relationship<R, Q, T>(_relation: R, title: T) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: ModelColumn<<M as HasRelation<R>>::Related>,
        T::Value: Searchable,
    {
        Self {
            relation: RelationId::of::<M, R>(),
            title: title.name(),
            model: PhantomData,
        }
    }
}

/// The related records of a relation of `M`, listed on `M`'s edit page. `N` is the related model,
/// so the manager's own columns are bound to it.
pub struct RelationManager<M, N> {
    pub relation: RelationId,
    pub columns: Vec<TextColumn<N>>,
    model: PhantomData<fn() -> M>,
}

impl<M, N> RelationManager<M, N> {
    pub fn new<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
    {
        Self {
            relation: RelationId::of::<M, R>(),
            columns: Vec::new(),
            model: PhantomData,
        }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TextColumn<N>>) -> Self {
        self.columns.extend(columns);
        self
    }
}

/// The relation managers of a resource, whose related models differ.
pub struct Relations<M> {
    pub managers: Vec<RelationId>,
    model: PhantomData<fn() -> M>,
}

impl<M> Relations<M> {
    pub fn new() -> Self {
        Self {
            managers: Vec::new(),
            model: PhantomData,
        }
    }

    pub fn manager<N>(mut self, manager: RelationManager<M, N>) -> Self {
        self.managers.push(manager.relation);
        self
    }
}

impl<M> Default for Relations<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// The resources of a panel, by model.
pub struct Panel {
    resources: Vec<(TypeId, &'static str)>,
}

impl Panel {
    pub fn new(resources: impl IntoIterator<Item = (TypeId, &'static str)>) -> Self {
        Self {
            resources: resources.into_iter().collect(),
        }
    }

    /// The slug of the resource of the relation's related model: found by the model, not by a
    /// foreign key column.
    pub fn related_resource(&self, relation: RelationId) -> Option<&'static str> {
        self.resources
            .iter()
            .find(|(model, _)| *model == relation.related)
            .map(|(_, slug)| *slug)
    }
}
