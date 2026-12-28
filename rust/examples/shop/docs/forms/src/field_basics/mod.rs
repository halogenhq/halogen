//! The samples of docs/forms/fields.md.

pub mod extra_inputs;
pub mod form_actions;
pub mod hidden;

pub mod usage {
    //#region forms/field-basics/1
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
            form.components([TextInput::new(Product::sku).label("SKU").required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }
    }
    //#endregion forms/field-basics/1
}

pub mod label {
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/2
            TextInput::new(Order::number).label("Order number"),
            //#endregion forms/field-basics/2
        ])
    }
}

pub mod hidden_label {
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/3
            Section::new("Product name")
                .schema([TextInput::new(Product::name).hidden_label()]),
            //#endregion forms/field-basics/3
        ])
    }
}

pub mod inline_label {
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/field-basics/4
            TextInput::new(Customer::phone).tel().inline_label(),
            //#endregion forms/field-basics/4
        ])
    }
}

pub mod placeholder {
    //#region forms/field-basics/5
    use halogen::form::*;

    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct ContactInput {
        phone: Option<String>,
    }

    pub fn form(form: Form<ContactInput>) -> Form<ContactInput> {
        form.components([TextInput::new(ContactInput::phone)
            .tel()
            .placeholder("+1 555 0100")])
    }
    //#endregion forms/field-basics/5
}

pub mod helper_text {
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/6
            TextInput::new(Product::stock).helper_text("Reordered below 10 units."),
            //#endregion forms/field-basics/6
        ])
    }
}

pub mod hint {
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/7
            TextInput::new(Order::shipping_country).hint("Where the parcel goes"),
            //#endregion forms/field-basics/7
        ])
    }
}

pub mod hint_icon {
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/8
            TextInput::new(Order::number)
                .hint("Set by the store")
                .hint_icon(Icon::Lock),
            //#endregion forms/field-basics/8
        ])
    }
}

pub mod hint_color {
    use halogen::Color;
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/9
            TextInput::new(Product::price)
                .hint("Includes tax")
                .hint_color(Color::Warning),
            //#endregion forms/field-basics/9
        ])
    }
}

pub mod hint_icon_tooltip {
    use halogen::Icon;
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/10
            TextInput::new(Order::number)
                .hint_icon(Icon::Lock)
                .hint_icon_tooltip("The store numbers orders as customers place them."),
            //#endregion forms/field-basics/10
        ])
    }
}

pub mod label_2 {
    use halogen::form::*;
    use halogen::{Color, Icon};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/11
            TextInput::new(Product::name).after_label(
                Slot::text("Public")
                    .prefix_icon(Icon::Globe)
                    .color(Color::Gray),
            ),
            //#endregion forms/field-basics/11
        ])
    }
}

pub mod below_content {
    use halogen::form::{Form, Slot, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/12
            TextInput::new(Product::sku)
                .max_length(32)
                .below_content(Slot::character_count()),
            //#endregion forms/field-basics/12
        ])
    }
}

pub mod required {
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([
            //#region forms/field-basics/13
            TextInput::new(Customer::name).required(),
            //#endregion forms/field-basics/13
        ])
    }
}

pub mod required_2 {
    use halogen::form::{Form, Operation, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/14
            TextInput::new(Order::number)
                .required_on(Operation::Create)
                .disabled_on(Operation::Edit),
            //#endregion forms/field-basics/14
        ])
    }
}

pub mod without_required_mark {
    use halogen::form::{Form, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/field-basics/15
            TextInput::new(Category::name)
                .required()
                .without_required_mark(),
            //#endregion forms/field-basics/15
        ])
    }
}

pub mod default {
    use halogen::form::{Form, Select};

    use crate::models::{Product, ProductStatus};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/17
            Select::new(Product::status)
                .enum_options()
                .default(ProductStatus::Draft),
            //#endregion forms/field-basics/17
        ])
    }
}

pub mod default_2 {
    use halogen::form::{DateTimePicker, Form};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/18
            DateTimePicker::new(Order::placed_at)
                .default_with(async |_: &User| Ok(laravel::now().timestamp())),
            //#endregion forms/field-basics/18
        ])
    }
}

