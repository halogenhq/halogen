//! The relations whose field always holds a record, such as `BelongsTo<Post>`. The framework fails to load one that
//! finds none, so a load that leaves records out asks first which records it finds one for.

use laravel::model::{BelongsTo, HasOne, HasOneThrough, IntoCount, IntoEager, Model, ModelList, MorphOne};

/// Whether `load_exists` or `with_exists` found a record for the relation.
pub type FindsRecord<M> = Box<dyn Fn(&M) -> bool + Send + Sync>;

/// The field of the type `F` that holds a relation of a record, which the macro asks with the traits below in scope.
#[derive(Debug)]
pub struct RelationField<M, F>(pub fn(&M) -> &F);

/// Of a relation to one record that must be there.
pub trait RequiresRecord<M> {
    /// Tells whether the relation found its record.
    fn finds(&self) -> Option<FindsRecord<M>>;
}

macro_rules! requires_record {
    ($($relation:ident),+) => {
        $(
            impl<M: 'static, N: Model> RequiresRecord<M> for &RelationField<M, $relation<N>> {
                fn finds(&self) -> Option<FindsRecord<M>> {
                    let field = self.0;
                    Some(Box::new(move |record| field(record).exists()))
                }
            }
        )+
    };
}

requires_record!(BelongsTo, HasOne, HasOneThrough, MorphOne);

/// Of any other.
pub trait RequiresNoRecord<M> {
    /// `None`.
    fn finds(&self) -> Option<FindsRecord<M>> {
        None
    }
}

impl<M, F> RequiresNoRecord<M> for RelationField<M, F> {}

/// Loads `relation`, limited to the records in reach, into `models`. `finds` is its field's, and `forget` empties the
/// field of a record whose related one is out of reach, which the query of the records may have loaded.
///
/// # Errors
///
/// Fails when a query does.
pub async fn load_related<M: Model, R: IntoEager<M> + IntoCount<M>>(
    models: &mut [M],
    finds: Option<FindsRecord<M>>,
    forget: fn(&mut M),
    relation: impl Fn() -> R,
) -> laravel::Result<()> {
    let Some(finds) = finds else {
        return models.load(relation()).await;
    };
    models.load_exists(relation()).await?;
    load_found(models, &*finds, relation()).await?;
    for model in models.iter_mut().filter(|model| !finds(model)) {
        forget(model);
    }
    Ok(())
}

// Loads `relation` into those of `models` that it finds a record for, in one query, and keeps their order.
pub(super) async fn load_found<M: Model>(
    models: &mut [M],
    finds: &(dyn Fn(&M) -> bool + Send + Sync),
    relation: impl IntoEager<M>,
) -> laravel::Result<()> {
    let found: Vec<usize> = (0..models.len()).filter(|&index| finds(&models[index])).collect();
    for (front, &index) in found.iter().enumerate() {
        models.swap(front, index);
    }
    let loaded = models[..found.len()].load(relation).await;
    for (front, &index) in found.iter().enumerate().rev() {
        models.swap(front, index);
    }
    loaded
}
