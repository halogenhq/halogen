use app::*;
//#region upgrade/0-4/query-closures-before
use halogen::form::{Form, TextInput};
use halogen::table::{
    FilterValue, QueryFilter, Sort, SortDirection, Tab, Table, TextColumn,
};
use laravel::db::{Builder, Direction, expr};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters([QueryFilter::new("to_ship").toggle()])
            .tabs([Tab::new("all"), Tab::new("late").query("late")])
            .search_by("order_number")
            .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)])
    }

    #[filter("to_ship")]
    fn to_ship(
        query: Builder<Order>,
        _user: &User,
        _value: &FilterValue,
    ) -> Builder<Order> {
        query.filter(Order::shipped_at.is_null())
    }

    #[tab("late")]
    fn late(query: Builder<Order>, _user: &User) -> Builder<Order> {
        query.filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
    }

    #[search("order_number")]
    fn order_number(query: Builder<Order>, _user: &User, search: &str) -> Builder<Order> {
        query.filter(Order::number.eq(search))
    }

    #[sort("waiting_first")]
    fn waiting_first(query: Builder<Order>, direction: Direction) -> Builder<Order> {
        query.order_by(expr(Order::shipped_at.is_null()).order(direction))
    }
}
//#endregion upgrade/0-4/query-closures-before

fn main() {}
