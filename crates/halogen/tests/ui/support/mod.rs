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

        #[allow(dead_code, non_upper_case_globals)]
        impl $model {
            $(pub const $column: support::Column<$model, $ty> = support::Column::new(stringify!($column));)*
        }

        impl<T> halogen::ModelColumn<$model> for support::Column<$model, T> {
            type Value = T;

            fn name(&self) -> &'static str {
                self.0
            }
        }
    };
}

pub(crate) use model;
