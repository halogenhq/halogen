//! The samples of docs/tables/tree.md.

pub mod show_records_under_their_parents {
    //#region tables/tree/1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required(),
                Select::tree(Category::parent_id, Category::name, Category::parent_id)
                    .label("Parent")
                    .ignore_record(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns([TextColumn::new(Category::name)])
                .without_pagination()
                .default_sort(Category::position, SortDirection::Asc)
                .tree(Category::parent_id)
        }
    }
    //#endregion tables/tree/1
}

pub mod move_records {
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required(),
                Select::tree(Category::parent_id, Category::name, Category::parent_id)
                    .label("Parent")
                    .ignore_record(),
            ))
        }

        //#region tables/tree/reorder
        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns([TextColumn::new(Category::name)])
                .without_pagination()
                .default_sort(Category::position, SortDirection::Asc)
                .tree(Category::parent_id)
                .reorderable(Category::position)
        }
        //#endregion tables/tree/reorder
    }
}

pub mod limit_the_levels {
    //#region tables/tree/max-depth
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::Category;

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns([TextColumn::new(Category::name)])
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .tree(Category::parent_id)
            .max_depth(2)
            .reorderable(Category::position)
    }
    //#endregion tables/tree/max-depth
}
