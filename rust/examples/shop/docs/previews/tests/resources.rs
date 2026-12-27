//! The preview scenes of docs/resources.

mod common;
#[path = "common/related.rs"]
mod related;

use std::process::ExitCode;

use common::{
    Scene, form_scene, notification_scene, resource_page_scene,
    resource_page_scene_beside, run,
};
use halogen::ResourceHooks;
use halogen::form::Form;
use resources_data::drafts_and_publishing::{options, publish};

fn main() -> ExitCode {
    run(
        |region| region.starts_with("resources/") && !related::owns(region),
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("resources/creating-records/form", resource_page_scene::<resources::pages::choose_destination::CustomerResource>()),
        ("resources/creating-records/welcome", notification_scene(resources::pages::choose_save_destinations::CustomerResource::welcome("Ethan Carter"))),
        ("resources/editing-records/message", notification_scene(resources::pages::word_save_confirmation::saved("Pulse Sport Earbuds", true))),
        ("resources/drafts-and-publishing/publish", form_scene(publish::ProductResource::form(Form::new()))),
        ("resources/drafts-and-publishing/several", form_scene(options::several(Form::new()))),
        ("resources/drafts-and-publishing/conditions", form_scene(options::conditions(Form::new()))),
        ("resources/pages/4", resource_page_scene::<resources::pages::explain_empty_list::OrderResource>()),
        ("resources/pages/5", resource_page_scene::<resources::pages::set_heading_width::OrderResource>()),
        ("resources/pages/edit-page-4", resource_page_scene::<resources::pages::narrow_short_form::CustomerResource>()),
        ("resources/pages/edit-page-6", resource_page_scene::<resources::pages::lock_records_form::OrderResource>()),
        ("resources/listing-records/restore", resource_page_scene::<resources_data::soft_deletes::configure_resource::CustomerResource>()),
        ("resources/pages/view-page-5", resource_page_scene::<resources::pages::read_without_leaving_list::CategoryResource>()),
        ("resources/labels-and-urls/1", resource_page_scene::<resources_structure::labels_and_urls::set_record_labels::TeamResource>()),
        ("resources/labels-and-urls/5", resource_page_scene::<resources_structure::labels_and_urls::name_individual_records::OrderResource>()),
        ("resources/lifecycle-hooks/4", resource_page_scene::<resources_data::lifecycle_hooks::change_form_shows::OrderResource>()),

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
            "resources/soft-deletes/trashed-filter-1",
            resource_page_scene::<resources_data::soft_deletes::usage::ProductResource>(),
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
