//! The samples of docs/forms/validation.md.

pub mod validation_rules;

pub mod add_rules_field {
    //#region forms/validation/1
    use halogen::form::{Derive, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    /// What `Derive::Slug` writes: lowercase letters, marks and digits of any script,
    /// between single dashes.
    const SLUG: &str =
        r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug)
                    .derive_from(Product::name, Derive::Slug)
                    .required()
                    .max_length(255)
                    .regex(SLUG)
                    .unique(),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .alpha_dash()
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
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

pub mod text_rules {
    //#region forms/validation/3
    use halogen::form::{Form, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::slug)
            .required()
            .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
            .not_one_of(["cart", "checkout", "search", "admin"]),))
    }
    //#endregion forms/validation/3
}

pub mod keep_value_unique {
    //#region forms/validation/4
    use halogen::form::{Form, RuleKind, TextInput};

    use crate::models::Category;

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name)
            .required()
            .max_length(255)
            .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
            .validation_message(
                RuleKind::Unique,
                "A top-level category has this :attribute.",
            ),))
    }
    //#endregion forms/validation/4
}

pub mod add_any_other_rule {
    //#region forms/validation/5
    use halogen::form::{Form, TextInput};
    use laravel::validation::Rule;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku).rule(Rule::uppercase()),))
    }
    //#endregion forms/validation/5
}

pub mod check_depends_user_record {
    //#region forms/validation/6
    use halogen::HasOptions;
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
                Select::new(Order::status)
                    .options(OrderStatus::options())
                    .required(),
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
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/validation/6
}

pub mod word_messages {
    //#region forms/validation/7
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    fn form(form: Form<Order>) -> Form<Order> {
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

pub mod validate_field_user_leaves {
    //#region forms/validation/8
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku)
            .required()
            .max_length(32)
            .unique()
            .live_validation(),))
    }
    //#endregion forms/validation/8
}
