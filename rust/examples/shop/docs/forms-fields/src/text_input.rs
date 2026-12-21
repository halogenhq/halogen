//! The samples of docs/forms/text-input.md.

pub mod one_time_code_input;
pub mod textarea;

pub mod usage {
    //#region forms/text-input/1
    use halogen::form::{Form, TextInput};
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
                TextInput::new(Customer::phone)
                    .tel()
                    .max_length(32)
                    .copyable(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/text-input/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod email {
    //#region forms/text-input/3
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::email).email().required().unique(),))
    }
    //#endregion forms/text-input/3
}

pub mod tel {
    //#region forms/text-input/4
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::phone).tel().max_length(32),))
    }
    //#endregion forms/text-input/4
}

pub mod url {
    //#region forms/text-input/5
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct SupplierInput {
        website: Option<String>,
    }

    pub fn form(form: Form<SupplierInput>) -> Form<SupplierInput> {
        form.components((TextInput::new(SupplierInput::website).url().max_length(255),))
    }
    //#endregion forms/text-input/5
}

pub mod password {
    //#region forms/text-input/6
    use halogen::form::{Form, Operation, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct TeamMember {
        password: String,
    }

    pub fn form(form: Form<TeamMember>) -> Form<TeamMember> {
        form.components((TextInput::new(TeamMember::password)
            .password()
            .revealable()
            .required_on(Operation::Create)
            .min_length(12),))
    }
    //#endregion forms/text-input/6
}

pub mod revealable {
    //#region forms/text-input/7
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct TeamMember {
        password: String,
    }

    pub fn form(form: Form<TeamMember>) -> Form<TeamMember> {
        form.components((TextInput::new(TeamMember::password).password().revealable(),))
    }
    //#endregion forms/text-input/7
}

pub mod current_password {
    //#region forms/text-input/8
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct Account {
        current_password: String,
    }

    pub fn form(form: Form<Account>) -> Form<Account> {
        form.components((TextInput::new(Account::current_password)
            .password()
            .current_password(),))
    }
    //#endregion forms/text-input/8
}

pub mod secret {
    //#region forms/text-input/payment-gateway-key
    use halogen::form::{Form, Secret, TextInput};
    use serde::{Deserialize, Serialize};

    /// The payment gateway's settings, whose key no page shows back.
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct GatewaySettings {
        payment_gateway_key: Option<Secret>,
    }

    pub fn form(form: Form<GatewaySettings>) -> Form<GatewaySettings> {
        form.components((TextInput::new(GatewaySettings::payment_gateway_key)
            .label("Payment gateway key")
            .helper_text("Leave it blank to keep the current key."),))
    }
    //#endregion forms/text-input/payment-gateway-key
}

pub mod numeric {
    //#region forms/text-input/9
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ShippingInput {
        weight_kg: String,
    }

    pub fn form(form: Form<ShippingInput>) -> Form<ShippingInput> {
        form.components((TextInput::new(ShippingInput::weight_kg).numeric(),))
    }
    //#endregion forms/text-input/9
}

pub mod integer {
    //#region forms/text-input/10
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct AddressInput {
        postal_code: String,
    }

    pub fn form(form: Form<AddressInput>) -> Form<AddressInput> {
        form.components((TextInput::new(AddressInput::postal_code)
            .integer()
            .length(5),))
    }
    //#endregion forms/text-input/10
}

pub mod min_value {
    //#region forms/text-input/11
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::stock).min_value(0).suffix("units"),))
    }
    //#endregion forms/text-input/11
}

pub mod max_value {
    //#region forms/text-input/12
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::price)
            .prefix("$")
            .min_value(0.0)
            .max_value(10_000.0),))
    }
    //#endregion forms/text-input/12
}

pub mod step {
    //#region forms/text-input/13
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::price).step(0.01),))
    }
    //#endregion forms/text-input/13
}

pub mod multiple {
    //#region forms/text-input/14
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::stock).min_value(0).multiple_of(6),))
    }
    //#endregion forms/text-input/14
}

pub mod gt {
    //#region forms/text-input/15
    use halogen::form::{Form, TextInput};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct SaleInput {
        regular_price: Decimal,
        sale_price: Decimal,
    }

    pub fn form(form: Form<SaleInput>) -> Form<SaleInput> {
        form.components((
            TextInput::new(SaleInput::regular_price).gt(SaleInput::sale_price),
        ))
    }
    //#endregion forms/text-input/15
}

pub mod lt {
    //#region forms/text-input/16
    use halogen::form::{Form, TextInput};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct SaleInput {
        regular_price: Decimal,
        sale_price: Decimal,
    }

    pub fn form(form: Form<SaleInput>) -> Form<SaleInput> {
        form.components((
            TextInput::new(SaleInput::sale_price).lt(SaleInput::regular_price),
        ))
    }
    //#endregion forms/text-input/16
}

