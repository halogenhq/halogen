//! The samples of docs/forms/checkbox-list.md.

pub mod usage {
    //#region forms/checkbox-list/toggle-buttons-1
    use halogen::form::{Derive, Form, Select, TextInput, ToggleButtons};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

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
                    .unique(),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                Select::tree(Product::category_id, Category::name, Category::parent_id)
                    .required(),
                ToggleButtons::new(Product::status)
                    .options(ProductStatus::options())
                    .colors(ProductStatus::colors())
                    .icons(ProductStatus::icons())
                    .default(ProductStatus::Draft)
                    .grouped(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/checkbox-list/toggle-buttons-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod options_1 {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-3
            ToggleButtons::new(Order::status).options(OrderStatus::options()),
            //#endregion forms/checkbox-list/toggle-buttons-3
        ))
    }
}

pub mod boolean {
    use crate::models::Order;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-4
            ToggleButtons::new(Order::gift_wrap).boolean().grouped(),
            //#endregion forms/checkbox-list/toggle-buttons-4
        ))
    }
}

pub mod multiple {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{Form, ToggleButtons};
    use halogen::{HasIcon, HasOptions};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-5
            ToggleButtons::new(Customer::newsletters)
                .options(Newsletter::options())
                .icons(Newsletter::icons())
                .multiple(),
            //#endregion forms/checkbox-list/toggle-buttons-5
        ))
    }
}

pub mod colors {
    //#region forms/checkbox-list/toggle-buttons-6
    use halogen::form::*;
    use halogen::{HasColor, HasOptions};

    use crate::models::Product;
    use crate::models::ProductStatus;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((ToggleButtons::new(Product::status)
            .options(ProductStatus::options())
            .colors(ProductStatus::colors()),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-6
}

pub mod icons {
    //#region forms/checkbox-list/toggle-buttons-7
    use halogen::form::*;
    use halogen::{HasIcon, HasOptions};

    use crate::models::Product;
    use crate::models::ProductStatus;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((ToggleButtons::new(Product::status)
            .options(ProductStatus::options())
            .icons(ProductStatus::icons()),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-7
}

pub mod hidden_button_labels {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{Form, ToggleButtons};
    use halogen::{HasDescription, HasIcon, HasOptions};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-8
            ToggleButtons::new(Customer::newsletters)
                .options(Newsletter::options())
                .icons(Newsletter::icons())
                .tooltips(Newsletter::descriptions())
                .hidden_button_labels()
                .multiple(),
            //#endregion forms/checkbox-list/toggle-buttons-8
        ))
    }
}

pub mod disabled_options {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-9
            // The carrier's tracking marks an order delivered, never the team.
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .disabled_options_with(|status: &str| status == "delivered"),
            //#endregion forms/checkbox-list/toggle-buttons-9
        ))
    }
}

pub mod grouped {
    //#region forms/checkbox-list/toggle-buttons-10
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Product;
    use crate::models::ProductStatus;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((ToggleButtons::new(Product::status)
            .options(ProductStatus::options())
            .grouped(),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-10
}

pub mod columns {
    //#region forms/checkbox-list/toggle-buttons-11
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((ToggleButtons::new(Order::status)
            .options(OrderStatus::options())
            .columns(2),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-11
}

pub mod grid_direction {
    //#region forms/checkbox-list/toggle-buttons-12
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((ToggleButtons::new(Order::status)
            .options(OrderStatus::options())
            .columns(2)
            .grid_direction(GridDirection::Column),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-12
}

pub mod size {
    use crate::models::{Product, ProductStatus};
    use halogen::HasOptions;
    use halogen::form::{ActionSize, Form, ToggleButtons};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-13
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .size(ActionSize::Large)
                .full_width(),
            //#endregion forms/checkbox-list/toggle-buttons-13
        ))
    }
}

pub mod full_width {
    //#region forms/checkbox-list/toggle-buttons-14
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Product;
    use crate::models::ProductStatus;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((ToggleButtons::new(Product::status)
            .options(ProductStatus::options())
            .full_width(),))
    }
    //#endregion forms/checkbox-list/toggle-buttons-14
}
