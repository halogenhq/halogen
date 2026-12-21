//! The samples of docs/forms/date-time-picker.md.

pub mod date_range_picker;
pub mod time_picker;

pub mod usage {
    //#region forms/date-time-picker/1
    use halogen::form::{Date, DateTimePicker, Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at)
                    .required()
                    .before_date(Date::Now),
                DateTimePicker::new(Order::shipped_at).after_or_equal(Order::placed_at),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::placed_at).date_time().sortable(),))
        }
    }
    //#endregion forms/date-time-picker/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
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

pub mod min_date {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/7
            // The shop opened on 1 March 2024; older orders came from its market stall.
            DateTimePicker::new(Order::placed_at).min_date(civil::date(2024, 3, 1)),
            //#endregion forms/date-time-picker/7
        ))
    }
}

pub mod date {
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

pub mod disabled_dates {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::civil;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/10
            // The carrier doesn't collect on public holidays.
            DateTimePicker::new(Order::shipped_at)
                .disabled_dates([civil::date(2026, 12, 25), civil::date(2027, 1, 1)]),
            //#endregion forms/date-time-picker/10
        ))
    }
}

pub mod minutes_step {
    use crate::models::Product;
    use halogen::form::{DateTimePicker, Form};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/date-time-picker/11
            // Sales start on the quarter hour, when the store's cache refreshes.
            DateTimePicker::new(Product::sale_starts_at).minutes_step(15),
            //#endregion forms/date-time-picker/11
        ))
    }
}

pub mod first_day_week {
    use crate::models::Order;
    use halogen::form::{DateTimePicker, Form};
    use laravel::time::Weekday;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/12
            DateTimePicker::new(Order::shipped_at).first_day_of_week(Weekday::Monday),
            //#endregion forms/date-time-picker/12
        ))
    }
}
