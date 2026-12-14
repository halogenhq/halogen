//! The preview scenes of docs/rust/resources.

mod common;

use common::{check, resource_page_scene};
use halogen::form::Form;
use serde_json::Value;

#[test]
fn the_resources_previews_are_what_their_samples_produce() {
    check(|region| region.starts_with("resources/"), scenes());
}

fn scenes() -> Vec<(&'static str, Value)> {
    vec![
        ("resources/definition/1", resource_page_scene::<resources::definition::usage::OrderResource>("index", |record| resources::definition::usage::form(Form::new()).format_states(record).unwrap())),
        ("resources/edit-page/5", resource_page_scene::<resources::edit_page::add_header_actions::OrderResource>("edit", |record| resources::edit_page::add_header_actions::form(Form::new()).format_states(record).unwrap())),
        ("resources/edit-page/7", resource_page_scene::<resources::edit_page::save_one_section_own::ProductResource>("edit", |record| resources::edit_page::save_one_section_own::form(Form::new()).format_states(record).unwrap())),
        ("resources/index/2", resource_page_scene::<resources::index::record_workflow::CustomerResource>("index", |record| resources::index::record_workflow::form(Form::new()).format_states(record).unwrap())),
        ("resources/list-page/1", resource_page_scene::<resources::list_page::offer_header_actions::OrderResource>("index", |record| resources::list_page::offer_header_actions::form(Form::new()).format_states(record).unwrap())),
        ("resources/list-page/3", resource_page_scene::<resources::list_page::split_list_tabs::OrderResource>("index", |record| resources::list_page::split_list_tabs::form(Form::new()).format_states(record).unwrap())),
        ("resources/simple-resources/1", resource_page_scene::<resources_structure::simple_resources::declare_modal_editing::CategoryResource>("index", |record| resources_structure::simple_resources::declare_modal_editing::form(Form::new()).format_states(record).unwrap())),
        ("resources/soft-deletes/3", resource_page_scene::<resources_data::soft_deletes::configure_resource::CustomerResource>("index", |record| resources_data::soft_deletes::configure_resource::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/1", resource_page_scene::<resources::view_page::build_read_only_summary::OrderResource>("view", |record| resources::view_page::build_read_only_summary::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/3", resource_page_scene::<resources::view_page::separate_reading_editing_2::OrderResource>("view", |record| resources::view_page::separate_reading_editing_2::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/4", resource_page_scene::<resources::view_page::place_record_operations_header::OrderResource>("view", |record| resources::view_page::place_record_operations_header::form(Form::new()).format_states(record).unwrap())),
    ]
}
