//! The preview scenes of docs/users that show who may do what: the fields that a policy
//! limits, impersonation and the page that opens a tenant.

mod common;

use std::process::ExitCode;

use app::admin::pages::RegisterStorePage;
use app::models::User;
use common::{Parts, Scene, form_scene, list_scene, run};
use halogen::form::Form;
use halogen::macro_support::FormSpec;
use halogen::{Page, ResourceHooks};
use laravel::testing::prelude::*;
use users_and_access::{authorization, impersonation};

const PAGES: [&str; 3] = [
    "users-and-access/authorization/",
    "users-and-access/impersonation/",
    "users-and-access/tenant-pages/",
];

fn main() -> ExitCode {
    run(
        |region| PAGES.iter().any(|page| region.starts_with(page)),
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "users-and-access/authorization/2",
            form_scene(
                authorization::add_user_dependent_validation::OrderResource::form(
                    Form::new(),
                ),
            ),
        ),
        (
            "users-and-access/authorization/field-authorization-1",
            staff_form_scene(authorization::keep_field_read_only::form(Form::new())),
        ),
        (
            "users-and-access/impersonation/2",
            list_scene::<impersonation::add_action::TeamResource>(),
        ),
        (
            "users-and-access/tenant-pages/3",
            form_scene(<RegisterStorePage as Page>::components(Form::new())),
        ),
    ]
}

/// A form's sample as the staff see it, whom its policy checks refuse a field.
fn staff_form_scene<M: 'static>(form: Form<M>) -> Scene {
    Scene::Page(Box::new(move |_| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(async {
            let app = app::testing::create();
            app.scope(async || {
                let staff = User::factory()
                    .staff()
                    .create()
                    .await
                    .map_err(|error| error.to_string())?;
                let form = FormSpec::from(form);
                let access = form
                    .access(&staff)
                    .await
                    .map_err(|error| error.to_string())?;
                let form = serde_json::to_value(form.to_schema_for(&access)).unwrap();
                Ok(Parts::from_iter([("form".to_owned(), form)]))
            })
            .await
        })
    }))
}
