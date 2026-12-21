//! The samples of docs/forms/toggle.md.

pub mod checkbox;

pub mod usage {
    //#region forms/toggle/1
    use halogen::form::{Derive, Form, Select, TextInput, Toggle};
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
                TextInput::new(Product::slug)
                    .derive_from(Product::name, Derive::Slug)
                    .required()
                    .unique(),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                Select::tree(Product::category_id, Category::name, Category::parent_id)
                    .required(),
                Toggle::new(Product::featured)
                    .helper_text("Shown on the store's home page."),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/toggle/1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod default {
    use crate::models::Product;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/toggle/3
            Toggle::new(Product::featured).default(true),
            //#endregion forms/toggle/3
        ))
    }
}

pub mod default_2 {
    use crate::models::{Product, User};
    use halogen::form::{Form, Toggle};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/toggle/4
            // An admin's new product goes on the home page unless they say otherwise.
            Toggle::new(Product::featured).default_with(|user: &User| user.is_admin()),
            //#endregion forms/toggle/4
        ))
    }
}

pub mod off_icon {
    use crate::models::Product;
    use halogen::Icon;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/toggle/5
            Toggle::new(Product::featured)
                .on_icon(Icon::Star)
                .off_icon(Icon::StarOff),
            //#endregion forms/toggle/5
        ))
    }
}

pub mod off_color {
    use crate::models::Product;
    use halogen::Color;
    use halogen::form::{Form, Toggle};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/toggle/6
            Toggle::new(Product::featured)
                .on_color(Color::Success)
                .off_color(Color::Danger),
            //#endregion forms/toggle/6
        ))
    }
}

pub mod without_inline {
    //#region forms/toggle/7
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Toggle::new(Product::featured).without_inline(),))
    }
    //#endregion forms/toggle/7
}
