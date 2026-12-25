//! The samples of docs/forms/toggle-buttons.md.

pub mod options_1 {
    //#region forms/checkbox-list/toggle-buttons-3
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                ToggleButtons::new(Order::status).options(OrderStatus::options()),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion forms/checkbox-list/toggle-buttons-3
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
    use crate::models::{Product, ProductStatus};
    use halogen::form::{Form, ToggleButtons};
    use halogen::{HasColor, HasOptions};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-6
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .colors(ProductStatus::colors()),
            //#endregion forms/checkbox-list/toggle-buttons-6
        ))
    }
}

pub mod icons {
    use crate::models::{Product, ProductStatus};
    use halogen::form::{Form, ToggleButtons};
    use halogen::{HasIcon, HasOptions};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-7
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .icons(ProductStatus::icons()),
            //#endregion forms/checkbox-list/toggle-buttons-7
        ))
    }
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
    use crate::models::{Product, ProductStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-10
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .grouped(),
            //#endregion forms/checkbox-list/toggle-buttons-10
        ))
    }
}

pub mod columns {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-11
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .columns(2),
            //#endregion forms/checkbox-list/toggle-buttons-11
        ))
    }
}

pub mod grid_direction {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, GridDirection, ToggleButtons};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-12
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .columns(2)
                .grid_direction(GridDirection::Column),
            //#endregion forms/checkbox-list/toggle-buttons-12
        ))
    }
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
                .size(ActionSize::Large),
            //#endregion forms/checkbox-list/toggle-buttons-13
        ))
    }
}

pub mod full_width {
    use crate::models::{Product, ProductStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-14
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .full_width(),
            //#endregion forms/checkbox-list/toggle-buttons-14
        ))
    }
}

pub mod default {
    use crate::models::{Product, ProductStatus};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-default
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .default(ProductStatus::Draft),
            //#endregion forms/checkbox-list/toggle-buttons-default
        ))
    }
}

pub mod default_with {
    use crate::models::{Product, ProductStatus, User};
    use halogen::HasOptions;
    use halogen::form::{Form, ToggleButtons};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/checkbox-list/toggle-buttons-default-with
            // The owner publishes a product at once, and the staff leave it for review.
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .default_with(|user: &User| {
                    if user.is_admin() {
                        ProductStatus::Active
                    } else {
                        ProductStatus::Draft
                    }
                }),
            //#endregion forms/checkbox-list/toggle-buttons-default-with
        ))
    }
}
