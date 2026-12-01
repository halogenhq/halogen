use std::marker::PhantomData;

use super::select::Select;
use crate::form::{Field, FormValue};
use crate::model_column::ModelColumn;

impl<M> Select<M> {
    /// A select over the records of a related model: `key` is this model's foreign key column, and
    /// `title` the related model's column that labels each option. `#[halogen::resource]` checks
    /// that the chosen record exists, so write `title` as `User::name`.
    pub fn relationship<R, K, T>(key: K, title: T) -> Self
    where
        K: ModelColumn<M>,
        K::Value: FormValue,
        T: ModelColumn<R>,
    {
        Self {
            field: Field::new(key.name(), <K::Value as FormValue>::NULLABLE),
            relationship: Some(title.name()),
            model: PhantomData,
        }
    }
}
