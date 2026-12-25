//! The samples of docs/tables/layout.md.

pub mod empty_state;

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
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::status).toggleable(),
            TextColumn::new(Order::total).money("USD").toggleable(),
        ))
    }
    //#endregion tables/layout/4
}

pub mod group_alignment {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/layout/column-group-alignment
        table.column_group(
            ColumnGroup::new(
                "Fulfilment and delivery",
                (
                    TextColumn::new(Order::shipping_country).label("Ships to"),
                    TextColumn::new(Order::shipped_at)
                        .date()
                        .placeholder("Not yet"),
                ),
            )
            .alignment(Alignment::Start)
            .wrap_header(),
        )
        //#endregion tables/layout/column-group-alignment
    }
}

pub mod heading {
    //#region tables/layout/heading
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
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .heading("Stock count")
                .description("Compare each shelf with these numbers.")
                .columns((
                    TextColumn::new(Product::name),
                    TextColumn::new(Product::stock),
                ))
        }
    }
    //#endregion tables/layout/heading
}

pub mod striped {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/striped
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .striped()
        //#endregion tables/layout/striped
    }
}

pub mod column_borders {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/column-borders
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .column_borders()
        //#endregion tables/layout/column-borders
    }
}

pub mod record_color {
    //#region tables/layout/5
    use halogen::Color;
    use halogen::table::{Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .record_color_with(|product: &Product| {
                (product.stock < 30).then_some(Color::Danger)
            })
    }
    //#endregion tables/layout/5
}

pub mod density {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/density
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .density(TableDensity::Comfortable)
        //#endregion tables/layout/density
    }
}

pub mod record_actions_position {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/record-actions-position
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .record_actions_position(RecordActionsPosition::BeforeColumns)
        //#endregion tables/layout/record-actions-position
    }
}

pub mod record_url {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/record-url
        table
            .columns((TextColumn::new(Product::name),))
            .record_url_with(|product: &Product| {
                (product.status == ProductStatus::Active)
                    .then(|| format!("/products/{}", product.slug))
            })
        //#endregion tables/layout/record-url
    }
}

pub mod without_record_url {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/without-record-url
        table
            .columns((TextColumn::new(Product::name),))
            .without_record_url()
        //#endregion tables/layout/without-record-url
    }
}

pub mod record_click {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/layout/record-click
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .record_click(RecordClick::Preview)
        //#endregion tables/layout/record-click
    }
}

pub mod record_click_select {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/layout/record-click-select
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .record_click(RecordClick::Select)
        //#endregion tables/layout/record-click-select
    }
}

pub mod expand {
    //#region tables/layout/expand
    use halogen::entries::{Infolist, TextEntry};
    use halogen::table::{RecordClick, Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .expand(
                Infolist::new()
                    .components((TextEntry::new(Order::notes).label("Delivery note"),)),
            )
            .expand_single()
            .record_click(RecordClick::Expand)
    }
    //#endregion tables/layout/expand
}

pub mod without_stacked {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/without-stacked-on-mobile
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::price).money("USD"),
                TextColumn::new(Product::stock),
            ))
            .without_stacked_on_mobile()
        //#endregion tables/layout/without-stacked-on-mobile
    }
}

pub mod split {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/split
        table.columns_layout((Split::new((
            TextColumn::new(Product::name)
                .weight(FontWeight::SemiBold)
                .grow(),
            TextColumn::new(Product::price).money("USD"),
        ))
        .from(ContainerSize::Xs),))
        //#endregion tables/layout/split
    }
}

pub mod stack {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/stack
        table.columns_layout((Split::new((
            Stack::new((
                TextColumn::new(Product::name).weight(FontWeight::SemiBold),
                TextColumn::new(Product::sku).label("SKU"),
            )),
            Stack::new((
                TextColumn::new(Product::price).money("USD"),
                TextColumn::new(Product::stock).suffix(" units"),
            ))
            .alignment(Alignment::End),
        )),))
        //#endregion tables/layout/stack
    }
}

pub mod panel {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/panel
        table.columns_layout((
            TextColumn::new(Product::name).weight(FontWeight::SemiBold),
            CollapsiblePanel::new((
                TextColumn::new(Product::sku).label("SKU"),
                TextColumn::new(Product::stock).suffix(" units"),
            ))
            .collapsed(),
        ))
        //#endregion tables/layout/panel
    }
}

pub mod content_grid {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/content-grid
        table
            .columns_layout((
                TextColumn::new(Product::name).weight(FontWeight::SemiBold),
                TextColumn::new(Product::price).money("USD"),
            ))
            .content_grid(2)
        //#endregion tables/layout/content-grid
    }
}

pub mod responsive_content_grid {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/responsive-content-grid
        table
            .columns_layout((
                TextColumn::new(Product::name).weight(FontWeight::SemiBold),
                TextColumn::new(Product::price).money("USD"),
            ))
            .content_grid(
                Responsive::new(1)
                    .from(ContainerSize::Md, 2)
                    .from(ContainerSize::Xl, 3),
            )
        //#endregion tables/layout/responsive-content-grid
    }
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
