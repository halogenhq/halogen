//! The samples of docs/rust/layouts/section-and-fieldset.md.

pub mod usage {
    //#region layouts/section-and-fieldset/1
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
    //#endregion layouts/section-and-fieldset/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod description {
    //#region layouts/section-and-fieldset/2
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
    //#endregion layouts/section-and-fieldset/2
}

pub mod icon {
    //#region layouts/section-and-fieldset/3
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").icon(halogen::Icon::Mail).schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/3
}

pub mod aside {
    use crate::models::Customer;
    use halogen::form::*;
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region layouts/section-and-fieldset/4
            Section::new("Contact")
                .description("Where the shop reaches the customer about an order.")
                .aside()
                .schema((
                    TextInput::new(Customer::email).email().required().unique(),
                    TextInput::new(Customer::phone).tel().max_length(32),
                )),
            //#endregion layouts/section-and-fieldset/4
        ))
    }
}

pub mod compact {
    //#region layouts/section-and-fieldset/5
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").compact().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/5
}

pub mod secondary {
    //#region layouts/section-and-fieldset/6
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").secondary().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/6
}

pub mod collapsible {
    //#region layouts/section-and-fieldset/7
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").collapsible().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/7
}

pub mod collapsed {
    //#region layouts/section-and-fieldset/8
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").collapsed().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/8
}

pub mod fieldsets_unframed_groups {
    use crate::models::Customer;
    use halogen::form::*;
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region layouts/section-and-fieldset/9
            Fieldset::new("Contact").schema((
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
            )),
            //#endregion layouts/section-and-fieldset/9
        ))
    }
}

pub mod without_border {
    //#region layouts/section-and-fieldset/10
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Fieldset::new("Contact").without_border().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/10
}

pub mod without_border_2 {
    //#region layouts/section-and-fieldset/11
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
    //#endregion layouts/section-and-fieldset/11
}

pub mod columns {
    //#region layouts/section-and-fieldset/12
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").columns(2).schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/12
}

pub mod inline_label {
    //#region layouts/section-and-fieldset/13
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").inline_label().schema((
            TextInput::new(Customer::email).email(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion layouts/section-and-fieldset/13
}

pub mod footer_actions {
    //#region layouts/section-and-fieldset/14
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
    //#endregion layouts/section-and-fieldset/14
}

pub mod belongs_to {
    //#region layouts/section-and-fieldset/15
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
    //#endregion layouts/section-and-fieldset/15
}
