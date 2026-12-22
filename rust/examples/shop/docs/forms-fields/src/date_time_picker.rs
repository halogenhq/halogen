//! The samples of docs/forms/date-time-picker.md.

pub mod date_range_picker;
pub mod time_picker;

pub mod usage {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/1
            DateTimePicker::new(Order::shipped_at),
            //#endregion forms/date-time-picker/1
        ))
    }
}

pub mod datepicker {
    use crate::models::Customer;
    use halogen::form::{DatePicker, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/date-time-picker/3
            DatePicker::new(Customer::birthday)
                .helper_text("The shop sends a coupon on the day."),
            //#endregion forms/date-time-picker/3
        ))
    }
}

pub mod without_time {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/without-time
            DateTimePicker::new(Product::sale_starts_at).without_time(),
            //#endregion forms/date-time-picker/without-time
        ))
    }
}

pub mod timezone {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/6
            // The warehouse hands parcels to the carrier on Chicago time.
            DateTimePicker::new(Order::shipped_at).timezone("America/Chicago"),
            //#endregion forms/date-time-picker/6
        ))
    }
}

pub mod wall_time {
    //#region forms/date-time-picker/wall-time
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct PickupInput {
        collect_at: civil::DateTime,
    }

    pub fn form(form: Form<PickupInput>) -> Form<PickupInput> {
        form.components((DateTimePicker::new(PickupInput::collect_at).required(),))
    }
    //#endregion forms/date-time-picker/wall-time
}

pub mod without_seconds {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/without-seconds
            DateTimePicker::new(Order::shipped_at).without_seconds(),
            //#endregion forms/date-time-picker/without-seconds
        ))
    }
}

pub mod seconds {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/seconds
            DateTimePicker::new(Order::shipped_at).seconds(),
            //#endregion forms/date-time-picker/seconds
        ))
    }
}

pub mod dates_between {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/7
            DateTimePicker::new(Product::sale_starts_at)
                .min_date(civil::date(2026, 11, 1))
                .max_date(civil::date(2026, 11, 30)),
            //#endregion forms/date-time-picker/7
        ))
    }
}

pub mod disabled_dates {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/10
            // The carrier doesn't collect on public holidays.
            DateTimePicker::new(Order::shipped_at)
                .disabled_dates([civil::date(2026, 12, 25), civil::date(2027, 1, 1)]),
            //#endregion forms/date-time-picker/10
        ))
    }
}

pub mod after_date {
    use crate::models::Product;
    use halogen::form::{Date, DateTimePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/8
            DateTimePicker::new(Product::sale_starts_at).after_date(Date::Now),
            //#endregion forms/date-time-picker/8
        ))
    }
}

pub mod before_date {
    use crate::models::Order;
    use halogen::form::{Date, DateTimePicker, Form};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/before-date
            DateTimePicker::new(Order::placed_at).before_date(Date::Now),
            //#endregion forms/date-time-picker/before-date
        ))
    }
}

pub mod equal {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/9
            DateTimePicker::new(Product::sale_starts_at),
            DateTimePicker::new(Product::sale_ends_at)
                .after_or_equal(Product::sale_starts_at),
            //#endregion forms/date-time-picker/9
        ))
    }
}

pub mod before {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/before
            DateTimePicker::new(Product::sale_starts_at).before(Product::sale_ends_at),
            DateTimePicker::new(Product::sale_ends_at),
            //#endregion forms/date-time-picker/before
        ))
    }
}

pub mod minutes_step {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/11
            DateTimePicker::new(Product::sale_starts_at).minutes_step(15),
            //#endregion forms/date-time-picker/11
        ))
    }
}

pub mod hours_step {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/hours-step
            DateTimePicker::new(Order::shipped_at)
                .hours_step(2)
                .minutes_step(30),
            //#endregion forms/date-time-picker/hours-step
        ))
    }
}

pub mod seconds_step {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/seconds-step
            DateTimePicker::new(Order::shipped_at).seconds_step(15),
            //#endregion forms/date-time-picker/seconds-step
        ))
    }
}

pub mod first_day_week {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::Weekday;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/12
            DateTimePicker::new(Order::shipped_at).first_day_of_week(Weekday::Monday),
            //#endregion forms/date-time-picker/12
        ))
    }
}

pub mod focused_date {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/focused-date
            DateTimePicker::new(Product::sale_starts_at)
                .default_focused_date(civil::date(2026, 11, 27)),
            //#endregion forms/date-time-picker/focused-date
        ))
    }
}

pub mod without_closing {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/without-closing
            DateTimePicker::new(Order::shipped_at).without_closing_on_date_selection(),
            //#endregion forms/date-time-picker/without-closing
        ))
    }
}

pub mod prefix_icon {
    use crate::models::Order;
    use halogen::Icon;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/prefix-icon
            DateTimePicker::new(Order::shipped_at).prefix_icon(Icon::Truck),
            //#endregion forms/date-time-picker/prefix-icon
        ))
    }
}

pub mod suffix_icon {
    use crate::models::Order;
    use halogen::Icon;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/suffix-icon
            DateTimePicker::new(Order::shipped_at).suffix_icon(Icon::Truck),
            //#endregion forms/date-time-picker/suffix-icon
        ))
    }
}

pub mod native {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/native
            DateTimePicker::new(Order::shipped_at).native(),
            //#endregion forms/date-time-picker/native
        ))
    }
}

pub mod default {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/4
            DateTimePicker::new(Product::sale_starts_at)
                .without_time()
                .default(civil::date(2027, 11, 26)),
            //#endregion forms/date-time-picker/4
        ))
    }
}

pub mod default_2 {
    use crate::models::{Order, User};
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::Timestamp;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/5
            // A phone order is placed as the call ends.
            DateTimePicker::new(Order::placed_at)
                .default_with(|_: &User| Timestamp::now()),
            //#endregion forms/date-time-picker/5
        ))
    }
}
