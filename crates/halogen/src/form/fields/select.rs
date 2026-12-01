use std::marker::PhantomData;

use crate::form::{Field, FormValue, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A choice among options, bound to any column that a form can write (see [`FormValue`]).
pub struct Select<M> {
    pub(super) field: Field,
    pub(super) relationship: Option<&'static str>,
    pub(super) model: PhantomData<fn() -> M>,
}

impl<M> Select<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        Self {
            field: Field::new(column.name(), <C::Value as FormValue>::NULLABLE),
            relationship: None,
            model: PhantomData,
        }
    }

    fn to_builtin(&self) -> schema::Select {
        schema::Select {
            field: self.field.base(),
            options: Default::default(),
            relationship: self.relationship.map(|title| schema::Relationship {
                title_attribute: title.into(),
            }),
        }
    }
}

field!(Select);
