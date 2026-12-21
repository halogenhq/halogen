//! The samples of docs/forms/sections.md.

pub mod tabs;
pub mod wizard;

pub mod usage {
    //#region forms/sections/1
    use halogen::form::{
        ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea,
        ToggleButtons,
    };
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions, Icon};

    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((Flex::new().from(ContainerSize::Xl3).schema((
                Section::new("Order").columns(2).schema((
                    TextInput::new(Order::number)
                        .prefix("#")
                        .required()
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
                    Textarea::new(Order::notes).rows(3).column_span_full(),
                )),
                Section::new("Status")
                    .icon(Icon::Truck)
                    .without_grow()
                    .schema((
                        ToggleButtons::new(Order::status)
                            .options(OrderStatus::options())
                            .colors(OrderStatus::colors())
                            .icons(OrderStatus::icons())
                            .columns(1),
                        DateTimePicker::new(Order::shipped_at),
                    )),
            )),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/sections/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod description {
    //#region forms/sections/2
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact")
            .description("Where the shop reaches the customer about an order.")
            .schema((
                TextInput::new(Customer::email).email(),
                TextInput::new(Customer::phone).tel(),
            )),))
    }
    //#endregion forms/sections/2
}

pub mod icon {
    //#region forms/sections/3
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").icon(halogen::Icon::Mail).schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/3
}

pub mod aside {
    use crate::models::Customer;
    use halogen::form::*;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/sections/4
            Section::new("Contact")
                .description("Where the shop reaches the customer about an order.")
                .aside()
                .schema((
                    TextInput::new(Customer::email).email().required().unique(),
                    TextInput::new(Customer::phone).tel().max_length(32),
                )),
            //#endregion forms/sections/4
        ))
    }
}

pub mod compact {
    //#region forms/sections/5
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").compact().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/5
}

pub mod secondary {
    //#region forms/sections/6
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").secondary().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/6
}

pub mod collapsible {
    //#region forms/sections/7
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").collapsible().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/7
}

pub mod collapsed {
    //#region forms/sections/8
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").collapsed().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/8
}

pub mod fieldsets_unframed_groups {
    use crate::models::Customer;
    use halogen::form::*;
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/sections/9
            Fieldset::new("Contact").schema((
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
            )),
            //#endregion forms/sections/9
        ))
    }
}

pub mod without_border {
    //#region forms/sections/10
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Fieldset::new("Contact").without_border().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/10
}

pub mod without_border_2 {
    //#region forms/sections/11
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            Group::new()
                .visible_when(field(Order::status).eq("shipped"))
                .schema((DateTimePicker::new(Order::shipped_at).required(),)),
        ))
    }
    //#endregion forms/sections/11
}

pub mod columns {
    //#region forms/sections/12
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").columns(2).schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/12
}

pub mod inline_label {
    //#region forms/sections/13
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").inline_label().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/sections/13
}

pub mod footer_actions {
    //#region forms/sections/14
    use halogen::action::SaveSectionAction;
    use halogen::form::*;
    use halogen::{HasOptions, Icon};

    use crate::models::{Order, OrderStatus};

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Section::new("Status")
            .icon(Icon::Truck)
            .footer_actions([SaveSectionAction])
            .schema((
                ToggleButtons::new(Order::status).options(OrderStatus::options()),
                DateTimePicker::new(Order::shipped_at),
            )),))
    }
    //#endregion forms/sections/14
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
