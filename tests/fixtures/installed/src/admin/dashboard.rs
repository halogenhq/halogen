use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::User;

/// The panel's home page, at the panel's own path, which shows each widget that `make:halogen-widget`
/// writes.
pub struct AdminDashboard;

impl PanelPage for AdminDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for AdminDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}
