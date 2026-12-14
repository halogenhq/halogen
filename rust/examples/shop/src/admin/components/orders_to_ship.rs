use halogen::HookComponent;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrdersToShipProps {
    pub count: u64,
}

/// The hook component that shows the orders the team still ships, above the user menu.
pub struct OrdersToShip;

impl HookComponent for OrdersToShip {
    const COMPONENT: &'static str = "OrdersToShip";
    type Props = OrdersToShipProps;
}
