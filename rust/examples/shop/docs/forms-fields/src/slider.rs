//! The samples of docs/forms/slider.md.

pub mod color_picker;
pub mod icon_picker;

pub mod usage {
    //#region forms/slider/1
    use halogen::form::{Form, Slider, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
                Slider::new(Customer::discount)
                    .max_value(30)
                    .step(5)
                    .helper_text("Percent off every order the customer places."),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/slider/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod max_value {
    use crate::models::Customer;
    use halogen::form::{Form, Slider};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/slider/3
            Slider::new(Customer::discount).min_value(0).max_value(30),
            //#endregion forms/slider/3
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
