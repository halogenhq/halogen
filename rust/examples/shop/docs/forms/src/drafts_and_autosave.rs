//! The samples of docs/forms/drafts-and-autosave.md.

pub mod save_anywhere_long_form {
    //#region forms/drafts-and-autosave/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name,
        without_sticky_form_actions
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required().max_length(255),
                TextInput::new(Category::slug)
                    .required()
                    .max_length(255)
                    .unique(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name).searchable(),))
        }
    }
    //#endregion forms/drafts-and-autosave/1
}

pub mod leave_unsaved_changes_without_asking {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region forms/drafts-and-autosave/2
            .without_unsaved_changes_alerts()
        //#endregion forms/drafts-and-autosave/2
    }
}

pub mod autosave_edit_page {
    //#region forms/drafts-and-autosave/3
    use std::time::Duration;

    use halogen::form::{Form, RichEditor, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name,
        autosave = Duration::from_secs(5)
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                RichEditor::new(Product::description),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/drafts-and-autosave/3
}
