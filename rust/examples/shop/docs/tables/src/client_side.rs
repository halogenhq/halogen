//! The samples of docs/rust/tables/client-side.md.

pub mod load_records_local_queries {
    //#region tables/client-side/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns((
                    TextColumn::new(Category::name).sortable().searchable(),
                    TextColumn::count(Category::products)
                        .label("Products")
                        .sortable(),
                ))
                .client_side()
        }
    }
    //#endregion tables/client-side/1
}
