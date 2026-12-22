//! The samples of docs/tables/layout.md.

pub mod empty_state;

pub mod choose_card_shows {
    //#region tables/layout/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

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
            table.columns((
                TextColumn::new(Order::number).prefix("#").card_title(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .card_description(),
                TextColumn::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .card_badge(),
                TextColumn::new(Order::total).money("USD").card_meta(),
                TextColumn::new(Order::placed_at).since().card_meta(),
                TextColumn::new(Order::shipping_country),
            ))
        }
    }
    //#endregion tables/layout/1
}

pub mod lay_records_out_cards {
    //#region tables/layout/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{
        CollapsiblePanel, ContainerSize, FontWeight, ImageColumn, Responsive, Split,
        Stack, Table, TextColumn,
    };

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns_layout((
                    ImageColumn::new(Product::images)
                        .decorative()
                        .disk("public")
                        .stacked()
                        .limit(3),
                    Split::new((
                        Stack::new((
                            TextColumn::new(Product::name)
                                .weight(FontWeight::SemiBold)
                                .sortable()
                                .searchable(),
                            TextColumn::relationship(Product::category, Category::name)
                                .label("Category"),
                        )),
                        TextColumn::new(Product::price).money("USD").sortable(),
                    ))
                    .from(ContainerSize::Xs),
                    CollapsiblePanel::new((TextColumn::new(Product::sku).label("SKU"),))
                        .collapsed(),
                ))
                .content_grid(
                    Responsive::new(1)
                        .from(ContainerSize::Xl3, 2)
                        .from(ContainerSize::Xl5, 3),
                )
        }
    }
    //#endregion tables/layout/2
}

pub mod head_columns_together {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/layout/3
        table.column_group(ColumnGroup::new(
            "Fulfilment",
            (
                TextColumn::new(Order::shipping_country).label("Ships to"),
                TextColumn::new(Order::shipped_at)
                    .date_time()
                    .placeholder("Not yet"),
            ),
        ))
        //#endregion tables/layout/3
    }
}

pub mod let_users_arrange_columns {
    //#region tables/layout/4
    use halogen::table::{ColumnManagerLayout, Table, TableDensity, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::status).toggleable(),
                TextColumn::new(Order::total).money("USD").toggleable(),
            ))
            .column_manager_layout(ColumnManagerLayout::Modal)
            .column_manager_columns(2)
            .density(TableDensity::Comfortable)
    }
    //#endregion tables/layout/4
}

pub mod shade_border_tint_rows {
    //#region tables/layout/5
    use halogen::Color;
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .striped()
            .record_color_with(|product: &Product| {
                (product.stock < 30).then_some(Color::Danger)
            })
    }
    //#endregion tables/layout/5
}

pub mod make_table_read_only {
    //#region tables/layout/6
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::{Product, ProductPolicy, User};

    pub struct CatalogPolicy;

    #[policy]
    impl CatalogPolicy {
        /// The staff read the catalog; only admins change it.
        pub fn reads_only(user: &User) -> bool {
            !user.is_admin()
        }
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .read_only_for(CatalogPolicy::reads_only)
        }
    }
    //#endregion tables/layout/6
}
