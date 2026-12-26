//! The table widgets in docs/widgets/dashboards.md.

use app::admin::resources::OrderResource;
use app::models::User;
use halogen::i18n::Label;
use halogen::json::from_value;
use halogen::schema::TableWidgetData;
use halogen::testing::prelude::*;
use halogen::widgets::{Context, TableWidget, Widget, Widgets};
use halogen::{Dashboard, PanelPage};
use laravel::testing::prelude::*;
use widgets::dashboards::last_orders;

#[derive(Widget)]
struct LastOrders;

impl Widget for LastOrders {
    type User = User;
    type Filters = ();
    type Content = TableWidget<OrderResource>;

    async fn content(_: &Context<'_, Self>) -> laravel::Result<Self::Content> {
        Ok(last_orders::table())
    }
}

struct Packing;

impl PanelPage for Packing {
    type User = User;
    const SLUG: &'static str = "packing";

    fn title() -> Label {
        "Packing".into()
    }
}

impl Dashboard for Packing {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<LastOrders>(|widget| widget.eager())
    }
}

fn packing() -> Application {
    app::testing::create_with(app::admin::panel().dashboard::<Packing>())
}

#[laravel::test(app = packing)]
async fn the_last_orders_ignore_a_search(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    let page = app
        .get("/admin/packing?last-orders[search]=nothing&last-orders[search_columns][number]=nothing")
        .acting_as(&staff)
        .await
        .assert_ok()
        .assert_halogen();
    let orders: TableWidgetData =
        from_value(page.prop("widget:last-orders").cloned().unwrap_or_default())?;

    assert_eq!(orders.records["data"].as_array().map(Vec::len), Some(5));
    assert_eq!(orders.query.search, None);
    assert!(orders.query.search_columns.is_empty());
    let table = &orders.resource.table;
    assert!(!table.searchable && table.search_labels.is_none());
    assert!(
        table
            .columns
            .iter()
            .all(|column| !column.searchable && !column.searchable_individually)
    );
    Ok(())
}
