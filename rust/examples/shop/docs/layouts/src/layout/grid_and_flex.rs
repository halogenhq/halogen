//! The samples of docs/forms/layout.md.

pub mod usage {
    //#region forms/layout/grid-and-flex-1
    use halogen::form::{Form, Grid, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required(),
            Grid::new().schema((
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
            )),
        ))
    }
    //#endregion forms/layout/grid-and-flex-1
}

pub mod column_span {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/layout/grid-and-flex-2
            Grid::new().columns(3).schema((
                TextInput::new(Product::name)
                    .column_span(Responsive::new(1).from(ContainerSize::Xl2, 2)),
                TextInput::new(Product::sku),
            )),
            //#endregion forms/layout/grid-and-flex-2
        ))
    }
}

pub mod sidebar {
    //#region forms/layout/grid-and-flex-4
    use halogen::form::{ContainerSize, Flex, Form, Section, TextInput, Toggle};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Flex::new().from(ContainerSize::Md).schema((
            Section::new("Details").schema((
                TextInput::new(Product::name).required(),
                TextInput::new(Product::price).prefix("$").required(),
            )),
            Section::new("Status")
                .without_grow()
                .schema((Toggle::new(Product::featured),)),
        )),))
    }
    //#endregion forms/layout/grid-and-flex-4
}
