//! The samples of docs/forms/date-time-picker.md.

pub mod usage {
    //#region forms/date-time-picker/date-range-picker-1
    use halogen::form::{DateRangePicker, Derive, Form, Section, Select, TextInput};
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
                Section::new("Sale").columns(2).schema((
                    TextInput::new(Product::sale_price)
                        .prefix("$")
                        .min_value(0.0),
                    DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                        .label("Runs")
                        .minutes_step(15),
                )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/date-time-picker/date-range-picker-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod label {
    //#region forms/date-time-picker/date-range-picker-3
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .label("Sale window"),))
    }
    //#endregion forms/date-time-picker/date-range-picker-3
}

pub mod helper_text {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-4
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .label("Sale")
                .helper_text("The store shows the sale price between these times."),
            //#endregion forms/date-time-picker/date-range-picker-4
        ))
    }
}

pub mod end_labels {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-end-labels
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .label("Sale")
                .start_label("Starts")
                .end_label("Ends"),
            //#endregion forms/date-time-picker/date-range-picker-end-labels
        ))
    }
}

pub mod required {
    //#region forms/date-time-picker/date-range-picker-5
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .required(),))
    }
    //#endregion forms/date-time-picker/date-range-picker-5
}

pub mod without_time {
    //#region forms/date-time-picker/date-range-picker-6
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .without_time(),))
    }
    //#endregion forms/date-time-picker/date-range-picker-6
}

pub mod without_seconds {
    //#region forms/date-time-picker/date-range-picker-7
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .without_seconds(),))
    }
    //#endregion forms/date-time-picker/date-range-picker-7
}

pub mod seconds {
    //#region forms/date-time-picker/date-range-picker-8
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .seconds(),))
    }
    //#endregion forms/date-time-picker/date-range-picker-8
}

pub mod timezone {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-9
            // Black Friday runs on New York time, wherever the admin who sets it up
            // works.
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .timezone("America/New_York"),
            //#endregion forms/date-time-picker/date-range-picker-9
        ))
    }
}

pub mod date {
    use crate::models::Product;
    use halogen::form::{Date, DateRangePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-10
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .after_date(Date::Now),
            //#endregion forms/date-time-picker/date-range-picker-10
        ))
    }
}

pub mod seconds_step {
    //#region forms/date-time-picker/date-range-picker-11
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )
        .seconds_step(15),))
    }
    //#endregion forms/date-time-picker/date-range-picker-11
}

pub mod visible {
    //#region forms/date-time-picker/date-range-picker-12
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sale_price).prefix("$"),
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .visible_when(field(Product::sale_price).filled()),
        ))
    }
    //#endregion forms/date-time-picker/date-range-picker-12
}
