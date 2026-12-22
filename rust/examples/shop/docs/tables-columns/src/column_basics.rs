//! The samples of docs/tables/columns.md.

pub mod usage {
    //#region tables/column-basics/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Alignment, ContainerSize, Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::{Customer, CustomerPolicy, Order, User};

    pub struct ReportPolicy;

    #[policy]
    impl ReportPolicy {
        /// What customers spend is the admins' business.
        pub fn view_revenue(user: &User) -> bool {
            user.is_admin()
        }
    }

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required(),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name).sortable().searchable(),
                TextColumn::new(Customer::phone).toggleable_hidden_by_default(),
                TextColumn::new(Customer::country)
                    .sortable()
                    .visible_from(ContainerSize::Md),
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .alignment(Alignment::End)
                    .sortable(),
                TextColumn::sum(Customer::orders, Order::total)
                    .label("Spent")
                    .money("USD")
                    .header_tooltip("Every order's total, shipping included")
                    .visible_for(ReportPolicy::view_revenue),
                TextColumn::new(Customer::created_at)
                    .label("Customer since")
                    .date()
                    .sortable()
                    .toggleable(),
            ))
        }
    }
    //#endregion tables/column-basics/1
}

pub mod label {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                //#region tables/column-basics/2
                TextColumn::count(Customer::orders).label("Orders"),
                //#endregion tables/column-basics/2
            ))
        }
    }
}

pub mod header_tooltip {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            //#region tables/column-basics/3
            TextColumn::new(Order::total)
                .money("USD")
                .header_tooltip("Shipping included"),
            //#endregion tables/column-basics/3
        ))
    }
}

pub mod wrap_header {
    use halogen::form::Form;
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        //#region tables/column-basics/4
        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                TextColumn::count(Customer::orders)
                    .label("Number of orders placed")
                    .width("1%")
                    .wrap_header(),
            ))
        }
        //#endregion tables/column-basics/4
    }
}

pub mod sortable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/column-basics/5
            TextColumn::new(Order::placed_at).date_time().sortable(),
            //#endregion tables/column-basics/5
        ))
    }
}

pub mod searchable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/column-basics/6
            TextColumn::new(Customer::email).searchable(),
            //#endregion tables/column-basics/6
        ))
    }
}

pub mod toggleable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/column-basics/7
            TextColumn::new(Customer::created_at).date().toggleable(),
            //#endregion tables/column-basics/7
        ))
    }
}

pub mod toggleable_hidden_default {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name),
            //#region tables/column-basics/8
            TextColumn::new(Customer::phone).toggleable_hidden_by_default(),
            //#endregion tables/column-basics/8
        ))
    }
}

pub mod visible {
    use crate::models::*;
    use halogen::table::*;
    pub struct ReportPolicy;
    #[laravel::auth::policy]
    impl ReportPolicy {
        pub fn view_revenue(user: &User) -> bool {
            user.is_admin()
        }
    }
    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/column-basics/9
            TextColumn::sum(Customer::orders, Order::total)
                .money("USD")
                .visible_for(ReportPolicy::view_revenue),
            //#endregion tables/column-basics/9
        ))
    }
}

pub mod hidden {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/column-basics/10
            TextColumn::new(Customer::phone).hidden(),
            //#endregion tables/column-basics/10
        ))
    }
}

pub mod visible_2 {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name),
            //#region tables/column-basics/11
            TextColumn::new(Customer::country).visible_from(ContainerSize::Md),
            //#endregion tables/column-basics/11
        ))
    }
}

pub mod alignment {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/column-basics/12
                TextColumn::count(Customer::orders).alignment(Alignment::End),
                //#endregion tables/column-basics/12
            ))
        }
    }
}

pub mod vertical_alignment {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::notes).wrap().width("16rem"),
            //#region tables/column-basics/13
            TextColumn::new(Order::placed_at)
                .date_time()
                .vertical_alignment(VerticalAlignment::Start),
            //#endregion tables/column-basics/13
        ))
    }
}

pub mod width {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::notes).wrap(),
            //#region tables/column-basics/14
            TextColumn::new(Order::number).width("8rem"),
            //#endregion tables/column-basics/14
        ))
    }
}

pub mod grow {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            //#region tables/column-basics/15
            TextColumn::new(Order::notes).line_clamp(2).grow(),
            //#endregion tables/column-basics/15
        ))
    }
}

pub mod sort_nulls {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/column-basics/16
            TextColumn::new(Order::shipped_at)
                .date_time()
                .sortable()
                .sort_nulls(Nulls::First),
            //#endregion tables/column-basics/16
        ))
    }
}

pub mod card_title_card_description {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/column-basics/17
            TextColumn::new(Order::number).card_title(),
            TextColumn::new(Order::shipping_country).card_description(),
            TextColumn::new(Order::status).badge().card_badge(),
            TextColumn::new(Order::total).money("USD").card_meta(),
            //#endregion tables/column-basics/17
        ))
    }
}

pub mod url_with {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/column-basics/18
            TextColumn::new(Customer::email).url_with(|customer: &Customer| {
                Some(format!("mailto:{}", customer.email))
            }),
            //#endregion tables/column-basics/18
        ))
    }
}

pub mod url_to_related {
    use crate::models::{Customer, Order, OrderPolicy};
    use halogen::form::Form;
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                //#region tables/column-basics/19
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .url_to_related()
                    .open_url_in_new_tab(),
                //#endregion tables/column-basics/19
            ))
        }
    }
}

pub mod peek {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/column-basics/peek
            TextColumn::relationship(Order::customer, Customer::name).peek_with(
                |customer| {
                    customer
                        .entry(Customer::email)
                        .entry(Customer::phone)
                        .entry(Customer::country)
                },
            ),
            //#endregion tables/column-basics/peek
        ))
    }
}
