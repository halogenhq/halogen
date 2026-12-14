use halogen::HookComponent;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSalesProps {
    pub order_lines: u64,
}

/// The hook component that shows a product's order lines, under its View page's heading.
pub struct ProductSales;

impl HookComponent for ProductSales {
    const COMPONENT: &'static str = "ProductSales";
    type Props = ProductSalesProps;
}
