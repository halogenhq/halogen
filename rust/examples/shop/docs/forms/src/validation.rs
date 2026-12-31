//! The samples of docs/forms/validation.md.

pub mod product_rules {
    //#region forms/validation/1
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32),
            TextInput::new(Product::price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }
    //#endregion forms/validation/1
}

pub mod require_value {
    //#region forms/validation/2
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .required_if(Order::status, OrderStatus::Shipped),
        ))
    }
    //#endregion forms/validation/2
}

pub mod require_unless {
    //#region forms/validation/required-unless
    use halogen::form::{Form, Select, TextInput};

    use crate::models::{Product, ProductStatus};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            TextInput::new(Product::cost)
                .prefix("$")
                .required_unless(Product::status, ProductStatus::Draft),
        ))
    }
    //#endregion forms/validation/required-unless
}

pub mod require_with {
    //#region forms/validation/required-with
    use halogen::form::{DateTimePicker, Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sale_price).prefix("$"),
            DateTimePicker::new(Product::sale_ends_at).required_with(Product::sale_price),
        ))
    }
    //#endregion forms/validation/required-with
}

pub mod require_without {
    //#region forms/validation/required-without
    use halogen::form::{Form, TextInput, Textarea};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Textarea::new(Product::description),
            TextInput::new(Product::keywords).required_without(Product::description),
        ))
    }
    //#endregion forms/validation/required-without
}

pub mod require_if_accepted {
    //#region forms/validation/required-if-accepted
    use halogen::form::{Form, Textarea, Toggle};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Toggle::new(Order::gift_wrap),
            Textarea::new(Order::notes)
                .label("Gift message")
                .required_if_accepted(Order::gift_wrap),
        ))
    }
    //#endregion forms/validation/required-if-accepted
}

pub mod prohibit_if {
    //#region forms/validation/prohibited-if
    use halogen::form::{DateTimePicker, Form, Select};

    use crate::models::{Order, OrderStatus};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .prohibited_if(Order::status, OrderStatus::Pending),
        ))
    }
    //#endregion forms/validation/prohibited-if
}

pub mod prohibit_unless {
    //#region forms/validation/prohibited-unless
    use halogen::form::{Form, Select, TextInput};

    use crate::models::{Product, ProductStatus};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            TextInput::new(Product::sale_price)
                .prefix("$")
                .prohibited_unless(Product::status, ProductStatus::Active),
        ))
    }
    //#endregion forms/validation/prohibited-unless
}

pub mod prohibit_other {
    //#region forms/validation/prohibits
    use halogen::form::{ColorPicker, FileUpload, Form};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            ColorPicker::new(Category::color).prohibits(Category::image),
            FileUpload::new(Category::image).image(),
        ))
    }
    //#endregion forms/validation/prohibits
}

pub mod differ {
    //#region forms/validation/different
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name),
            TextInput::new(Product::keywords).different(Product::name),
        ))
    }
    //#endregion forms/validation/different
}

pub mod lengths {
    //#region forms/validation/lengths
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).min_length(2).max_length(255),
            TextInput::new(Customer::country).length(2),
        ))
    }
    //#endregion forms/validation/lengths
}

pub mod characters {
    //#region forms/validation/characters
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku).label("SKU").alpha_dash()])
    }
    //#endregion forms/validation/characters
}

pub mod pattern {
    //#region forms/validation/pattern
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .label("SKU")
            .regex(r"^[A-Z]{3}-\d{4}$")])
    }
    //#endregion forms/validation/pattern
}

pub mod slug {
    //#region forms/validation/slug
    use halogen::form::{Derive, Form, TextInput};

    use crate::models::Product;

    const SLUG: &str =
        r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .regex(SLUG)
                .unique(),
        ))
    }
    //#endregion forms/validation/slug
}

pub mod affixes {
    //#region forms/validation/affixes
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .label("SKU")
            .starts_with(["AUD-", "OUT-"])
            .doesnt_end_with(["-TEST"])])
    }
    //#endregion forms/validation/affixes
}

pub mod reserved {
    //#region forms/validation/3
    use halogen::form::{Form, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::slug)
            .required()
            .not_one_of(["cart", "checkout", "search", "admin"])])
    }
    //#endregion forms/validation/3
}

pub mod unique {
    //#region forms/validation/unique
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .label("SKU")
            .required()
            .unique()])
    }
    //#endregion forms/validation/unique
}

pub mod keep_value_unique {
    //#region forms/validation/4
    use halogen::form::{Form, RuleKind, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name)
            .required()
            .max_length(255)
            .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
            .validation_message(
                RuleKind::Unique,
                "A top-level category has this :attribute.",
            )])
    }
    //#endregion forms/validation/4
}

pub mod unique_outside_trash {
    //#region forms/validation/unique-outside-trash
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .label("SKU")
            .required()
            .unique_where(|rule| rule.filter(Product::deleted_at.is_null()))])
    }
    //#endregion forms/validation/unique-outside-trash
}

pub mod unique_in {
    //#region forms/validation/unique-in
    use halogen::form::{Form, TextInput};

    use crate::models::{Customer, User};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::email)
            .email()
            .unique_in(User::email)])
    }
    //#endregion forms/validation/unique-in
}

pub mod unique_in_where {
    //#region forms/validation/unique-in-where
    use halogen::form::{Form, TextInput};

    use crate::models::{Category, Product, ProductStatus};

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::slug)
            .unique_in_where(Product::slug, |rule| {
                rule.filter(Product::status.eq(ProductStatus::Active))
            })])
    }
    //#endregion forms/validation/unique-in-where
}

pub mod exists {
    //#region forms/validation/exists-in
    use halogen::form::{Form, TextInput};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::customer_id)
            .label("Customer number")
            .integer()
            .exists_in(Customer::id)])
    }
    //#endregion forms/validation/exists-in
}

pub mod exists_where {
    //#region forms/validation/exists-in-where
    use halogen::form::{Form, TextInput};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::customer_id)
            .label("Customer number")
            .integer()
            .exists_in_where(Customer::id, |rule| {
                rule.filter(Customer::country.eq("United States"))
            })])
    }
    //#endregion forms/validation/exists-in-where
}

pub mod add_any_other_rule {
    //#region forms/validation/5
    use halogen::form::{Form, TextInput};
    use laravel::validation::Rule;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku).rule(Rule::uppercase())])
    }
    //#endregion forms/validation/5
}

pub mod check_depends_user_record {
    //#region forms/validation/6
    use halogen::form::{Form, Rule, Rules, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                Select::new(Order::status).enum_options().required(),
            ))
        }

        /// Only an admin cancels an order.
        fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
            if user.is_admin() {
                return Rules::new();
            }
            Rules::new()
                .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion forms/validation/6
}

pub mod word_messages {
    //#region forms/validation/7
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .required_if(Order::status, OrderStatus::Shipped)
                .validation_attribute("ship date")
                .validation_message(
                    RuleKind::Required,
                    "A shipped order needs its :attribute.",
                ),
        ))
    }
    //#endregion forms/validation/7
}

pub mod length_message {
    //#region forms/validation/length-message
    use halogen::form::{Form, RuleKind, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .max_length(32)
            .validation_attribute("stock code")
            .validation_message(
                RuleKind::MaxLength,
                "Keep the :attribute within :max characters.",
            )])
    }
    //#endregion forms/validation/length-message
}

pub mod live {
    //#region forms/validation/8
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku)
            .label("SKU")
            .required()
            .unique()
            .live_validation()])
    }
    //#endregion forms/validation/8
}
