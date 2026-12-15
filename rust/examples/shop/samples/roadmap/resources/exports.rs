// The samples of docs/rust/resources/exports.md, which no target compiles.

//#region resources/exports/8
#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number
)]
impl halogen::RelationManagerHooks for OrdersRelationManager {
    fn export(action: ExportAction<Order>) -> ExportAction<Order> {
        action.columns((
            ExportColumn::new(Order::placed_at),
            ExportColumn::new(Order::total),
        ))
    }

    // ...
}
//#endregion resources/exports/8

//#region resources/exports/9
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
//#endregion resources/exports/9
