//! The preview scenes of docs/rust/actions.

mod common;

use common::{Sample, action_scene, check};
use halogen::action::Actions;
use serde_json::Value;

#[test]
fn the_actions_previews_are_what_their_samples_produce() {
    check(|region| region.starts_with("actions/"), scenes());
}

fn scenes() -> Vec<(&'static str, Value)> {
    vec![
        ("actions/confirmation/1", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::ask_user_confirm::CancelOrder>())),
        ("actions/confirmation/3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::show_record_user_confirms_2::CancelOrder>())),
        ("actions/confirmation/4", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::ask_password_first::RefundOrder>())),
        ("actions/modals/1", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::give_action_input::Restock>())),
        ("actions/modals/3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::reuse_relationship_select::ChangeCustomer>())),
        ("actions/modals/4", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::upload_files::AddPhotos>())),
        ("actions/modals/5", action_scene(Actions::<app::admin::resources::CustomerResource>::new().add::<actions::modals::divide_input_steps::TakePhoneOrder>())),
        ("actions/modals/6", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::offer_another_action_footer::Restock>())),
        ("actions/placing-actions/2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add_resource_action::<actions::placing_actions::run_action_no_record::CancelStaleOrders>())),
        ("actions/write-an-action/2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::write_an_action::write_does::CancelOrder>())),
    ]
}

impl Sample for actions::modals::divide_input_steps::PhoneOrderInput {}
impl Sample for actions::modals::give_action_input::RestockInput {}
impl Sample for actions::modals::offer_another_action_footer::RestockAndActivateInput {}
impl Sample for actions::modals::offer_another_action_footer::RestockInput {}
impl Sample for actions::modals::reuse_relationship_select::ChangeCustomerInput {}
impl Sample for actions::modals::upload_files::AddPhotosInput {}
