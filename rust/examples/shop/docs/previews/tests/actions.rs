//! The preview scenes of docs/actions.

mod common;

use std::process::ExitCode;

use common::{Scene, action_scene, bulk_scene, notification_scene, row_scene, run};
use halogen::action::{Actions, BulkActions};
use halogen::{Icon, Status};

fn main() -> ExitCode {
    run(|region| region.starts_with("actions/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("actions/index/write-an-action-3", row_scene(actions::index::list_resource::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/resource-headers", action_scene(actions::index::resource_headers::edit_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/built-in-actions/customize", action_scene(actions::reference::name_delete_button::edit_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/trigger-label", action_scene(actions::index::trigger_label::view_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/trigger-styles", action_scene(actions::index::trigger_styles::view_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/trigger-size", action_scene(actions::index::trigger_size::view_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/labeled-from", row_scene(actions::index::labeled_from::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/count-badge", action_scene(actions::index::count_badge::view_header_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/group-trigger", row_scene(actions::index::group_trigger::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/index/button-group", row_scene(actions::index::button_group::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/placing-actions/1", row_scene(actions::placing_actions::list_resources_actions::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/placing-actions/url-actions-1", row_scene(actions::placing_actions::add_url_action::record_actions(Actions::<app::admin::resources::CustomerResource>::new()))),
        ("actions/reference/built-in-actions-1", row_scene(actions::reference::adjust_built_action::record_actions(Actions::<app::admin::resources::OrderResource>::new()))),
        ("actions/reference/built-in-actions-2", row_scene(actions::reference::copy_record::record_actions(Actions::<app::admin::resources::ProductResource>::new()))),
        ("actions/modals/appearance", action_scene(Actions::<app::admin::resources::OrderResource>::new().add_with::<actions::reference::actions_id::ShipOrder>(|action| actions::modals::appearance::definition(action.label("Mark as shipped").icon(Icon::Truck))))),
        ("actions/modals/slide-over", action_scene(actions::modals::slide_over::record_actions(Actions::<app::admin::resources::ProductResource>::new()))),
        ("actions/bulk-actions/2", bulk_scene(actions::bulk_actions::write_bulk_action_2::toolbar_actions(BulkActions::<app::admin::resources::OrderResource>::new()))),
        ("actions/bulk-actions/3", bulk_scene(BulkActions::<app::admin::resources::ProductResource>::new().add::<actions::bulk_actions::run_all_none::PutOnSale>())),
        ("actions/results/1", notification_scene(actions::results::write_toast_buttons::cancelled("10265", "/admin/customers/9/edit".into()).status(Status::Success))),
        ("actions/queued-actions/rate-limits-1", notification_scene(actions::queued_actions::limit_action::too_soon(40))),
        ("actions/modals/confirmation-1", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::ask_user_confirm::CancelOrder>())),
        ("actions/modals/confirmation-3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::show_record_user_confirms_2::CancelOrder>())),
        ("actions/modals/confirmation-4", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::ask_password_first::RefundOrder>())),
        ("actions/modals/1", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::give_action_input::Restock>())),
        ("actions/modals/3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::reuse_relationship_select::ChangeCustomer>())),
        ("actions/modals/4", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::upload_files::AddPhotos>())),
        ("actions/modals/5", action_scene(Actions::<app::admin::resources::CustomerResource>::new().add::<actions::modals::divide_input_steps::TakePhoneOrder>())),
        ("actions/modals/6", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::offer_another_action_footer::Restock>())),
        ("actions/placing-actions/2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add_resource_action::<actions::placing_actions::run_action_no_record::CancelStaleOrders>())),
        ("actions/index/write-an-action-2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::index::write_does::CancelOrder>())),
    ]
}
