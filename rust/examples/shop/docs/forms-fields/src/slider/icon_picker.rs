//! The samples of docs/forms/icon-picker.md.

pub mod usage {
    use crate::models::Category;
    use halogen::form::{Form, IconPicker};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/icon-picker/1
            IconPicker::new(Category::icon)
                .helper_text("The shelf's icon in the store's menu."),
            //#endregion forms/icon-picker/1
        ])
    }
}

pub mod only {
    use crate::models::Category;
    use halogen::Icon;
    use halogen::form::{Form, IconPicker};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/icon-picker/only
            IconPicker::new(Category::icon).only([
                Icon::Headphones,
                Icon::Speaker,
                Icon::Watch,
                Icon::Camera,
            ]),
            //#endregion forms/icon-picker/only
        ])
    }
}

pub mod default {
    use crate::models::Category;
    use halogen::Icon;
    use halogen::form::{Form, IconPicker};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/icon-picker/default
            IconPicker::new(Category::icon).default(Icon::Package),
            //#endregion forms/icon-picker/default
        ])
    }
}
