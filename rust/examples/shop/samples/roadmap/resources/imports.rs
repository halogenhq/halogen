// The samples of docs/rust/resources/imports.md, which no target compiles.

//#region resources/imports/3
#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number
)]
impl halogen::RelationManagerHooks for OrdersRelationManager {
    fn import(action: ImportAction<Order>) -> ImportAction<Order> {
        action.columns([
            ImportColumn::new(Order::number).required_mapping(),
            ImportColumn::new(Order::total).required_mapping(),
            ImportColumn::new(Order::placed_at).required_mapping(),
        ])
    }

    // ...
}
//#endregion resources/imports/3

//#region resources/imports/4
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
//#endregion resources/imports/4
