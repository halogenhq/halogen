use std::marker::PhantomData;

use super::select::Select;
use crate::form::Field;
use crate::model_column::ModelColumn;

impl<M> Select<M> {
    /// A select over the records of a related model: `key` is this model's foreign key column, and
    /// `title` the related model's column that labels each option.
    pub fn relationship<R, K, T>(key: K, title: T) -> Self
    where
        K: ModelColumn<M>,
        T: ModelColumn<R>,
    {
        Self {
            field: Field::new(key.name()),
            relationship: Some(title.name()),
            model: PhantomData,
        }
    }
}
