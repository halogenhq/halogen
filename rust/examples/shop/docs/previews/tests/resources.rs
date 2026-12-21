//! The preview scenes of docs/resources.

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
        (
            "resources/pages/edit-page-5",
            resource_page_scene::<resources::pages::add_header_actions::OrderResource>(),
        ),
        (
            "resources/pages/edit-page-7",
            resource_page_scene::<resources::pages::save_one_section_own::ProductResource>(
            ),
        ),
        (
            "resources/index/2",
            resource_page_scene::<resources::index::record_workflow::CustomerResource>(),
        ),
        (
            "resources/pages/1",
            resource_page_scene::<resources::pages::offer_header_actions::OrderResource>(
            ),
        ),
        (
            "resources/pages/3",
            resource_page_scene::<resources::pages::split_list_tabs::OrderResource>(),
        ),
        (
            "resources/pages/simple-resources-1",
            resource_page_scene::<
                resources_structure::pages::declare_modal_editing::CategoryResource,
            >(),
        ),
        (
            "resources/soft-deletes/3",
            resource_page_scene::<
                resources_data::soft_deletes::configure_resource::CustomerResource,
            >(),
        ),
        (
            "resources/pages/view-page-1",
            resource_page_scene::<resources::pages::build_read_only_summary::OrderResource>(
            ),
        ),
        (
            "resources/pages/view-page-3",
            resource_page_scene::<
                resources::pages::separate_reading_editing_2::OrderResource,
            >(),
        ),
        (
            "resources/pages/view-page-4",
            resource_page_scene::<
                resources::pages::place_record_operations_header::OrderResource,
            >(),
        ),
    ]
}
