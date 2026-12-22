//! The samples of docs/forms/layout.md.

pub mod status {
    //#region forms/layout/content-4
    use halogen::Status;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Check the shipping address")
            .description("Confirm the ZIP code before buying a label.")
            .status(Status::Warning),))
    }
    //#endregion forms/layout/content-4
}

pub mod icon {
    //#region forms/layout/content-5
    use halogen::form::*;
    use halogen::{Color, Icon};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Callout::new("Gift order")
            .icon(Icon::Gift)
            .color(Color::Success),))
    }
    //#endregion forms/layout/content-5
}

pub mod footer_actions {
    //#region forms/layout/content-7
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Callout::new("Gift order").footer_actions(
                FormActions::new()
                    .add_client(ClientAction::copy("Copy number", Order::number)),
            ),
            TextInput::new(Order::number).required(),
        ))
    }
    //#endregion forms/layout/content-7
}

pub mod control_actions {
    //#region forms/layout/content-8
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Callout::new("Gift order").control_actions(
                FormActions::new()
                    .add_client(ClientAction::copy("Copy number", Order::number)),
            ),
            TextInput::new(Order::number).required(),
        ))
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

pub mod primeicon {
    //#region forms/layout/content-11
    use halogen::form::{Form, prime};
    use halogen::{Color, Icon};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((prime::Icon::new(Icon::Lock)
            .label("Only an admin deletes an order")
            .color(Color::Warning),))
    }
    //#endregion forms/layout/content-11
}

pub mod primeimage {
    //#region forms/layout/image
    use halogen::form::{Form, prime};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            prime::Image::new("/images/size-chart.png", "The sizes in centimeters")
                .width(480),
            prime::Image::decorative("/images/divider.svg")
                .width(480)
                .height(24),
        ))
    }
    //#endregion forms/layout/image
}
