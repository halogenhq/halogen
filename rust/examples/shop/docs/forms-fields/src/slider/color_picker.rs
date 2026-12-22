//! The samples of docs/forms/color-picker.md.

pub mod usage {
    use crate::models::Category;
    use halogen::form::{ColorPicker, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-1
            ColorPicker::new(Category::color),
            //#endregion forms/slider/color-picker-1
        ))
    }
}

pub mod format {
    use crate::models::Category;
    use halogen::form::{ColorFormat, ColorPicker, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-3
            ColorPicker::new(Category::color).format(ColorFormat::Oklch),
            //#endregion forms/slider/color-picker-3
        ))
    }
}

pub mod alpha {
    use crate::models::Category;
    use halogen::form::{ColorPicker, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-alpha
            ColorPicker::new(Category::color).alpha(),
            //#endregion forms/slider/color-picker-alpha
        ))
    }
}

pub mod swatches {
    use crate::models::Category;
    use halogen::form::{ColorPicker, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-4
            ColorPicker::new(Category::color).swatches(["#1d4ed8", "#16a34a", "#ea580c"]),
            //#endregion forms/slider/color-picker-4
        ))
    }
}

pub mod default {
    use crate::models::Category;
    use halogen::form::{ColorPicker, Form};
    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-5
            ColorPicker::new(Category::color).default("#1d4ed8"),
            //#endregion forms/slider/color-picker-5
        ))
    }
}
