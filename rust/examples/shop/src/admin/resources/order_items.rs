//#region getting-started/tutorial-orders/view-page-4
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderItem, OrderItemPolicy, Product};

/// The orders' lines, which the team reads and changes on each order's pages, through its
/// items manager. The sidebar has no item for them, since a line means little apart from
/// its order.
#[halogen::resource(model = OrderItem, policy = OrderItemPolicy, navigation = false)]
impl halogen::ResourceHooks for OrderItemResource {
    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((
            Select::relationship(OrderItem::order_id, Order::number)
                .label("Order")
                .searchable()
                .required(),
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity)
                .required()
                .min_value(1)
                .default(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::order, Order::number)
                .label("Order")
                .prefix("#"),
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price).money("USD"),
        ))
    }
}
//#endregion getting-started/tutorial-orders/view-page-4
