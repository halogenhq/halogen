//! The preview scenes of docs/rust/widgets.

mod common;

use common::{check, widget_scene};
use serde_json::Value;

#[test]
fn the_widgets_previews_are_what_their_samples_produce() {
    check(|region| region.starts_with("widgets/"), scenes());
}

fn scenes() -> Vec<(&'static str, Value)> {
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
            "widgets/stats/9",
            widget_scene(widgets::stats::money::stat()),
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
