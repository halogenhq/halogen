use std::marker::PhantomData;

use crate::form::field::is_option;
use crate::form::{Field, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A choice among options, bound to any column.
pub struct Select<M> {
    pub(super) field: Field,
    pub(super) relationship: Option<&'static str>,
    pub(super) model: PhantomData<fn() -> M>,
}

impl<M> Select<M> {
    pub fn make<C: ModelColumn<M>>(column: C) -> Self {
        Self {
            field: Field::new(column.name(), is_option::<C::Value>()),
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
