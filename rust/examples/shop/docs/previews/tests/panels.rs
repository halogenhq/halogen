//! The preview scenes of docs/panels.

mod common;

use std::process::ExitCode;

use common::{Scene, notification_scene, run};

fn main() -> ExitCode {
    run(|region| region.starts_with("panels/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("panels/notifications/broadcast-3", notification_scene(panels::notifications::send_durable_live_feedback_2::low_stock_notification())),
        ("panels/notifications/broadcast-5", notification_scene(panels::notifications::address_several_recipients_2::sold_out_notification())),
        ("panels/notifications/database-5", notification_scene(panels::notifications::send_notification_user_2::low_stock_notification())),
        ("panels/notifications/database-7", notification_scene(panels::notifications::queue_delivery_several_users_2::sold_out_notification())),
        ("panels/notifications/database-9", notification_scene(panels::notifications::queue_delivery_several_users_4::cancelled_notification())),
        ("panels/notifications/reference-1", notification_scene(panels::notifications::usage::saved_notification())),
        ("panels/notifications/reference-2", notification_scene(panels::notifications::status::notification())),
        ("panels/notifications/reference-3", notification_scene(panels::notifications::status_2::notification())),
        ("panels/notifications/reference-4", notification_scene(panels::notifications::status_3::notification())),
        ("panels/notifications/reference-5", notification_scene(panels::notifications::body::stock_notification())),
        ("panels/notifications/reference-6", notification_scene(panels::notifications::background::gift_notification())),
        ("panels/notifications/reference-7", notification_scene(panels::notifications::icon::shipping_notification())),
        ("panels/notifications/reference-8", notification_scene(panels::notifications::icon_2::shipping_notification())),
        ("panels/notifications/reference-9", notification_scene(panels::notifications::actions::order_notification())),
        ("panels/notifications/reference-12", notification_scene(panels::notifications::lifetime::price_list_notification())),
    ]
}
