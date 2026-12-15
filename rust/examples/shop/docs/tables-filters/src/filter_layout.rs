//! The samples of docs/rust/tables/filter-layout.md.

pub mod keep_filters_behind_filters {
    //#region tables/filter-layout/1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{FiltersLayout, SelectFilter, Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters((
                    SelectFilter::new(Product::status).options(ProductStatus::options()),
                    SelectFilter::relationship(Product::category, Category::name)
                        .label("Category"),
                ))
                .filters_layout(FiltersLayout::Dropdown)
        }
    }
    //#endregion tables/filter-layout/1
}

pub mod put_filters_beside_list {
    //#region tables/filter-layout/2
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };

    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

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
            table
                .columns((TextColumn::new(Order::number).searchable(),))
                .filters((
                    SelectFilter::new(Order::status)
                        .options(OrderStatus::options())
                        .multiple(),
                    SelectFilter::relationship(Order::customer, Customer::name)
                        .searchable(),
                    DateFilter::new(Order::placed_at).label("Placed"),
                    TernaryFilter::new(Order::shipped_at).label("Shipped"),
                ))
                .filters_layout(FiltersLayout::BeforeContentCollapsible)
        }
    }
    //#endregion tables/filter-layout/2
}

pub mod choose_filters_apply {
    //#region tables/filter-layout/3
    use halogen::HasOptions;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).options(OrderStatus::options()),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .defer_filters()
    }
    //#endregion tables/filter-layout/3
}

pub mod arrange_filters_columns {
    //#region tables/filter-layout/4
    use halogen::HasOptions;
    use halogen::table::{
        ContainerSize, DateFilter, FiltersLayout, Responsive, SelectFilter, Table,
        TernaryFilter, TextColumn,
    };

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).options(OrderStatus::options()),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .filters_form_columns(
                Responsive::new(1)
                    .from(ContainerSize::Sm, 2)
                    .from(ContainerSize::Lg, 4),
            )
    }
    //#endregion tables/filter-layout/4
}

pub mod size_popover_modal {
    //#region tables/filter-layout/5
    use halogen::HasOptions;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn, Width,
    };

    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).options(OrderStatus::options()),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::Modal)
            .filters_form_width(Width::ThreeExtraLarge)
            .filters_form_max_height("70vh")
    }
    //#endregion tables/filter-layout/5
}

pub mod group_filters_grids_sections {
    //#region tables/filter-layout/6
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{
        FilterValue, FiltersGrid, FiltersLayout, FiltersSection, QueryFilter,
        SelectFilter, Table, TernaryFilter, TextColumn, Width,
    };
    use laravel::db::Builder;

    use crate::models::{Category, Product, ProductPolicy, ProductStatus, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters((
                    SelectFilter::new(Product::status).options(ProductStatus::options()),
                    SelectFilter::relationship(Product::category, Category::name)
                        .label("Category"),
                    TernaryFilter::new(Product::featured),
                    QueryFilter::new("low_stock").label("Low stock").toggle(),
                ))
                .filters_layout(FiltersLayout::Modal)
                .filters_form_width(Width::TwoExtraLarge)
                .filters_form_schema((
                    FiltersGrid::new(3).filters(["status", "category", "featured"]),
                    FiltersSection::new("Inventory")
                        .description("Reordered below 10 units.")
                        .collapsible()
                        .filters(["low_stock"]),
                ))
        }

        #[filter("low_stock")]
        fn low_stock(
            query: Builder<Product>,
            _user: &User,
            _value: &FilterValue,
        ) -> Builder<Product> {
            query.filter(Product::stock.lt(10))
        }
    }
    //#endregion tables/filter-layout/6
}
