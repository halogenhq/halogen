//! The preview scenes of docs/rust/tables, but its text column's and text formatting's,
//! which have targets of their own.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{
    Category, CategoryPolicy, Customer, CustomerPolicy, Order, OrderPolicy, Product,
    ProductPolicy,
};
use common::{Scene, list_scene, run};
use preview::preview;

fn main() -> ExitCode {
    run(
        |region| {
            region.starts_with("tables/")
                && !region.starts_with("tables/text-column/")
                && !region.starts_with("tables/text-formatting/")
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("tables/checkbox-column/1", list_scene::<tables_columns::checkbox_column::usage::ProductResource>()),
        ("tables/color-column/1", list_scene::<tables_columns::color_column::usage::ProductResource>()),
        ("tables/column-basics/1", list_scene::<tables_columns::column_basics::usage::CustomerResource>()),
        ("tables/column-basics/2", list_scene::<tables_columns::column_basics::label::CustomerResource>()),
        ("tables/column-basics/3", preview!(table: Order, OrderPolicy, tables_columns::column_basics::header_tooltip::table)),
        ("tables/column-basics/4", list_scene::<tables_columns::column_basics::wrap_header::CustomerResource>()),
        ("tables/column-basics/5", preview!(table: Order, OrderPolicy, tables_columns::column_basics::sortable::table)),
        ("tables/column-basics/6", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::searchable::table)),
        ("tables/column-basics/12", list_scene::<tables_columns::column_basics::alignment::CustomerResource>()),
        ("tables/editable-cells/1", list_scene::<tables::editable_cells::add_editable_columns::ProductResource>()),
        ("tables/empty-state/1", list_scene::<tables::empty_state::word_list::ProductResource>()),
        ("tables/filter-basics/1", list_scene::<tables_filters::filter_basics::usage::OrderResource>()),
        ("tables/grouping/1", list_scene::<tables::grouping::offer_groups::OrderResource>()),
        ("tables/grouping/3", preview!(table: Order, OrderPolicy, tables::grouping::group_start::table)),
        ("tables/icon-column/1", list_scene::<tables_columns::icon_column::usage::OrderResource>()),
        ("tables/icon-column/3", list_scene::<tables_columns::icon_column::icons::OrderResource>()),
        ("tables/icon-column/4", list_scene::<tables_columns::icon_column::colors::OrderResource>()),
        ("tables/icon-column/5", preview!(table: Order, OrderPolicy, tables_columns::icon_column::size::table)),
        ("tables/icon-column/6", preview!(table: Product, ProductPolicy, tables_columns::icon_column::boolean::table)),
        ("tables/icon-column/7", preview!(table: Product, ProductPolicy, tables_columns::icon_column::true_icon::table)),
        ("tables/icon-column/8", preview!(table: Product, ProductPolicy, tables_columns::icon_column::false_icon::table)),
        ("tables/icon-column/9", preview!(table: Product, ProductPolicy, tables_columns::icon_column::true_color::table)),
        ("tables/icon-column/10", preview!(table: Product, ProductPolicy, tables_columns::icon_column::false_color::table)),
        ("tables/icon-column/14", preview!(table: Order, OrderPolicy, tables_columns::icon_column::sortable::table)),
        ("tables/icon-column/15", list_scene::<tables_columns::icon_column::iconcolumnlist::CustomerResource>()),
        ("tables/icon-column/16", preview!(table: Customer, CustomerPolicy, tables_columns::icon_column::wrap::table)),
        ("tables/icon-column/17", list_scene::<tables_columns::icon_column::iconcolumnexists::CustomerResource>()),
        ("tables/progress-column/1", list_scene::<tables_columns::progress_column::usage::ProductResource>()),
        ("tables/progress-column/5", preview!(table: Product, ProductPolicy, tables_columns::progress_column::thresholds::table)),
        ("tables/progress-column/7", preview!(table: Product, ProductPolicy, tables_columns::progress_column::description_with::table)),
        ("tables/progress-column/8", list_scene::<tables_columns::progress_column::count::CustomerResource>()),
        ("tables/index/2", list_scene::<tables::index::table_resource::ProductResource>()),
        ("tables/layout/3", preview!(table: Order, OrderPolicy, tables::layout::head_columns_together::table)),
        ("tables/layout/4", preview!(table: Order, OrderPolicy, tables::layout::let_users_arrange_columns::table)),
        ("tables/pagination/1", list_scene::<tables::pagination::pick_page_sizes::OrderResource>()),
        ("tables/pagination/6", preview!(table: Category, CategoryPolicy, tables::pagination::show_every_record_one::table)),
        ("tables/query-filter/4", list_scene::<tables_filters::query_filter::default::OrderResource>()),
        ("tables/relationship-columns/1", list_scene::<tables_columns::relationship_columns::usage::OrderResource>()),
        ("tables/relationship-columns/2", list_scene::<tables_columns::relationship_columns::textcolumnrelationship::OrderResource>()),
        ("tables/relationship-columns/3", list_scene::<tables_columns::relationship_columns::textcolumncount::CustomerResource>()),
        ("tables/relationship-columns/4", list_scene::<tables_columns::relationship_columns::textcolumnexists::ProductResource>()),
        ("tables/relationship-columns/5", list_scene::<tables_columns::relationship_columns::textcolumnsum::CustomerResource>()),
        ("tables/relationship-columns/6", list_scene::<tables_columns::relationship_columns::textcolumnavg::CustomerResource>()),
        ("tables/search/1", list_scene::<tables::search::make_column_searchable::OrderResource>()),
        ("tables/search/3", list_scene::<tables::search::word_box_pace_search::OrderResource>()),
        ("tables/search/6", preview!(table: Customer, CustomerPolicy, tables::search::give_column_own_search::table)),
        ("tables/select-column/1", list_scene::<tables_columns::select_column::usage::OrderResource>()),
        ("tables/select-column/4", preview!(table: Order, OrderPolicy, tables_columns::select_column::options_1::table)),
        ("tables/sort/1", list_scene::<tables::sort::let_users_sort_column::OrderResource>()),
        ("tables/sort/2", preview!(table: Customer, CustomerPolicy, tables::sort::set_default_order::table)),
        ("tables/sort/4", preview!(table: Order, OrderPolicy, tables::sort::put_empty_values_first::table)),
        ("tables/tabs/1", list_scene::<tables::tabs::add_tabs::OrderResource>()),
        ("tables/tabs/4", list_scene::<tables::tabs::open_another_tab_first::OrderResource>()),
        ("tables/text-input-column/1", list_scene::<tables_columns::text_input_column::usage::ProductResource>()),
        ("tables/text-input-column/5", preview!(table: Customer, CustomerPolicy, tables_columns::text_input_column::input_mode::table)),
        ("tables/text-input-column/7", preview!(table: Product, ProductPolicy, tables_columns::text_input_column::prefix::table)),
        ("tables/text-input-column/8", preview!(table: Customer, CustomerPolicy, tables_columns::text_input_column::suffix_icon::table)),
        ("tables/toggle-column/1", list_scene::<tables_columns::toggle_column::usage::ProductResource>()),
        ("tables/toggle-column/4", preview!(table: Product, ProductPolicy, tables_columns::toggle_column::icon::table)),
    ]
}
