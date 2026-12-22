//! The samples of docs/forms/sections.md.

pub mod tabs;
pub mod wizard;

pub mod usage {
    //#region forms/sections/1
    use halogen::Icon;
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact")
            .description("Where the shop reaches the customer about an order.")
            .icon(Icon::Mail)
            .columns(2)
            .schema((
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
            )),))
    }
    //#endregion forms/sections/1
}

pub mod aside {
    //#region forms/sections/4
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact")
            .description("Where the shop reaches the customer about an order.")
            .aside()
            .schema((
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
            )),))
    }
    //#endregion forms/sections/4
}

pub mod compact {
    //#region forms/sections/5
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").compact().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/5
}

pub mod secondary {
    //#region forms/sections/6
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").secondary().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/6
}

pub mod collapsible {
    //#region forms/sections/7
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact")
            .collapsible()
            .persist_collapsed()
            .schema((
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
            )),))
    }
    //#endregion forms/sections/7
}

pub mod collapsed {
    //#region forms/sections/8
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").collapsed().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/8
}

pub mod fieldsets_unframed_groups {
    //#region forms/sections/9
    use halogen::form::{Fieldset, Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Fieldset::new("Contact").schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/9
}

pub mod without_border {
    //#region forms/sections/10
    use halogen::form::{Fieldset, Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Fieldset::new("Contact").without_border().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/10
}

pub mod footer_actions {
    //#region forms/sections/14
    use halogen::action::SaveSectionAction;
    use halogen::form::{Form, Section, Select};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Section::new("Status")
            .footer_actions([SaveSectionAction])
            .schema((Select::new(Order::status).enum_options(),)),))
    }
    //#endregion forms/sections/14
}

pub mod header_actions {
    //#region forms/sections/header-actions
    use halogen::action::ClientAction;
    use halogen::form::{Form, FormActions, Section, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Section::new("Order")
            .header_actions(
                FormActions::new()
                    .add_client(ClientAction::copy("Copy number", Order::number)),
            )
            .schema((TextInput::new(Order::number).prefix("#").required(),)),))
    }
    //#endregion forms/sections/header-actions
}

pub mod belongs_to {
    //#region forms/sections/15
    use halogen::form::*;

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .unique(),
            Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
                customer.columns(2).components((
                    TextInput::new(Customer::name).required().max_length(255),
                    TextInput::new(Customer::email).email().required().unique(),
                    TextInput::new(Customer::phone).tel().max_length(32),
                ))
            }),
        ))
    }
    //#endregion forms/sections/15
}
