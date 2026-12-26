//! The formatting scenes of docs/tables/text-column.md.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, run};
use preview::preview;
use resources_structure::labels_and_urls::set_record_labels::TeamPolicy;

fn main() -> ExitCode {
    run(
        |region| region.starts_with("tables/text-column/text-formatting-"),
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "tables/text-column/text-formatting-13",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::numeric::table),
        ),
        (
            "tables/text-column/text-formatting-17",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::compact::table),
        ),
        (
            "tables/text-column/text-formatting-23",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::markdown::table),
        ),
        (
            "tables/text-column/text-formatting-currency",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::currency::table),
        ),
        (
            "tables/text-column/text-formatting-team",
            preview!(table: User, TeamPolicy, tables_columns::text_column::text_formatting::team::table),
        ),
        (
            "tables/text-column/text-formatting-1",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::usage::table),
        ),
        (
            "tables/text-column/text-formatting-2",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::text_formatting::date::table),
        ),
        (
            "tables/text-column/text-formatting-3",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::date_time::table),
        ),
        (
            "tables/text-column/text-formatting-4",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::time::table),
        ),
        (
            "tables/text-column/text-formatting-5",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::since::table),
        ),
        (
            "tables/text-column/text-formatting-6",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::date_style::table),
        ),
        (
            "tables/text-column/text-formatting-7",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::time_style::table),
        ),
        (
            "tables/text-column/text-formatting-12",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::timezone::table),
        ),
        (
            "tables/text-column/text-formatting-14",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::money::table),
        ),
        (
            "tables/text-column/text-formatting-money-with",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::money_with::table),
        ),
        (
            "tables/text-column/text-formatting-15",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::divide::table),
        ),
        (
            "tables/text-column/text-formatting-16",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::locale::table),
        ),
        (
            "tables/text-column/text-formatting-phone",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::text_formatting::phone::table),
        ),
        (
            "tables/text-column/text-formatting-country-name",
            preview!(table: Customer, CustomerPolicy, tables_columns::text_column::text_formatting::country_name::table),
        ),
        (
            "tables/text-column/text-formatting-18",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::list::table),
        ),
        (
            "tables/text-column/text-formatting-19",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::bulleted::table),
        ),
        (
            "tables/text-column/text-formatting-20",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::limit_list::table),
        ),
        (
            "tables/text-column/text-formatting-21",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::expandable_limited_list::table),
        ),
        (
            "tables/text-column/text-formatting-22",
            preview!(table: Order, OrderPolicy, tables_columns::text_column::text_formatting::separator::table),
        ),
        (
            "tables/text-column/text-formatting-24",
            preview!(table: Product, ProductPolicy, tables_columns::text_column::text_formatting::html::table),
        ),
    ]
}
