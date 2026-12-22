//! The samples of docs/tables/filters.md.

pub mod keep_filters_behind_filters {
    use crate::models::*;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/filter-layout-1
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::Modal)
        //#endregion tables/filters/filter-layout-1
    }
}

pub mod put_filters_beside_list {
    use crate::models::*;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/filter-layout-2
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::BeforeContentCollapsible)
        //#endregion tables/filters/filter-layout-2
    }
}

pub mod choose_filters_apply {
    use crate::models::*;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/filter-layout-3
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .defer_filters()
        //#endregion tables/filters/filter-layout-3
    }
}

pub mod without_deferred_filters {
    use crate::models::*;
    use halogen::table::{DateFilter, SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/without-deferred-filters
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
            ))
            .without_deferred_filters()
        //#endregion tables/filters/without-deferred-filters
    }
}

pub mod form_columns {
    use crate::models::*;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
    };
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/form-columns
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .filters_form_columns(3)
        //#endregion tables/filters/form-columns
    }
}

pub mod arrange_filters_columns {
    use crate::models::*;
    use halogen::table::{
        ContainerSize, DateFilter, FiltersLayout, Responsive, SelectFilter, Table,
        TernaryFilter, TextColumn,
    };
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/filter-layout-4
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .filters_form_columns(
                Responsive::new(1)
                    .from(ContainerSize::Sm, 2)
                    .from(ContainerSize::Lg, 3),
            )
        //#endregion tables/filters/filter-layout-4
    }
}

pub mod size_popover_modal {
    use crate::models::*;
    use halogen::table::{
        DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn, Width,
    };
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/filter-layout-5
        table
            .columns((TextColumn::new(Order::number),))
            .filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::Modal)
            .filters_form_width(Width::ThreeExtraLarge)
            .filters_form_max_height("70vh")
        //#endregion tables/filters/filter-layout-5
    }
}

pub mod group_filters_grids_sections {
    use crate::models::*;
    use halogen::table::{
        FiltersGrid, FiltersLayout, FiltersSection, SelectFilter, Table, TernaryFilter,
        TextColumn,
    };
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/filters/filter-layout-6
        table
            .columns((TextColumn::new(Product::name),))
            .filters((
                SelectFilter::new(Product::status).enum_options(),
                TernaryFilter::new(Product::featured),
                TernaryFilter::new(Product::sale_price).label("On sale"),
                TernaryFilter::new(Product::manual).label("Has a manual"),
            ))
            .filters_layout(FiltersLayout::Modal)
            .filters_form_schema((
                FiltersGrid::new(2).filters(["status", "featured"]),
                FiltersSection::new("Store page")
                    .description("What customers see beside the photos.")
                    .columns(2)
                    .collapsible()
                    .filters(["sale_price", "manual"]),
            ))
        //#endregion tables/filters/filter-layout-6
    }
}
