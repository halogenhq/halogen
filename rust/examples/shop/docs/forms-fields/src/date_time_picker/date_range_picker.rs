//! The samples of docs/forms/date-range-picker.md.

pub mod usage {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-1
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at),
            //#endregion forms/date-time-picker/date-range-picker-1
        ))
    }
}

pub mod label {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-3
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .label("Sale window"),
            //#endregion forms/date-time-picker/date-range-picker-3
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

pub mod required {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-5
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .required(),
            //#endregion forms/date-time-picker/date-range-picker-5
        ))
    }
}

pub mod without_time {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-6
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .without_time(),
            //#endregion forms/date-time-picker/date-range-picker-6
        ))
    }
}

pub mod without_seconds {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-7
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .without_seconds(),
            //#endregion forms/date-time-picker/date-range-picker-7
        ))
    }
}

pub mod seconds {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-8
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .seconds(),
            //#endregion forms/date-time-picker/date-range-picker-8
        ))
    }
}

pub mod timezone {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-9
            // Black Friday runs on New York time, wherever your team works.
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .timezone("America/New_York"),
            //#endregion forms/date-time-picker/date-range-picker-9
        ))
    }
}

pub mod limits {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    use laravel::time::civil;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-limits
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .min_date(civil::date(2026, 11, 1))
                .max_date(civil::date(2026, 11, 30))
                .disabled_dates([civil::date(2026, 11, 26)]),
            //#endregion forms/date-time-picker/date-range-picker-limits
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

pub mod minutes_step {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-minutes-step
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .minutes_step(15),
            //#endregion forms/date-time-picker/date-range-picker-minutes-step
        ))
    }
}

pub mod seconds_step {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-11
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .hours_step(6)
                .seconds_step(15),
            //#endregion forms/date-time-picker/date-range-picker-11
        ))
    }
}

pub mod calendar {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form};
    use laravel::time::{Weekday, civil};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-calendar
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .first_day_of_week(Weekday::Monday)
                .default_focused_date(civil::date(2027, 2, 14)),
            //#endregion forms/date-time-picker/date-range-picker-calendar
        ))
    }
}

pub mod visible {
    use crate::models::Product;
    use halogen::form::{DateRangePicker, Form, TextInput, field};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/date-range-picker-12
            TextInput::new(Product::sale_price).prefix("$"),
            DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                .visible_when(field(Product::sale_price).filled()),
            //#endregion forms/date-time-picker/date-range-picker-12
        ))
    }
}