pub mod prefix {
    //#region forms/text-input/17
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).prefix("#"),))
    }
    //#endregion forms/text-input/17
}

pub mod suffix {
    //#region forms/text-input/18
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::stock).suffix("units"),))
    }
    //#endregion forms/text-input/18
}

pub mod prefix_icon {
    //#region forms/text-input/19
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::email)
            .email()
            .prefix_icon(Icon::Mail),))
    }
    //#endregion forms/text-input/19
}

pub mod suffix_icon {
    //#region forms/text-input/20
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::country).suffix_icon(Icon::Globe),))
    }
    //#endregion forms/text-input/20
}

pub mod copyable {
    //#region forms/text-input/21
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::phone).tel().copyable(),))
    }
    //#endregion forms/text-input/21
}

pub mod suffix_action {
    //#region forms/text-input/22
    use halogen::action::FormAction;
    use halogen::form::{Form, FormState, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;

    use crate::models::{Product, User};

    #[derive(Action)]
    pub struct NormalizeSku;

    impl FormAction<Product> for NormalizeSku {
        type User = User;

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
        }

        async fn authorize(
            user: &User,
            _product: Option<&Product>,
        ) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the catalog.")
            })
        }

        async fn handle(
            state: &mut FormState<Product>,
            _user: &User,
        ) -> laravel::Result<ActionResult> {
            if let Some(sku) = state.get(Product::sku) {
                state.set(Product::sku, sku.to_uppercase());
            }
            Ok(ActionResult::none())
        }
    }

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku).suffix_action::<NormalizeSku>(),))
    }
    //#endregion forms/text-input/22
}

pub mod suffix_client_action {
    //#region forms/text-input/23
    use halogen::Icon;
    use halogen::action::ClientAction;
    use halogen::form::{Derive, Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::slug).suffix_client_action(
            ClientAction::set(
                "Generate from name",
                Product::slug,
                Product::name,
                Derive::Slug,
            )
            .icon(Icon::WandSparkles),
        ),))
    }
    //#endregion forms/text-input/23
}

pub mod money {
    //#region forms/text-input/24
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::price).money("USD").min_value(0.0),))
    }
    //#endregion forms/text-input/24
}

pub mod mask {
    //#region forms/text-input/25
    use halogen::form::{Form, Money, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::price)
            .prefix("$")
            .min_value(0.0)
            .mask(Money {
                thousands: ',',
                decimal: '.',
                precision: 2,
            }),))
    }
    //#endregion forms/text-input/25
}

pub mod datalist {
    //#region forms/text-input/26
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::country).datalist([
            "United States",
            "Canada",
            "Mexico",
        ]),))
    }
    //#endregion forms/text-input/26
}

pub mod autocapitalize {
    //#region forms/text-input/27
    use halogen::form::{Autocapitalize, Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).autocapitalize(Autocapitalize::Words),
        ))
    }
    //#endregion forms/text-input/27
}

pub mod autocomplete {
    //#region forms/text-input/28
    use halogen::form::{Autocomplete, Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::country).autocomplete(Autocomplete::CountryName),
        ))
    }
    //#endregion forms/text-input/28
}

pub mod trim {
    //#region forms/text-input/29
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).trim(),))
    }
    //#endregion forms/text-input/29
}

pub mod without_trim {
    //#region forms/text-input/30
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct GiftInput {
        engraving: String,
    }

    pub fn form(form: Form<GiftInput>) -> Form<GiftInput> {
        form.components((TextInput::new(GiftInput::engraving).without_trim(),))
    }
    //#endregion forms/text-input/30
}

pub mod strip_characters {
    //#region forms/text-input/31
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::phone)
            .tel()
            .strip_characters(["(", ")", "-", " "]),))
    }
    //#endregion forms/text-input/31
}

pub mod derive {
    //#region forms/text-input/32
    use halogen::form::{Derive, Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::slug)
            .derive_from(Product::name, Derive::Slug)
            .required()
            .unique(),))
    }
    //#endregion forms/text-input/32
}

pub mod derive_template {
    //#region forms/text-input/33
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ListingInput {
        name: String,
        brand: String,
        title: String,
    }

    pub fn form(form: Form<ListingInput>) -> Form<ListingInput> {
        form.components((TextInput::new(ListingInput::title)
            .derive_from_template((ListingInput::brand, ListingInput::name), "{} {}"),))
    }
    //#endregion forms/text-input/33
}

pub mod default {
    //#region forms/text-input/34
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::country).default("United States"),))
    }
    //#endregion forms/text-input/34
}

pub mod default_2 {
    //#region forms/text-input/35
    use halogen::form::{Form, TextInput};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::notes)
            .default_with(|user: &User| format!("Taken by {}", user.name)),))
    }
    //#endregion forms/text-input/35
}
