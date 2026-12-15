//! The samples of docs/rust/resources/scoping.md.

pub mod narrow_base_query {
    //#region resources/scoping/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        /// Archived products are the admins' to see: to the staff they don't exist.
        fn query(
            query: Builder<Product>,
            user: Option<&User>,
            _: &(),
        ) -> Builder<Product> {
            let Some(user) = user else {
                return halogen::reaches_nothing(query);
            };
            query.when(!user.is_admin(), |query| {
                query.filter(Product::status.ne(ProductStatus::Archived))
            })
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/scoping/1
}

pub mod reuse_scope_own_code {
    //#region resources/scoping/2
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};

    /// The products the user sees that are running out.
    pub async fn running_out(user: &User) -> laravel::Result<u64> {
        ProductResource::scoped_query(user)?
            .filter(Product::stock.lt(10))
            .count()
            .await
    }
    //#endregion resources/scoping/2
}
