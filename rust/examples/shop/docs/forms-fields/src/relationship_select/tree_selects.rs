//! The samples of docs/forms/relationship-select.md.

pub mod pick_parent_tree {
    //#region forms/relationship-select/tree-selects-1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required().max_length(255),
                Select::tree(Category::parent_id, Category::name, Category::parent_id)
                    .label("Parent")
                    .ignore_record(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::new(Category::slug),
            ))
        }
    }
    //#endregion forms/relationship-select/tree-selects-1
}

pub mod pick_related_record_tree {
    //#region forms/relationship-select/tree-selects-2
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                Select::tree(Product::category_id, Category::name, Category::parent_id)
                    .label("Category")
                    .required(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextColumn::new(Product::sku).label("SKU"),
            ))
        }
    }
    //#endregion forms/relationship-select/tree-selects-2
}

pub mod know_tree_shows {
    use crate::models::{Category, Product, ProductPolicy};
    use halogen::form::{Form, Select};
    use halogen::table::{Table, TextColumn};
    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                //#region forms/relationship-select/tree-selects-3
                Select::tree(Product::category_id, Category::name, Category::parent_id)
                    .label("Category")
                    .expanded()
                    .required(),
                //#endregion forms/relationship-select/tree-selects-3
            ))
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
}
