use app::*;
//#region upgrade/0-4/hooks-before
use halogen::form::{Form, FormData, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    pub fn query(query: Builder<Product>, user: &User) -> Builder<Product> {
        query.when(!user.is_admin(), |query| {
            query.filter(Product::status.ne(ProductStatus::Archived))
        })
    }

    fn mutate_before_save(
        data: &mut FormData<Product>,
        _product: &Product,
        _user: &User,
    ) -> laravel::Result<()> {
        if data.get(Product::status) == Some(ProductStatus::Archived) {
            data.insert(Product::featured, false);
        }
        Ok(())
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Select::new(Product::status).enum_options(),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
//#endregion upgrade/0-4/hooks-before

fn main() {}
