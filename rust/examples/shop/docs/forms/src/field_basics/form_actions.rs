//! The samples of docs/forms/form-actions.md.

pub mod usage {
    //#region forms/field-basics/form-actions-1
    use halogen::action::FormAction;
    use halogen::form::FormState;
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[derive(Action)]
    pub struct UseCustomerCountry;

    impl FormAction<Order> for UseCustomerCountry {
        type User = User;
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Use the customer's country")
                .icon(Icon::MapPin)
                .icon_button()
        }

        async fn authorize(
            user: &User,
            order: Option<&Order>,
        ) -> laravel::Result<Access> {
            Ok(match order {
                Some(order) => OrderPolicy::update(user, order).into(),
                None => OrderPolicy::create(user).into(),
            })
        }

        async fn handle(
            state: &mut FormState<Order>,
            _user: &User,
            _: (),
        ) -> laravel::Result<ActionResult> {
            let customer = match state.get(Order::customer_id) {
                Some(id) => Customer::find(id).await?,
                None => None,
            };
            let Some(customer) = customer else {
                return Err(laravel::abort_with(422, "Choose the customer first."));
            };
            state.set(Order::shipping_country, customer.country);
            Ok(ActionResult::none())
        }
    }
    //#endregion forms/field-basics/form-actions-1
}

pub mod usage_2 {
    use halogen::form::*;

    use crate::admin::actions::UseCustomerCountry;
    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required(),
            //#region forms/field-basics/form-actions-2
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100)
                .suffix_action::<UseCustomerCountry>(),
            //#endregion forms/field-basics/form-actions-2
        ))
    }
}

pub mod actions {
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::admin::actions::UseCustomerCountry;
    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/field-basics/form-actions-3
            TextInput::new(Order::number).required(),
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required(),
            TextInput::new(Order::shipping_country).required(),
            FormActions::new()
                .add::<UseCustomerCountry>()
                .add_client(ClientAction::copy("Copy order number", Order::number)),
            //#endregion forms/field-basics/form-actions-3
        ))
    }
}

pub mod clientactionset {
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/field-basics/form-actions-4
            TextInput::new(Product::name).required(),
            TextInput::new(Product::slug).required().hint_client_action(
                ClientAction::set(
                    "Generate from name",
                    Product::slug,
                    Product::name,
                    Derive::Slug,
                )
                .link(),
            ),
            //#endregion forms/field-basics/form-actions-4
        ))
    }
}

pub mod clientactioncopy {
    //#region forms/field-basics/form-actions-5
    use halogen::Icon;
    use halogen::action::ClientAction;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::sku).suffix_client_action(
                ClientAction::copy("Copy SKU", Product::sku).icon(Icon::Copy),
            )])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }
    }
    //#endregion forms/field-basics/form-actions-5
}

pub mod availability {
    use halogen::ActionDefinition;
    //#region forms/form-actions/availability
    pub fn availability(
        definition: ActionDefinition<(), ()>,
        enabled: bool,
        catalog_locked: bool,
    ) -> ActionDefinition<(), ()> {
        definition
            .visible_with(move |_| enabled)
            .disabled_with(move |_| catalog_locked)
            .authorization_notification()
            .authorization_message("Only an admin changes the catalog.")
    }
    //#endregion forms/form-actions/availability
}

pub mod password {
    use halogen::ActionDefinition;
    //#region forms/form-actions/password
    pub fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Capitalize")
            .requires_password_confirmation()
    }
    //#endregion forms/form-actions/password
}

pub mod input {
    //#region forms/form-actions/input
    use halogen::action::FormAction;
    use halogen::form::{FormState, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    #[derive(Input, Serialize, Deserialize)]
    pub struct ComposeSkuInput {
        pub department: String,
        pub number: i32,
    }

    /// Builds a product code from its department and its number.
    #[derive(Action)]
    pub struct ComposeSku;

    impl FormAction<Product> for ComposeSku {
        type User = User;
        type Input = ComposeSkuInput;

        fn definition(
            definition: ActionDefinition<(), ComposeSkuInput>,
        ) -> ActionDefinition<(), ComposeSkuInput> {
            definition
                .label("Compose")
                .button()
                .modal_heading("Compose the SKU")
                .modal_submit_action_label("Fill in the SKU")
                .schema((
                    TextInput::new(ComposeSkuInput::department)
                        .required()
                        .max_length(3)
                        .placeholder("AUD"),
                    TextInput::new(ComposeSkuInput::number)
                        .required()
                        .min_value(1)
                        .max_value(9999),
                ))
        }

        async fn authorize(
            user: &User,
            _product: Option<&Product>,
        ) -> laravel::Result<Access> {
            Ok(ProductPolicy::create(user))
        }

        async fn handle(
            state: &mut FormState<Product>,
            _user: &User,
            input: ComposeSkuInput,
        ) -> laravel::Result<ActionResult> {
            let department = input.department.to_uppercase();
            state.set(Product::sku, format!("{department}-{:04}", input.number));
            Ok(ActionResult::none())
        }
    }
    //#endregion forms/form-actions/input

    use halogen::form::Form;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku).prefix_action::<ComposeSku>()])
    }
}

pub mod visibility {
    use halogen::form::*;

    use crate::admin::actions::UseCustomerCountry;
    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/form-actions/visibility
            Group::new()
                .visible_when(field(Order::customer_id).filled())
                .schema([FormActions::new().add::<UseCustomerCountry>()]),
            //#endregion forms/form-actions/visibility
        ])
    }
}

pub mod beside_number {
    use crate::models::Order;
    use halogen::action::ClientAction;
    use halogen::form::{Form, FormActions, TextInput};

    pub fn form(form: Form<Order>) -> Form<Order> {
        //#region forms/form-actions/columns
        form.columns(2).components((
            TextInput::new(Order::number).column_span(1),
            FormActions::new()
                .add_client(ClientAction::copy("Copy order number", Order::number))
                .column_span(1)
                .column_start(2)
                .column_order(1),
        ))
        //#endregion forms/form-actions/columns
    }
}
