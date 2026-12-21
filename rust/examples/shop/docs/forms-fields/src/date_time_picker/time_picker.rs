//! The samples of docs/forms/date-time-picker.md.

pub mod usage {
    //#region forms/date-time-picker/time-picker-1
    use halogen::form::{DateTimePicker, Form, Select, TextInput, TimePicker};
    use halogen::table::{Table, TextColumn};
    use laravel::time::civil;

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
                DateTimePicker::new(Order::placed_at).required(),
                // Couriers deliver from 8 am to 8 pm, on the half hour.
                TimePicker::new(Order::deliver_after)
                    .min_time(civil::time(8, 0, 0, 0))
                    .max_time(civil::time(20, 0, 0, 0))
                    .minutes_step(30)
                    .helper_text("When the customer is home to take the parcel."),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/date-time-picker/time-picker-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod default {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    use laravel::time::civil;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/time-picker-3
            TimePicker::new(Order::deliver_after).default(civil::time(17, 0, 0, 0)),
            //#endregion forms/date-time-picker/time-picker-3
        ))
    }
}

pub mod without_seconds {
    //#region forms/date-time-picker/time-picker-4
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TimePicker::new(Order::deliver_after).without_seconds(),))
    }
    //#endregion forms/date-time-picker/time-picker-4
}

pub mod seconds {
    //#region forms/date-time-picker/time-picker-5
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TimePicker::new(Order::deliver_after).seconds(),))
    }
    //#endregion forms/date-time-picker/time-picker-5
}

pub mod minutes_step {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/date-time-picker/time-picker-6
            TimePicker::new(Order::deliver_after).minutes_step(15),
            //#endregion forms/date-time-picker/time-picker-6
        ))
    }
}

pub mod native {
    //#region forms/date-time-picker/time-picker-7
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TimePicker::new(Order::deliver_after)
            .without_seconds()
            .native(),))
    }
    //#endregion forms/date-time-picker/time-picker-7
}
