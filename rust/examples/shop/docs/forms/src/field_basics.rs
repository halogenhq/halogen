//! The samples of docs/forms/field-basics.md.

pub mod extra_inputs;
pub mod form_actions;
pub mod hidden;

pub mod usage {
    //#region forms/field-basics/1
    use halogen::form::{Form, Slot, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Color, Icon};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name)
                    .required()
                    .max_length(255)
                    .autofocus()
                    .hint("Shown on the store")
                    .hint_icon(Icon::Store)
                    .hint_color(Color::Info),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .placeholder("AUD-HP-001")
                    .helper_text("The code on the warehouse's shelf label.")
                    .required()
                    .max_length(32)
                    .below_content(Slot::character_count()),
                TextInput::new(Product::stock)
                    .default(0)
                    .suffix("units")
                    .column_span(1),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/field-basics/1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod label {
    //#region forms/field-basics/2
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).label("Order number"),))
    }
    //#endregion forms/field-basics/2
}

pub mod hidden_label {
    //#region forms/field-basics/3
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Section::new("Product name")
            .schema((TextInput::new(Product::name).hidden_label(),)),))
    }
    //#endregion forms/field-basics/3
}

pub mod inline_label {
    //#region forms/field-basics/4
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::phone).tel().inline_label(),))
    }
    //#endregion forms/field-basics/4
}

pub mod placeholder {
    //#region forms/field-basics/5
    use halogen::form::*;

    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct ContactInput {
        phone: Option<String>,
    }

    pub fn form(form: Form<ContactInput>) -> Form<ContactInput> {
        form.components((TextInput::new(ContactInput::phone)
            .tel()
            .placeholder("+1 555 0100"),))
    }
    //#endregion forms/field-basics/5
}

pub mod helper_text {
    //#region forms/field-basics/6
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::stock).helper_text("Reordered below 10 units."),
        ))
    }
    //#endregion forms/field-basics/6
}

pub mod hint {
    //#region forms/field-basics/7
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country).hint("Where the parcel goes"),
        ))
    }
    //#endregion forms/field-basics/7
}

pub mod hint_icon {
    //#region forms/field-basics/8
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number)
            .hint("Set by the store")
            .hint_icon(Icon::Lock),))
    }
    //#endregion forms/field-basics/8
}

pub mod hint_color {
    //#region forms/field-basics/9
    use halogen::Color;
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::price)
            .hint("Includes tax")
            .hint_color(Color::Warning),))
    }
    //#endregion forms/field-basics/9
}

pub mod hint_icon_tooltip {
    //#region forms/field-basics/10
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number)
            .hint_icon(Icon::Lock)
            .hint_icon_tooltip("The store numbers orders as customers place them."),))
    }
    //#endregion forms/field-basics/10
}

pub mod label_2 {
    //#region forms/field-basics/11
    use halogen::form::*;
    use halogen::{Color, Icon};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).after_label(
            Slot::text("Public")
                .prefix_icon(Icon::Globe)
                .color(Color::Gray),
        ),))
    }
    //#endregion forms/field-basics/11
}

pub mod below_content {
    //#region forms/field-basics/12
    use halogen::form::{Form, Slot, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku)
            .max_length(32)
            .below_content(Slot::character_count()),))
    }
    //#endregion forms/field-basics/12
}

pub mod required {
    //#region forms/field-basics/13
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }
    //#endregion forms/field-basics/13
}

pub mod required_2 {
    //#region forms/field-basics/14
    use halogen::form::{Form, Operation, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number)
            .required_on(Operation::Create)
            .disabled_on(Operation::Edit),))
    }
    //#endregion forms/field-basics/14
}

pub mod without_required_mark {
    //#region forms/field-basics/15
    use halogen::form::{Form, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name)
            .required()
            .without_required_mark(),))
    }
    //#endregion forms/field-basics/15
}

pub mod default {
    //#region forms/field-basics/17
    use halogen::HasOptions;
    use halogen::form::{Form, Select};

    use crate::models::{Product, ProductStatus};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Select::new(Product::status)
            .options(ProductStatus::options())
            .default(ProductStatus::Draft),))
    }
    //#endregion forms/field-basics/17
}

