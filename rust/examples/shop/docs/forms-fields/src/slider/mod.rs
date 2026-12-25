//! The samples of docs/forms/slider.md.

pub mod color_picker;
pub mod icon_picker;
pub mod phone_input;

pub mod usage {
    //#region forms/slider/1
    use halogen::form::{Form, Slider};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((Slider::new(Customer::discount)
                .helper_text("Percent off every order the customer places."),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),))
        }
    }
    //#endregion forms/slider/1
}

pub mod max_value {
    use crate::models::Customer;
    use halogen::form::{Form, Slider};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/slider/3
            Slider::new(Customer::discount).min_value(0).max_value(30),
            //#endregion forms/slider/3
        ))
    }
}

pub mod step {
    use crate::models::Customer;
    use halogen::form::{Form, Slider};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/slider/step
            Slider::new(Customer::discount).max_value(30).step(5),
            //#endregion forms/slider/step
        ))
    }
}

pub mod ranges {
    use crate::models::Product;
    use halogen::form::{Form, Slider};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/slider/4
            // The warehouse reorders below the low end, up to the high end.
            Slider::new(Product::stock_levels).max_value(200).step(10),
            //#endregion forms/slider/4
        ))
    }
}
