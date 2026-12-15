use app::*;
//#region upgrade/0-3/17
use std::future::Future;
use halogen::PanelPage;
use halogen::custom::CustomPage;
use laravel::auth::{Ability, Access};
use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;
impl PanelPage for ScanToShipPage {
    type User = User;
    const SLUG: &'static str = "scan-to-ship";
    const TITLE: &'static str = "Scan to ship";
}
impl CustomPage for ScanToShipPage {
    type Props = ();
    type Query = ();
    const COMPONENT: &'static str = "ScanToShip";
    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(OrderPolicy::view_any, Some(user), ())
    }
    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-3/17
fn main() {}
