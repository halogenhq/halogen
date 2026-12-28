//! A plugin's resource over a model that the host names, which has no `save_record`: a type parameter has no setter
//! for each column, so the error asks for the hook that writes through the plugin's trait.

#[path = "support/mod.rs"]
mod support;

use halogen::form::{Form, FormData, TextInput};
use halogen::table::Table;
use laravel::auth::Authenticatable;
use laravel::db::Builder;
use laravel::model::{Column, Model};
use laravel::routing::RouteModel;
use serde::Serialize;

pub trait LabelUser: Authenticatable + Serialize {}

pub trait LabelModel: Model<Key = i64> + RouteModel<Key = i64> + Serialize {
    const NAME: Column<Self, String>;

    fn query() -> Builder<Self>;

    fn create_label(name: String) -> impl Future<Output = laravel::Result<Self>> + Send;
}

pub struct LabelPolicy;

impl LabelPolicy {
    pub fn view_any<U: LabelUser>(_user: &U) -> bool {
        true
    }
}

#[halogen::resource(model = L, policy = LabelPolicy)]
impl<U: LabelUser, L: LabelModel> halogen::ResourceHooks for LabelResource<U, L> {
    fn form(form: Form<L>) -> Form<L> {
        form.components((TextInput::new(L::NAME),))
    }

    fn table(table: Table<L>) -> Table<L> {
        table
    }

    async fn create_record(data: FormData<L>, _input: &(), _user: &U) -> laravel::Result<L> {
        L::create_label(data.get(L::NAME).unwrap_or_default()).await
    }
}

fn main() {}
