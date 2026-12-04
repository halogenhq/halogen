//! The panel's resources and pages fit together, as its boot checks: their slugs, their labels,
//! the resources of their relationships' models, and what each resource's builders found wrong.

#[test]
fn panel_boots() {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
