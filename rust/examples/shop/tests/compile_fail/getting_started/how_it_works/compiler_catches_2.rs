use app::*;
//#region getting-started/how-it-works/type-safety-5
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, User};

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
        table.columns((TextColumn::new(Order::number),))
    }

    async fn before_safe(_order: &Order, _input: &(), _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion getting-started/how-it-works/type-safety-5
fn main() {}
