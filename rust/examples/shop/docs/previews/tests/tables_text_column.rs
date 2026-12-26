//! The scenes of docs/tables/text-column.md apart from formatting.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, list_scene, run};
use preview::preview;

fn main() -> ExitCode {
    run(
        |region| {
            region.starts_with("tables/text-column/")
                && !region.starts_with("tables/text-column/text-formatting-")
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "tables/text-column/14",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::limit::table),
        ),
        (
            "tables/text-column/15",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::words::table),
        ),
        (
            "tables/text-column/28",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::description_2::table),
        ),
        (
            "tables/text-column/30",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::color_2::table),
        ),
        (
            "tables/text-column/translated",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::translated::table),
        ),
        (
            "tables/text-column/31",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::icon_2::table),
        ),
        (
            "tables/text-column/icon-of-record",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::icon_of_record::table),
        ),
        (
            "tables/text-column/1",
            list_scene::<tables_columns::text_column::usage::OrderResource>(),
        ),
        (
            "tables/text-column/5",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::searchable::table),
        ),
        (
            "tables/text-column/7",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::searchable_individually::table),
        ),
        (
            "tables/text-column/8",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::without_global_search::table),
        ),
        (
            "tables/text-column/9",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::description::table),
        ),
        (
            "tables/text-column/10",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::prefix::table),
        ),
        (
            "tables/text-column/11",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::suffix::table),
        ),
        (
            "tables/text-column/12",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::placeholder::table),
        ),
        (
            "tables/text-column/13",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::default::table),
        ),
        (
            "tables/text-column/16",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::wrap::table),
        ),
        (
            "tables/text-column/17",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::line_clamp::table),
        ),
        (
            "tables/text-column/18",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::size::table),
        ),
        (
            "tables/text-column/19",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::weight::table),
        ),
        (
            "tables/text-column/20",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::font_family::table),
        ),
        (
            "tables/text-column/avatar",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::avatar::table),
        ),
        (
            "tables/text-column/21",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::icon::table),
        ),
        (
            "tables/text-column/22",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::copyable::table),
        ),
        (
            "tables/text-column/24",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::badge::table),
        ),
        (
            "tables/text-column/25",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::color::table),
        ),
        (
            "tables/text-column/26",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::colors::table),
        ),
        (
            "tables/text-column/27",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::labels::table),
        ),
    ]
}
