//! The preview scenes of docs/rust/tables/text-formatting.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, run};
use preview::preview;

fn main() -> ExitCode {
    run(
        |region| region.starts_with("tables/text-formatting/"),
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "tables/text-formatting/1",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::usage::table),
        ),
        (
            "tables/text-formatting/2",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_formatting::date::table),
        ),
        (
            "tables/text-formatting/3",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::date_time::table),
        ),
        (
            "tables/text-formatting/4",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::time::table),
        ),
        (
            "tables/text-formatting/5",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::since::table),
        ),
        (
            "tables/text-formatting/6",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::date_style::table),
        ),
        (
            "tables/text-formatting/7",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::time_style::table),
        ),
        (
            "tables/text-formatting/12",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::timezone::table),
        ),
        (
            "tables/text-formatting/14",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::money::table),
        ),
        (
            "tables/text-formatting/15",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::divide::table),
        ),
        (
            "tables/text-formatting/16",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::locale::table),
        ),
        (
            "tables/text-formatting/country-name",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_formatting::country_name::table),
        ),
        (
            "tables/text-formatting/18",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::list::table),
        ),
        (
            "tables/text-formatting/19",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::bulleted::table),
        ),
        (
            "tables/text-formatting/20",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::limit_list::table),
        ),
        (
            "tables/text-formatting/21",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::expandable_limited_list::table),
        ),
        (
            "tables/text-formatting/22",
            preview!(table: Order, OrderPolicy, tables_columns::text_formatting::separator::table),
        ),
        (
            "tables/text-formatting/24",
            preview!(table: Product, ProductPolicy, tables_columns::text_formatting::html::table),
        ),
    ]
}
