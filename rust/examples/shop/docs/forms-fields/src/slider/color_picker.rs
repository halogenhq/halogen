//! The samples of docs/forms/slider.md.

pub mod usage {
    //#region forms/slider/color-picker-1
    use halogen::form::{ColorPicker, Derive, Form, TextInput};
    use halogen::table::{ColorColumn, Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    /// The palette of the store's theme, which every shelf's accent comes from.
    const PALETTE: [&str; 6] = [
        "#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#ea580c", "#db2777",
    ];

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
                TextInput::new(Category::slug)
                    .derive_from(Category::name, Derive::Slug)
                    .required()
                    .unique(),
                ColorPicker::new(Category::color)
                    .swatches(PALETTE)
                    .helper_text("The shelf's accent on the store."),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((
                TextColumn::new(Category::name).searchable(),
                ColorColumn::new(Category::color).label("Accent"),
            ))
        }
    }
    //#endregion forms/slider/color-picker-1

    pub fn form(form: halogen::form::Form<Category>) -> halogen::form::Form<Category> {
        <CategoryResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod format {
    use crate::models::Category;
    use halogen::form::{ColorFormat, ColorPicker, Form};
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            //#region forms/slider/color-picker-3
            // The store's theme mixes its accents in OKLCH.
            ColorPicker::new(Category::color).format(ColorFormat::Oklch),
            //#endregion forms/slider/color-picker-3
        ))
    }
}

pub mod swatches {
    use crate::models::Category;
    use halogen::form::{ColorPicker, Form};
    fn form(form: Form<Category>) -> Form<Category> {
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