pub mod default_from_the_database {
    use halogen::form::{Form, TextInput};

    use crate::models::{Category, User};

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([
            //#region forms/fields/default-query
            TextInput::new(Category::position).default_with(async |_: &User| {
                let listed = Category::query().count().await?;
                Ok(i32::try_from(listed)? + 1)
            }),
            //#endregion forms/fields/default-query
        ])
    }
}

pub mod hidden_on {
    use halogen::form::{DateTimePicker, Form, Operation};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/19
            DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create),
            //#endregion forms/field-basics/19
        ])
    }
}

pub mod visible {
    use halogen::form::{Form, Operation, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/20
            TextInput::new(Order::number)
                .required()
                .visible_on(Operation::Create)
                .visible_on(Operation::View),
            //#endregion forms/field-basics/20
        ])
    }
}

pub mod disabled {
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/21
            TextInput::new(Product::sku).disabled(),
            //#endregion forms/field-basics/21
        ])
    }
}

pub mod disabled_2 {
    use halogen::form::{Form, Operation, Select};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/22
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required()
                .disabled_on(Operation::Edit),
            //#endregion forms/field-basics/22
        ])
    }
}

pub mod read_only {
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/field-basics/23
            TextInput::new(Order::total).prefix("$").read_only(),
            //#endregion forms/field-basics/23
        ])
    }
}

pub mod autofocus {
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/24
            TextInput::new(Product::name).required().autofocus(),
            //#endregion forms/field-basics/24
        ])
    }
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
        form.columns(2).components((
            TextInput::new(Order::number),
            TextInput::new(Order::total)
                .prefix("$")
                .column_span(1)
                .column_start(2),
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
    use crate::admin::actions::UseCustomerCountry;
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select, TextInput};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/field-basics/29
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .required(),
            TextInput::new(Order::shipping_country).hint_action::<UseCustomerCountry>(),
            //#endregion forms/field-basics/29
        ))
    }
}

pub mod prefix_client_action {
    use crate::models::Product;
    use halogen::action::ClientAction;
    use halogen::form::{Form, TextInput};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/field-basics/30
            TextInput::new(Product::sku)
                .prefix_client_action(ClientAction::copy("Copy SKU", Product::sku)),
            //#endregion forms/field-basics/30
        ])
    }
}

pub mod panels_form_defaults {
    use halogen::Panel;
    use halogen::form::FormDefaults;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region forms/field-basics/31
            .form_defaults(
                FormDefaults::new()
                    .without_trim()
                    .without_seconds()
                    .live_validation(),
            )
        //#endregion forms/field-basics/31
    }
}

pub mod guidance {
    use crate::models::Product;
    use halogen::Icon;
    use halogen::form::{Form, Slot, Text, TextInput};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/fields/guidance
            TextInput::new(Product::sku)
                .label("SKU")
                .after_label(Slot::icon(Icon::Store))
                .hint(Text::plain("Warehouse"))
                .helper_text(Text::markdown("Use the code on the **shelf label**.")),
            //#endregion forms/fields/guidance
        ])
    }
}

pub mod gifts {
    use crate::models::Order;
    use halogen::form::{Form, Textarea, Toggle, field};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/fields/gifts
            Toggle::new(Order::gift_wrap),
            Textarea::new(Order::notes)
                .label("Gift message")
                .hidden_when(field(Order::gift_wrap).eq(false))
                .required_when(field(Order::gift_wrap).is_true()),
            //#endregion forms/fields/gifts
        ))
    }
}

pub mod access {
    use crate::models::{Product, User};
    use halogen::form::{Form, TextInput};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/fields/access
            TextInput::new(Product::cost).visible_for(|user: &User| user.is_admin()),
            TextInput::new(Product::price).editable_for(|user: &User| user.is_admin()),
            //#endregion forms/fields/access
        ))
    }
}

pub mod validation {
    use crate::models::Customer;
    use halogen::form::{Form, TextInput};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/fields/live-validation
            TextInput::new(Customer::email)
                .email()
                .required()
                .unique()
                .live_validation(),
            TextInput::new(Customer::phone)
                .tel()
                .without_live_validation(),
            //#endregion forms/fields/live-validation
        ))
    }
}
