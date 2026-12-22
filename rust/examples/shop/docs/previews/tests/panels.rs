//! The preview scenes of docs/panels.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, form_scene, notification_scene, run};
use halogen::form::Form;
use halogen::table::Table;
use preview::preview;

fn main() -> ExitCode {
    run(|region| region.starts_with("panels/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("panels/languages/time-zones-4", preview!(table: Order, OrderPolicy, placed_table)),
        ("panels/notifications/action-looks", notification_scene(panels::notifications::dress_actions::cancelled_notification())),
        ("panels/notifications/database-5", notification_scene(panels::notifications::send_notification_user_2::low_stock_notification())),
        ("panels/notifications/reference-1", notification_scene(panels::notifications::usage::saved_notification())),
        ("panels/notifications/reference-2", notification_scene(panels::notifications::status::notification())),
        ("panels/notifications/reference-3", notification_scene(panels::notifications::status_2::notification())),
        ("panels/notifications/reference-4", notification_scene(panels::notifications::status_3::notification())),
        ("panels/notifications/reference-5", notification_scene(panels::notifications::body::stock_notification())),
        ("panels/notifications/reference-6", notification_scene(panels::notifications::background::gift_notification())),
        ("panels/notifications/reference-8", notification_scene(panels::notifications::icon_2::shipping_notification())),
        ("panels/notifications/reference-9", notification_scene(panels::notifications::actions::order_notification())),
        ("panels/notifications/reference-12", notification_scene(panels::notifications::lifetime::price_list_notification())),
        ("panels/pages/1", form_scene(<panels::pages::write_settings_page::SettingsPage as halogen::Page>::components(Form::new()))),
        ("panels/realtime/live-data-5", preview!(table: Product, ProductPolicy, panels::realtime::poll_data_changes_outside::table)),
    ]
}

fn placed_table(table: Table<Order>) -> Table<Order> {
    table.columns((panels::languages::override_one_control_column_2::placed(),))
}
