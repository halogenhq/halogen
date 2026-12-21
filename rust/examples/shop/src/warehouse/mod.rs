//#region panels/index/multiple-panels-1
use halogen::{Panel, PanelId, ResourcePage};
use halogen_react::React;
use laravel::auth::policy;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::User;

/// The warehouse's panel, where the team packs and ships the orders.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

/// Who may open the warehouse's panel.
pub struct WarehousePolicy;

#[policy]
impl WarehousePolicy {
    /// The whole team packs orders, admins and staff alike.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}

pub fn panel() -> Panel<User, Warehouse> {
    Panel::new(WarehousePolicy::view_panel)
        .id::<Warehouse>()
        .path("/warehouse")
        .renderer::<React>()
        .top_navigation()
        .home_url_with(|_user: &User| {
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)
        })
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
//#endregion panels/index/multiple-panels-1
