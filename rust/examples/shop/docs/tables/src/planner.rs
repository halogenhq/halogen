//! The samples of docs/tables/planner.md.

pub mod show_sales_by_category {
    //#region tables/planner/1
    use halogen::form::{DateTimePicker, Form, Select};
    use halogen::table::{Planner, PlannerView, Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                Select::relationship(Product::category_id, Category::name).required(),
                DateTimePicker::new(Product::sale_starts_at),
                DateTimePicker::new(Product::sale_ends_at),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((
                    TextColumn::new(Product::name),
                    TextColumn::new(Product::sale_starts_at).date_time(),
                ))
                .planner(
                    Planner::new(Product::sale_starts_at)
                        .end(Product::sale_ends_at)
                        .relationship(Product::category_id, Category::name)
                        .default_view(PlannerView::Week),
                )
        }
    }
    //#endregion tables/planner/1
}

pub mod show_more_rows {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/planner/options-limit
        table.planner(
            Planner::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .relationship(Product::category_id, Category::name)
                .options_limit(100),
        )
        //#endregion tables/planner/options-limit
    }
}

pub mod open_on_the_month {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/planner/default-view
        table.planner(
            Planner::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .relationship(Product::category_id, Category::name)
                .default_view(PlannerView::Month),
        )
        //#endregion tables/planner/default-view
    }
}

pub mod show_the_opening_hours {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/planner/hours
        use laravel::time::civil::time;

        table.planner(
            Planner::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .relationship(Product::category_id, Category::name)
                .hours(time(8, 0, 0, 0), time(18, 0, 0, 0)),
        )
        //#endregion tables/planner/hours
    }
}

pub mod shade_the_week_after_a_sale {
    //#region tables/planner/unavailable
    use halogen::table::{Planner, PlannerView, Table, TextColumn};
    use laravel::time::{Timestamp, ToSpan};

    use crate::models::{Category, Product};

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)]).planner(
            Planner::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .relationship(Product::category_id, Category::name)
                .default_view(PlannerView::Month)
                .unavailable_with(rest_after_sales),
        )
    }

    /// The week after each sale, when its category has no other.
    async fn rest_after_sales(
        categories: Vec<i64>,
        from: Timestamp,
        until: Timestamp,
    ) -> laravel::Result<Vec<(i64, Timestamp, Timestamp)>> {
        let week = (7 * 24).hours();
        let products = Product::query()
            .filter(Product::category_id.is_in(categories))
            .filter(Product::sale_ends_at.gt(from - week))
            .filter(Product::sale_ends_at.lt(until))
            .get()
            .await?;
        Ok(products
            .iter()
            .filter_map(|product| {
                let ended = product.sale_ends_at?;
                Some((product.category_id, ended, ended + week))
            })
            .collect())
    }
    //#endregion tables/planner/unavailable
}

pub mod keep_records_in_place {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/planner/without-moves
        table.planner(
            Planner::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .relationship(Product::category_id, Category::name)
                .without_moves(),
        )
        //#endregion tables/planner/without-moves
    }
}

pub mod put_a_planner_on_a_dashboard {
    use super::show_sales_by_category::ProductResource;
    //#region tables/planner/widget
    use halogen::widgets::{Context, PlannerView, PlannerWidget, Widget};

    use crate::models::User;

    /// The month's sales, in a row for each category.
    #[derive(Widget)]
    pub struct SalesByCategory;

    impl Widget for SalesByCategory {
        type User = User;
        type Filters = ();
        type Content = PlannerWidget<ProductResource>;

        const HEADING: Option<&'static str> = Some("Sales by category");

        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<PlannerWidget<ProductResource>> {
            Ok(PlannerWidget::new().view(PlannerView::Month))
        }
    }
    //#endregion tables/planner/widget
}
