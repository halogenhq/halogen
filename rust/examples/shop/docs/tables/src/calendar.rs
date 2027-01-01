//! The samples of docs/tables/calendar.md.

pub mod show_sales_on_a_calendar {
    //#region tables/calendar/1
    use halogen::form::{DateTimePicker, Form};
    use halogen::table::{Calendar, Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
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
                .calendar(Calendar::new(Product::sale_starts_at))
        }
    }
    //#endregion tables/calendar/1
}

pub mod show_how_long_a_record_takes {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/calendar/end
        table.calendar(Calendar::new(Product::sale_starts_at).end(Product::sale_ends_at))
        //#endregion tables/calendar/end
    }
}

pub mod name_the_records {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/calendar/title
        table.calendar(
            Calendar::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .title(Product::sku),
        )
        //#endregion tables/calendar/title
    }
}

pub mod color_the_records {
    use crate::models::*;
    use halogen::Color;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/calendar/color
        table.calendar(
            Calendar::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .color(Color::Success),
        )
        //#endregion tables/calendar/color
    }
}

pub mod color_each_record {
    use crate::models::*;
    use halogen::Color;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns([TextColumn::new(Product::name)]);
        //#region tables/calendar/color-with
        table.calendar(
            Calendar::new(Product::sale_starts_at)
                .end(Product::sale_ends_at)
                .title(Product::sku)
                .color_with(|product: &Product| match product.sku.split('-').next() {
                    Some("AUD") => Some(Color::Info),
                    Some("BAG") => Some(Color::Success),
                    _ => None,
                }),
        )
        //#endregion tables/calendar/color-with
    }
}

pub mod open_on_the_week {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        let table = table.columns([TextColumn::new(Order::number)]);
        //#region tables/calendar/default-view
        table.calendar(Calendar::new(Order::placed_at).default_view(CalendarView::Week))
        //#endregion tables/calendar/default-view
    }
}

pub mod keep_records_in_place {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/calendar/without-moves
        table.calendar(Calendar::new(Order::placed_at).without_moves())
        //#endregion tables/calendar/without-moves
    }
}

pub mod put_a_calendar_on_a_dashboard {
    use super::show_sales_on_a_calendar::ProductResource;
    //#region tables/calendar/widget
    use halogen::widgets::{CalendarView, CalendarWidget, Context, Widget};

    use crate::models::User;

    /// The month's sales, day by day.
    #[derive(Widget)]
    pub struct Sales;

    impl Widget for Sales {
        type User = User;
        type Filters = ();
        type Content = CalendarWidget<ProductResource>;

        const HEADING: Option<&'static str> = Some("Sales");

        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<CalendarWidget<ProductResource>> {
            Ok(CalendarWidget::new().view(CalendarView::Agenda))
        }
    }
    //#endregion tables/calendar/widget
}
