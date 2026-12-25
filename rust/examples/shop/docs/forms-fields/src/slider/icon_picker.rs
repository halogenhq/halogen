//! The samples of docs/forms/icon-picker.md.

pub mod usage {
    //#region forms/icon-picker/1
    use halogen::form::{Form, IconPicker};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((IconPicker::new(Category::icon)
                .helper_text("The shelf's icon in the store's menu."),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }
    //#endregion forms/icon-picker/1
}

pub mod only {
    use crate::models::Category;
    use halogen::Icon;
    use halogen::form::{Form, IconPicker};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/icon-picker/only
            IconPicker::new(Category::icon).only([
                Icon::Headphones,
                Icon::Speaker,
                Icon::Watch,
                Icon::Camera,
            ]),
            //#endregion forms/icon-picker/only
        ))
    }
}

pub mod default {
    use crate::models::Category;
    use halogen::Icon;
    use halogen::form::{Form, IconPicker};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/icon-picker/default
            IconPicker::new(Category::icon).default(Icon::Package),
            //#endregion forms/icon-picker/default
        ))
    }
}
