//! The samples of docs/forms/layout.md.

pub mod usage {
    //#region forms/layout/content-1
    use halogen::Status;
    use halogen::form::{Callout, DateTimePicker, Form, Select, TextInput, field, prime};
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
                Callout::new("Check the shipping address")
                    .description(
                        "Confirm the state and ZIP code before buying a shipping label.",
                    )
                    .status(Status::Warning)
                    .visible_when(field(Order::shipping_country).eq("United States")),
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                prime::Text::new("The total includes shipping."),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/layout/content-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod new {
    //#region forms/layout/content-2
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Check the shipping address"),))
    }
    //#endregion forms/layout/content-2
}

pub mod description {
    //#region forms/layout/content-3
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order")
            .description("Leave the price off the packing slip."),))
    }
    //#endregion forms/layout/content-3
}

pub mod status {
    //#region forms/layout/content-4
    use halogen::Status;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Callout::new("Check the shipping address").status(Status::Warning),
        ))
    }
    //#endregion forms/layout/content-4
}

pub mod icon {
    //#region forms/layout/content-5
    use halogen::Icon;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order").icon(Icon::Gift),))
    }
    //#endregion forms/layout/content-5
}

pub mod color {
    //#region forms/layout/content-6
    use halogen::Color;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order").color(Color::Success),))
    }
    //#endregion forms/layout/content-6
}

pub mod footer_actions {
    //#region forms/layout/content-7
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order").footer_actions(
            FormActions::new()
                .add_client(ClientAction::copy("Copy number", Order::number)),
        ),))
    }
    //#endregion forms/layout/content-7
}

pub mod control_actions {
    //#region forms/layout/content-8
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order").control_actions(
            FormActions::new()
                .add_client(ClientAction::copy("Copy number", Order::number)),
        ),))
    }
    //#endregion forms/layout/content-8
}

pub mod empty_state {
    //#region forms/layout/content-9
    use halogen::Icon;
    use halogen::form::*;
    use laravel::db::Json;

    use crate::models::Address;

    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct CustomerAddressInput {
        addresses: Option<Json<Vec<Address>>>,
    }

    pub fn form(form: Form<CustomerAddressInput>) -> Form<CustomerAddressInput> {
        form.components((
            Repeater::new(CustomerAddressInput::addresses).schema(
                |address: Form<Address>| {
                    address.components((
                        TextInput::new(Address::label).required(),
                        TextInput::new(Address::street).required(),
                        TextInput::new(Address::city).required(),
                        TextInput::new(Address::country).required(),
                    ))
                },
            ),
            EmptyState::new("No address yet")
                .description("Add the address the customer ships to.")
                .icon(Icon::MapPin)
                .visible_when(field(CustomerAddressInput::addresses).blank()),
        ))
    }
    //#endregion forms/layout/content-9
}

pub mod primetext {
    //#region forms/layout/content-10
    use halogen::Color;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((prime::Text::new(
            "Refunds go back to the card the customer paid with.",
        )
        .color(Color::Info),))
    }
    //#endregion forms/layout/content-10
}

pub mod primeicon {
    use crate::models::Order;
    use halogen::form::*;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/layout/content-11
            prime::Icon::new(halogen::Icon::Lock).label("Only an admin deletes an order"),
            //#endregion forms/layout/content-11
        ))
    }
}

pub mod primeunorderedlist {
    use crate::models::Order;
    use halogen::form::*;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/layout/content-12
            prime::UnorderedList::new([
                "Check every item against the packing slip.",
                "Seal the parcel and print the label.",
            ]),
            //#endregion forms/layout/content-12
        ))
    }
}
