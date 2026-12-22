//! The preview scenes of docs/infolists, but its text entry's, which has a target of
//! its own.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, infolist_scene, run};
use preview::preview;

fn main() -> ExitCode {
    run(
        |region| {
            region.starts_with("infolists/")
                && !region.starts_with("infolists/text-entry/")
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "infolists/icon-entry/code-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::code_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/color-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::color_entry::usage::infolist),
        ),
        (
            "infolists/entry-basics/1",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::usage::infolist),
        ),
        (
            "infolists/entry-basics/2",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::label::infolist),
        ),
        (
            "infolists/entry-basics/4",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_span::infolist),
        ),
        (
            "infolists/entry-basics/5",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_start::infolist),
        ),
        (
            "infolists/entry-basics/6",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_order::infolist),
        ),
        (
            "infolists/entry-basics/16",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::infolistcolumns::infolist),
        ),
        (
            "infolists/icon-entry/1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/4",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::boolean::infolist),
        ),
        (
            "infolists/icon-entry/5",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::true_icon::infolist),
        ),
        (
            "infolists/icon-entry/6",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::true_color::infolist),
        ),
        (
            "infolists/icon-entry/7",
            preview!(infolist: Customer, CustomerPolicy, infolists::icon_entry::false_color::infolist),
        ),
        (
            "infolists/icon-entry/8",
            preview!(infolist: Order, OrderPolicy, infolists::icon_entry::icons::infolist),
        ),
        (
            "infolists/icon-entry/9",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::icon_only::infolist),
        ),
        (
            "infolists/icon-entry/10",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::size::infolist),
        ),
        (
            "infolists/icon-entry/key-value-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::key_value_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/key-value-entry-4",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::key_value_entry::value_label::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-5",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::thresholds::infolist),
        ),
        (
            "infolists/icon-entry/sparkline-entry-1",
            infolist_scene::<
                infolists::icon_entry::sparkline_entry::trend::CustomerResource,
            >(),
        ),
        (
            "infolists/repeatable-entry/1",
            infolist_scene::<infolists::repeatable_entry::usage::CustomerResource>(),
        ),
        (
            "infolists/repeatable-entry/4",
            preview!(infolist: Customer, CustomerPolicy, infolists::repeatable_entry::repeatableentrynew_2::infolist),
        ),
        (
            "infolists/repeatable-entry/7",
            preview!(infolist: Customer, CustomerPolicy, infolists::repeatable_entry::without_container::infolist),
        ),
    ]
}
