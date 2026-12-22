//! The samples of docs/forms/slider.md.

pub mod usage {
    //#region forms/slider/icon-picker-1
    use halogen::form::{Form, IconPicker, TextInput};
    use halogen::table::{IconColumn, Table, TextColumn};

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
                TextInput::new(Category::slug).required().unique(),
                IconPicker::new(Category::icon)
                    .helper_text("The shelf's icon in the store's menu."),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((
                IconColumn::new(Category::icon),
                TextColumn::new(Category::name).searchable(),
            ))
        }
    }
    //#endregion forms/slider/icon-picker-1

    pub fn form(form: halogen::form::Form<Category>) -> halogen::form::Form<Category> {
        <CategoryResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod only {
    use crate::models::Category;
    use halogen::Icon;
    use halogen::form::{Form, IconPicker};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/icon-picker-2
            IconPicker::new(Category::icon).only([
                Icon::Headphones,
                Icon::Speaker,
                Icon::Watch,
                Icon::Camera,
            ]),
            //#endregion forms/slider/icon-picker-2
        ))
    }
}
