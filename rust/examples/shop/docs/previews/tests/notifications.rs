//! The preview scenes of docs/rust/notifications.

mod common;

use common::{check, notification_scene};
use serde_json::Value;

#[test]
fn the_notifications_previews_are_what_their_samples_produce() {
    check(|region| region.starts_with("notifications/"), scenes());
}

fn scenes() -> Vec<(&'static str, Value)> {
    vec![
        ("notifications/broadcast/3", notification_scene(notifications::broadcast::send_durable_live_feedback_2::low_stock_notification())),
        ("notifications/broadcast/5", notification_scene(notifications::broadcast::address_several_recipients_2::sold_out_notification())),
        ("notifications/database/5", notification_scene(notifications::database::send_notification_user_2::low_stock_notification())),
        ("notifications/database/7", notification_scene(notifications::database::queue_delivery_several_users_2::sold_out_notification())),
        ("notifications/database/9", notification_scene(notifications::database::queue_delivery_several_users_4::cancelled_notification())),
        ("notifications/reference/1", notification_scene(notifications::reference::usage::saved_notification())),
        ("notifications/reference/2", notification_scene(notifications::reference::status::notification())),
        ("notifications/reference/3", notification_scene(notifications::reference::status_2::notification())),
        ("notifications/reference/4", notification_scene(notifications::reference::status_3::notification())),
        ("notifications/reference/5", notification_scene(notifications::reference::body::stock_notification())),
        ("notifications/reference/6", notification_scene(notifications::reference::background::gift_notification())),
        ("notifications/reference/7", notification_scene(notifications::reference::icon::shipping_notification())),
        ("notifications/reference/8", notification_scene(notifications::reference::icon_2::shipping_notification())),
        ("notifications/reference/9", notification_scene(notifications::reference::actions::order_notification())),
        ("notifications/reference/12", notification_scene(notifications::reference::lifetime::price_list_notification())),
    ]
}
