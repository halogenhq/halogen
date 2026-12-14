use app::*;
//#region concepts/type-safety/5
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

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
        table.columns((TextColumn::new(Order::number),))
    }

    fn before_safe(_order: &Order, _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion concepts/type-safety/5
fn main() {}
