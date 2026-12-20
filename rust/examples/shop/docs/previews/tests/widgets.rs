//! The preview scenes of docs/rust/widgets.

mod common;

use std::process::ExitCode;

use common::{Scene, run, widget_scene};

fn main() -> ExitCode {
    run(|region| region.starts_with("widgets/"), scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "widgets/charts/2",
            widget_scene(widgets::charts::chart_kinds::chart()),
        ),
        (
            "widgets/charts/4",
            widget_scene(widgets::charts::chart_kinds_3::chart()),
        ),
        (
            "widgets/charts/5",
            widget_scene(widgets::charts::category_data::chart()),
        ),
        (
            "widgets/charts/11",
            widget_scene(widgets::charts::empty_content::chart()),
        ),
        (
            "widgets/stats/2",
            widget_scene(widgets::stats::cards::overview()),
        ),
        (
            "widgets/stats/4",
            widget_scene(widgets::stats::supplied_values::stat()),
        ),
        (
            "widgets/stats/formatted-values",
            widget_scene(widgets::stats::formatted_values::stats()),
        ),
        (
            "widgets/stats/9",
            widget_scene(widgets::stats::money::stat()),
        ),
        (
            "widgets/stats/target-colors",
            widget_scene(widgets::stats::target_colors::stat()),
        ),
        (
            "widgets/stats/10",
            widget_scene(widgets::stats::icons::stat()),
        ),
        (
            "widgets/stats/11",
            widget_scene(widgets::stats::descriptions::stat()),
        ),
        (
            "widgets/stats/13",
            widget_scene(widgets::stats::colors::stat()),
        ),
        (
            "widgets/stats/14",
            widget_scene(widgets::stats::links::stat()),
        ),
    ]
}
