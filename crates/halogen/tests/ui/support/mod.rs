//! A stand-in for `#[model]` and `halogen::columns!`: `halogen` builds without a database driver,
//! so its tests can't declare real models. The column constants have the same shape as
//! `laravel::model::Column<M, T>`.

use std::marker::PhantomData;

pub struct Column<M, T>(pub &'static str, PhantomData<fn() -> (M, T)>);

impl<M, T> Column<M, T> {
    pub const fn new(name: &'static str) -> Self {
        Self(name, PhantomData)
    }
}

macro_rules! model {
    ($model:ident { $($column:ident: $ty:ty),* $(,)? }) => {
        pub struct $model;

        #[expect(non_upper_case_globals, reason = "a column's constant is named after its field")]
        impl $model {
            $(pub const $column: support::Column<$model, $ty> = support::Column::new(stringify!($column));)*
        }

        impl<T> halogen::ModelColumn<$model> for support::Column<$model, T> {
            type Value = T;

            fn name(&self) -> &'static str {
                self.0
            }
        }

        /// A query of the model, as the conditions that narrow it.
        impl halogen::macro_support::HasQuery for $model {
            type Query = Vec<&'static str>;
        }

        /// The models under test are keyed by an `i64`.
        impl halogen::macro_support::HasKey for $model {
            type Key = i64;

            const KEY_COLUMN: &'static str = "id";
        }
    };
}

pub(crate) use model;