pub mod default_2 {
    //#region forms/field-basics/18
    use halogen::form::{DateTimePicker, Form};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((DateTimePicker::new(Order::placed_at)
            .default_with(|_: &User| laravel::now().timestamp()),))
    }
    //#endregion forms/field-basics/18
}

pub mod hidden_on {
    //#region forms/field-basics/19
    use halogen::form::{DateTimePicker, Form, Operation};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create),
        ))
    }
    //#endregion forms/field-basics/19
}

pub mod visible {
    //#region forms/field-basics/20
    use halogen::form::{Form, Operation, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number)
            .visible_on(Operation::Create)
            .visible_on(Operation::View),))
    }
    //#endregion forms/field-basics/20
}

pub mod disabled {
    //#region forms/field-basics/21
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku).disabled(),))
    }
    //#endregion forms/field-basics/21
}

pub mod disabled_2 {
    //#region forms/field-basics/22
    use halogen::form::{Form, Operation, Select};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::relationship(Order::customer_id, Customer::name)
            .disabled_on(Operation::Edit),))
    }
    //#endregion forms/field-basics/22
}

pub mod read_only {
    //#region forms/field-basics/23
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::total).prefix("$").read_only(),))
    }
    //#endregion forms/field-basics/23
}

pub mod autofocus {
    //#region forms/field-basics/24
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().autofocus(),))
    }
    //#endregion forms/field-basics/24
}

pub mod column_span {
    //#region forms/field-basics/25
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(2).components((
            TextInput::new(Order::number).column_span(1),
            TextInput::new(Order::total).prefix("$").column_span(1),
            Textarea::new(Order::notes).rows(3).column_span(2),
        ))
    }
    //#endregion forms/field-basics/25
}

pub mod column_span_full {
    //#region forms/field-basics/26
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(2).components((
            TextInput::new(Order::number).column_span(1),
            TextInput::new(Order::shipping_country).column_span(1),
            Textarea::new(Order::notes).rows(3).column_span_full(),
        ))
    }
    //#endregion forms/field-basics/26
}

pub mod column_start {
    //#region forms/field-basics/27
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(3).components((
            TextInput::new(Order::number).column_span(1),
            TextInput::new(Order::total)
                .prefix("$")
                .column_span(1)
                .column_start(3),
            TextInput::new(Order::shipping_country).column_span_full(),
        ))
    }
    //#endregion forms/field-basics/27
}

pub mod column_order {
    //#region forms/field-basics/28
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(2).components((
            TextInput::new(Order::number).column_span(1),
            TextInput::new(Order::total)
                .prefix("$")
                .column_span(1)
                .column_order(-1),
            TextInput::new(Order::shipping_country).column_span(1),
        ))
    }
    //#endregion forms/field-basics/28
}

pub mod hint_action {
    //#region forms/field-basics/29
    use halogen::action::FormAction;
    use halogen::form::{Form, FormState, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;

    use crate::models::{Customer, Order, User};

    #[derive(Action)]
    pub struct UseCustomerCountry;

    impl FormAction<Order> for UseCustomerCountry {
        type User = User;

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
        }

        async fn authorize(
            _user: &User,
            _order: Option<&Order>,
        ) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            state: &mut FormState<Order>,
            _user: &User,
        ) -> laravel::Result<ActionResult> {
            if let Some(customer_id) = state.get(Order::customer_id)
                && let Some(customer) = Customer::find(customer_id).await?
            {
                state.set(Order::shipping_country, customer.country);
            }
            Ok(ActionResult::none())
        }
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country).hint_action::<UseCustomerCountry>(),
        ))
    }
    //#endregion forms/field-basics/29
}

pub mod hint_client_action {
    //#region forms/field-basics/30
    use halogen::action::ClientAction;
    use halogen::form::{Derive, Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::slug).hint_client_action(
            ClientAction::set(
                "Generate from name",
                Product::slug,
                Product::name,
                Derive::Slug,
            ),
        ),))
    }
    //#endregion forms/field-basics/30
}

pub mod panels_form_defaults {
    //#region forms/field-basics/31
    use halogen::Panel;
    use halogen::form::FormDefaults;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .form_defaults(FormDefaults::new().without_seconds())
    }
    //#endregion forms/field-basics/31
}
