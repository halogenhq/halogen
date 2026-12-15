use app::*;
//#region upgrade/0-4/custom-page-before
use std::future::Future;

use halogen::HasLabel;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::admin::Department;
use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;

impl CustomPage for ScanToShipPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "ScanToShip";
    const SLUG: &'static str = "scan-to-ship";
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
        Some(&Department::Sales);

    fn title() -> Label {
        "Scan to ship".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(OrderPolicy::view_any, Some(user), ())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-4/custom-page-before

fn main() {}
