//! The samples of docs/forms/date-time-picker.md.

pub mod usage {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-1
            TimePicker::new(Order::deliver_after)
                .helper_text("When the customer is home to take the parcel."),
            //#endregion forms/date-time-picker/time-picker-1
        ])
    }
}

pub mod without_seconds {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-4
            TimePicker::new(Order::deliver_after).without_seconds(),
            //#endregion forms/date-time-picker/time-picker-4
        ])
    }
}

pub mod seconds {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-5
            TimePicker::new(Order::deliver_after).seconds(),
            //#endregion forms/date-time-picker/time-picker-5
        ])
    }
}

pub mod minutes_step {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-6
            TimePicker::new(Order::deliver_after).minutes_step(15),
            //#endregion forms/date-time-picker/time-picker-6
        ])
    }
}

pub mod bounds {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    use laravel::time::civil;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-bounds
            // Couriers deliver from 8 am to 8 pm.
            TimePicker::new(Order::deliver_after)
                .min_time(civil::time(8, 0, 0, 0))
                .max_time(civil::time(20, 0, 0, 0))
                .minutes_step(30),
            //#endregion forms/date-time-picker/time-picker-bounds
        ])
    }
}

pub mod native {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-7
            TimePicker::new(Order::deliver_after)
                .without_seconds()
                .native(),
            //#endregion forms/date-time-picker/time-picker-7
        ])
    }
}

pub mod default {
    use crate::models::Order;
    use halogen::form::{Form, TimePicker};
    use laravel::time::civil;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/date-time-picker/time-picker-3
            TimePicker::new(Order::deliver_after).default(civil::time(17, 0, 0, 0)),
            //#endregion forms/date-time-picker/time-picker-3
        ])
    }
}
