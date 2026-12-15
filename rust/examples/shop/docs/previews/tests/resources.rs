//! The preview scenes of docs/rust/resources.

mod common;

use std::process::ExitCode;

use common::{Scene, resource_page_scene, resource_page_scene_beside, run};

fn main() -> ExitCode {
    run(|region| region.starts_with("resources/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "resources/definition/1",
            resource_page_scene_beside::<
                resources::definition::usage::OrderResource,
                resources::index::record_workflow::CustomerResource,
            >(),
        ),
        ("resources/edit-page/5", resource_page_scene::<resources::edit_page::add_header_actions::OrderResource>()),
        ("resources/edit-page/7", resource_page_scene::<resources::edit_page::save_one_section_own::ProductResource>()),
        ("resources/index/2", resource_page_scene::<resources::index::record_workflow::CustomerResource>()),
        ("resources/list-page/1", resource_page_scene::<resources::list_page::offer_header_actions::OrderResource>()),
        ("resources/list-page/3", resource_page_scene::<resources::list_page::split_list_tabs::OrderResource>()),
        ("resources/simple-resources/1", resource_page_scene::<resources_structure::simple_resources::declare_modal_editing::CategoryResource>()),
        ("resources/soft-deletes/3", resource_page_scene::<resources_data::soft_deletes::configure_resource::CustomerResource>()),
        ("resources/view-page/1", resource_page_scene::<resources::view_page::build_read_only_summary::OrderResource>()),
        ("resources/view-page/3", resource_page_scene::<resources::view_page::separate_reading_editing_2::OrderResource>()),
        ("resources/view-page/4", resource_page_scene::<resources::view_page::place_record_operations_header::OrderResource>()),
    ]
}
