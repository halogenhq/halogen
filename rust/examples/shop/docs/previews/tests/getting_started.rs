//! The preview scenes of docs/getting-started and docs/tutorial.

mod common;

use std::process::ExitCode;

use app::admin::resources::OrderResource;
use common::{
    Scene, bulk_scene, form_scene, infolist_scene, list_scene, resource_page_scene,
    row_scene, run,
};
use getting_started::{how_it_works, index, tutorial, tutorial_orders};
use halogen::ResourceHooks;
use halogen::action::{Actions, BulkActions};
use halogen::form::Form;

fn main() -> ExitCode {
    run(|region| region.starts_with("getting-started/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "getting-started/index/1",
            list_scene::<index::choose_starting_point::CustomerResource>(),
        ),
        (
            "getting-started/quickstart/form",
            form_scene(tutorial::quickstart_resource::ProductResource::form(
                Form::new(),
            )),
        ),
        (
            "getting-started/quickstart/table",
            list_scene::<tutorial::quickstart_resource::ProductResource>(),
        ),
        (
            "getting-started/how-it-works/schema-and-renderers-1",
            form_scene(how_it_works::declarations_produce_descriptions::form(
                Form::new(),
            )),
        ),
        (
            "getting-started/how-it-works/type-safety-1",
            form_scene(how_it_works::typed_columns::form(Form::new())),
        ),
        (
            "getting-started/tutorial/products-9",
            form_scene(tutorial::products_have_typed_form::ProductResource::form(
                Form::new(),
            )),
        ),
        (
            "getting-started/tutorial/products-10",
            resource_page_scene::<tutorial::categories_edit_modals_under::CategoryResource>(
            ),
        ),
        (
            "getting-started/tutorial-orders/7",
            list_scene::<tutorial_orders::panel_shows_customer_choices::OrderResource>(),
        ),
        (
            "getting-started/tutorial-orders/8",
            list_scene::<tutorial_orders::panel_shows_customer_choices_2::CustomerResource>(
            ),
        ),
        (
            "getting-started/tutorial-orders/view-page-1",
            infolist_scene::<tutorial_orders::infolist_presents_order::OrderResource>(),
        ),
        (
            "getting-started/tutorial-actions/3",
            row_scene(OrderResource::record_actions(Actions::new())),
        ),
        (
            "getting-started/tutorial-actions/5",
            bulk_scene(OrderResource::toolbar_actions(BulkActions::new())),
        ),
    ]
}
