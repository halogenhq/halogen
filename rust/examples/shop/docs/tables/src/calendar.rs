//! The samples of docs/tables/calendar.md.

pub mod show_shipments_on_a_calendar {
    //#region tables/calendar/1
    use halogen::form::{DateTimePicker, Form};
    use halogen::table::{Calendar, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((DateTimePicker::new(Order::shipped_at),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number),
                    TextColumn::new(Order::shipped_at).date_time(),
                ))
                .calendar(Calendar::new(Order::shipped_at))
        }
    }
    //#endregion tables/calendar/1
}

pub mod keep_records_in_place {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/calendar/2
        table.calendar(
            Calendar::new(Order::placed_at)
                .default_view(CalendarView::Week)
                .without_moves(),
        )
        //#endregion tables/calendar/2
    }
}

pub mod put_a_calendar_on_a_dashboard {
    use super::show_shipments_on_a_calendar::OrderResource;
    //#region tables/calendar/3
    use halogen::widgets::{CalendarView, CalendarWidget, Context, Widget};

    use crate::models::User;

    /// The month's shipments, day by day.
    #[derive(Widget)]
    pub struct Shipments;

    impl Widget for Shipments {
        type User = User;
        type Filters = ();
        type Content = CalendarWidget<OrderResource>;

        const HEADING: Option<&'static str> = Some("Shipments");

        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<CalendarWidget<OrderResource>> {
            Ok(CalendarWidget::new().view(CalendarView::Agenda))
        }
    }
    //#endregion tables/calendar/3
}
