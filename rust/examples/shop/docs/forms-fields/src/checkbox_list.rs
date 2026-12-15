//! The samples of docs/rust/forms/checkbox-list.md.

pub mod usage {
    //#region forms/checkbox-list/1
    use halogen::HasDescription;
    use halogen::form::{CheckboxList, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Newsletter};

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
                CheckboxList::new(Customer::newsletters)
                    .enum_options()
                    .descriptions(Newsletter::descriptions())
                    .columns(2)
                    .bulk_toggleable(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/checkbox-list/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod options_1 {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/3
            CheckboxList::new(Customer::newsletters).options([
                (Newsletter::NewArrivals, "What's new this week"),
                (Newsletter::Offers, "Sales and coupons"),
            ]),
            //#endregion forms/checkbox-list/3
        ))
    }
}

pub mod enum_options {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/4
            CheckboxList::new(Customer::newsletters).enum_options(),
            //#endregion forms/checkbox-list/4
        ))
    }
}

pub mod default {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{CheckboxList, Form};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/5
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .default([Newsletter::NewArrivals, Newsletter::BackInStock]),
            //#endregion forms/checkbox-list/5
        ))
    }
}

pub mod descriptions {
    use crate::models::{Customer, Newsletter};
    use halogen::HasDescription;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/6
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions()),
            //#endregion forms/checkbox-list/6
        ))
    }
}

pub mod disabled_options {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/7
            // Back-in-stock emails follow a customer's wishlist, which the store sets up.
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .disabled_options_with(|newsletter: &str| newsletter == "back_in_stock"),
            //#endregion forms/checkbox-list/7
        ))
    }
}

pub mod max_items {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/8
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .max_items(2),
            //#endregion forms/checkbox-list/8
        ))
    }
}

pub mod columns {
    use crate::models::Customer;
    use halogen::form::{CheckboxList, ContainerSize, Form, Responsive};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/9
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .columns(Responsive::new(1).from(ContainerSize::Md, 3)),
            //#endregion forms/checkbox-list/9
        ))
    }
}

pub mod checkboxlistbelongs_many {
    use crate::models::{Product, Tag};
    use halogen::form::{CheckboxList, Form};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/10
            CheckboxList::belongs_to_many(Product::tags, Tag::name)
                .columns(3)
                .searchable(),
            //#endregion forms/checkbox-list/10
        ))
    }
}
