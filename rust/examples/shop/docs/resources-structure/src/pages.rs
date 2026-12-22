//! The samples of docs/resources/listing-records.md.

pub mod declare_modal_editing {
    //#region resources/pages/simple-resources-1
    use halogen::Icon;
    use halogen::form::{Derive, Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        navigation_icon = Icon::FolderTree,
        navigation_group = Department::Catalog,
        navigation_sort = 2,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required().max_length(255),
                TextInput::new(Category::slug)
                    .derive_from(Category::name, Derive::Slug)
                    .required()
                    .max_length(255)
                    .unique(),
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
    //#endregion resources/pages/simple-resources-1

    pub fn form(form: halogen::form::Form<Category>) -> halogen::form::Form<Category> {
        <CategoryResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod use_slide_over {
    //#region resources/pages/simple-resources-2
    use halogen::Width;
    use halogen::action::{Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }
        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add_with::<EditAction>(|edit| {
                    edit.slide_over().modal_width(Width::Large)
                })
                .add::<DeleteAction>()
        }
    }
    //#endregion resources/pages/simple-resources-2
}

pub mod control_repeated_creation {
    use crate::models::{Category, CategoryPolicy};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    #[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }
        //#region resources/pages/simple-resources-3
        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns((TextColumn::new(Category::name).searchable(),))
                .without_create_another()
        }
        //#endregion resources/pages/simple-resources-3
    }
}
