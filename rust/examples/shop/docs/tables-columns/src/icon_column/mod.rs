//! The samples of docs/tables/icon-column.md.

pub mod color_column;
pub mod image_column;
pub mod progress_column;
pub mod sparkline_column;

pub mod usage {
    use halogen::form::{Form, TextInput};
    use halogen::table::{IconColumn, Table};
    use halogen::{HasColor, HasIcon};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                //#region tables/icon-column/1
                IconColumn::new(Order::status)
                    .icons(OrderStatus::icons())
                    .colors(OrderStatus::colors()),
                //#endregion tables/icon-column/1
            ))
        }
    }
}

pub mod icons {
    //#region tables/icon-column/3
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{IconColumn, Table};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((IconColumn::new(Order::status).icons([
                (OrderStatus::Pending, Icon::Clock),
                (OrderStatus::Shipped, Icon::Truck),
                (OrderStatus::Processing, Icon::Package),
            ]),))
        }
    }
    //#endregion tables/icon-column/3
}

pub mod colors {
    use halogen::form::Form;
    use halogen::table::{IconColumn, Table};
    use halogen::{Color, HasIcon};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                //#region tables/icon-column/4
                IconColumn::new(Order::status)
                    .icons(OrderStatus::icons())
                    .colors([(OrderStatus::Pending, Color::Warning)]),
                //#endregion tables/icon-column/4
            ))
        }
    }
}

pub mod size {
    use crate::models::{Order, OrderStatus};
    use halogen::HasIcon;
    use halogen::table::{IconColumn, IconSize, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/icon-column/5
            IconColumn::new(Order::status)
                .icons(OrderStatus::icons())
                .size(IconSize::Small),
            //#endregion tables/icon-column/5
        ))
    }
}

pub mod boolean {
    use crate::models::Product;
    use halogen::table::{IconColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/6
            IconColumn::new(Product::featured).boolean(),
            //#endregion tables/icon-column/6
        ))
    }
}

pub mod true_icon {
    //#region tables/icon-column/7
    use halogen::Icon;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).true_icon(Icon::Star),))
    }
    //#endregion tables/icon-column/7
}

pub mod false_icon {
    //#region tables/icon-column/8
    use halogen::Icon;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).false_icon(Icon::Minus),))
    }
    //#endregion tables/icon-column/8
}

pub mod true_color {
    //#region tables/icon-column/9
    use halogen::Color;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).true_color(Color::Warning),))
    }
    //#endregion tables/icon-column/9
}

pub mod false_color {
    //#region tables/icon-column/10
    use halogen::Color;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).false_color(Color::Danger),))
    }
    //#endregion tables/icon-column/10
}

pub mod icon {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{IconColumn, Table};
    use halogen::{HasIcon, Icon};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/icon-column/11
            // An order that waits on a note from the customer shows a speech bubble.
            IconColumn::new(Order::status)
                .icons(OrderStatus::icons())
                .icon_with(|order: &Order| {
                    (order.status.is_open() && order.notes.is_some())
                        .then_some(Icon::MessageSquare)
                }),
            //#endregion tables/icon-column/11
        ))
    }
}

pub mod color {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{IconColumn, Table};
    use halogen::{Color, HasColor, HasIcon};
    use laravel::time::ToSpan;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/icon-column/12
            // An open order placed more than two days ago turns red.
            IconColumn::new(Order::status)
                .icons(OrderStatus::icons())
                .colors(OrderStatus::colors())
                .color_with(|order: &Order| {
                    let overdue = (laravel::now() - 48.hours()).timestamp();
                    (order.status.is_open() && order.placed_at < overdue)
                        .then_some(Color::Danger)
                }),
            //#endregion tables/icon-column/12
        ))
    }
}

pub mod tooltip {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{IconColumn, Table};
    use halogen::{HasIcon, HasLabel};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/icon-column/13
            IconColumn::new(Order::status)
                .icons(OrderStatus::icons())
                .tooltip_with(|order: &Order| order.status.label().text()),
            //#endregion tables/icon-column/13
        ))
    }
}

pub mod sortable {
    //#region tables/icon-column/14
    use halogen::HasIcon;
    use halogen::table::{IconColumn, Table};

    use crate::models::{Order, OrderStatus};

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((IconColumn::new(Order::status)
            .icons(OrderStatus::icons())
            .sortable(),))
    }
    //#endregion tables/icon-column/14
}

pub mod iconcolumnlist {
    use halogen::HasIcon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{IconColumn, IconSize, Table};

    use crate::models::{ContactChannel, Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                //#region tables/icon-column/15
                IconColumn::list(Customer::contact_channels)
                    .label("Reach by")
                    .icons(ContactChannel::icons())
                    .size(IconSize::Small),
                //#endregion tables/icon-column/15
            ))
        }
    }
}

pub mod wrap {
    //#region tables/icon-column/16
    use halogen::HasIcon;
    use halogen::table::{IconColumn, IconSize, Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name),
            IconColumn::list(Customer::contact_channels)
                .label("Via")
                .icons(ContactChannel::icons())
                .size(IconSize::TwoExtraLarge)
                .width("1%")
                .wrap(),
        ))
    }
    //#endregion tables/icon-column/16
}

pub mod iconcolumnexists {
    use halogen::form::Form;
    use halogen::table::{IconColumn, Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/icon-column/17
                IconColumn::exists(Customer::orders).label("Has ordered"),
                //#endregion tables/icon-column/17
            ))
        }
    }
}

pub mod labels {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/labels
            IconColumn::new(Product::featured)
                .boolean()
                .labels([(true, "Featured"), (false, "Standard")]),
            //#endregion tables/icon-column/labels
        ))
    }
}

pub mod icon_only {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/icon-only
            IconColumn::new(Product::featured)
                .boolean()
                .labels([(true, "Featured"), (false, "Standard")])
                .icon_only(),
            //#endregion tables/icon-column/icon-only
        ))
    }
}

pub mod stored {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            //#region tables/icon-column/stored
            IconColumn::new(Category::icon),
            TextColumn::new(Category::name),
            //#endregion tables/icon-column/stored
        ))
    }
}
