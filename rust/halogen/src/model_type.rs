use std::any::TypeId;

use crate::boot::short_name;

/// A model's type, with the name that the panel's problems call it.
#[derive(Debug, Clone, Copy)]
pub struct ModelType {
    id: TypeId,
    name: &'static str,
}

impl ModelType {
    /// The type of the model `M`.
    pub fn of<M: 'static>() -> Self {
        Self {
            id: TypeId::of::<M>(),
            name: short_name::<M>(),
        }
    }

    pub(crate) fn name(self) -> &'static str {
        self.name
    }
}

impl From<ModelType> for TypeId {
    fn from(model: ModelType) -> Self {
        model.id
    }
}

impl PartialEq<TypeId> for ModelType {
    fn eq(&self, model: &TypeId) -> bool {
        self.id == *model
    }
}
