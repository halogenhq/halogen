//! The preview scenes of docs/tables, but its text column's and text formatting's,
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
            region.starts_with("tables/") && !region.starts_with("tables/text-column/")
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("tables/column-basics/7", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::toggleable::table)),
        ("tables/column-basics/8", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::toggleable_hidden_default::table)),
        ("tables/column-basics/11", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::visible_2::table)),
        ("tables/column-basics/13", preview!(table: Order, OrderPolicy, tables_columns::column_basics::vertical_alignment::table)),
        ("tables/column-basics/14", preview!(table: Order, OrderPolicy, tables_columns::column_basics::width::table)),
        ("tables/column-basics/15", preview!(table: Order, OrderPolicy, tables_columns::column_basics::grow::table)),
        ("tables/column-basics/16", preview!(table: Order, OrderPolicy, tables_columns::column_basics::sort_nulls::table)),
        ("tables/column-basics/17", preview!(table: Order, OrderPolicy, tables_columns::column_basics::card_title_card_description::table)),
        ("tables/column-basics/18", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::url_with::table)),
        ("tables/column-basics/19", list_scene::<tables_columns::column_basics::url_to_related::OrderResource>()),
        ("tables/icon-column/labels", preview!(table: Product, ProductPolicy, tables_columns::icon_column::labels::table)),
        ("tables/icon-column/icon-only", preview!(table: Product, ProductPolicy, tables_columns::icon_column::icon_only::table)),
        ("tables/icon-column/11", preview!(table: Order, OrderPolicy, tables_columns::icon_column::icon::table)),
        ("tables/icon-column/12", preview!(table: Order, OrderPolicy, tables_columns::icon_column::color::table)),
        ("tables/icon-column/progress-column-3", list_scene::<tables_columns::icon_column::progress_column::max::ProductResource>()),
        ("tables/icon-column/progress-column-4", preview!(table: Product, ProductPolicy, tables_columns::icon_column::progress_column::max_with::table)),
        ("tables/icon-column/progress-column-6", preview!(table: Product, ProductPolicy, tables_columns::icon_column::progress_column::lower_is_better::table)),
        ("tables/icon-column/progress-column-9", list_scene::<tables_columns::icon_column::progress_column::sum::CustomerResource>()),
        ("tables/color-column/swatches", preview!(table: Product, ProductPolicy, tables_columns::icon_column::color_column::swatches::table)),
        ("tables/icon-column/image-column-1", list_scene::<tables_columns::icon_column::image_column::usage::ProductResource>()),
        ("tables/icon-column/image-column-3", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::alt::table)),
        ("tables/icon-column/image-column-7", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::default_url::table)),
        ("tables/icon-column/image-column-8", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::image_size::table)),
        ("tables/icon-column/image-column-9", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::ring::table)),
        ("tables/image-column/dimensions", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::dimensions::table)),
        ("tables/image-column/wrap", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::wrap::table)),
        ("tables/image-column/card", preview!(table: Product, ProductPolicy, tables_columns::icon_column::image_column::card::table)),
        ("tables/editable-cells/checkbox-column-1", list_scene::<tables_columns::editable_cells::checkbox_column::usage::ProductResource>()),
        ("tables/icon-column/color-column-1", list_scene::<tables_columns::icon_column::color_column::usage::ProductResource>()),
        ("tables/column-basics/1", list_scene::<tables_columns::column_basics::usage::CustomerResource>()),
        ("tables/column-basics/2", list_scene::<tables_columns::column_basics::label::CustomerResource>()),
        ("tables/column-basics/3", preview!(table: Order, OrderPolicy, tables_columns::column_basics::header_tooltip::table)),
        ("tables/column-basics/4", list_scene::<tables_columns::column_basics::wrap_header::CustomerResource>()),
        ("tables/column-basics/5", preview!(table: Order, OrderPolicy, tables_columns::column_basics::sortable::table)),
        ("tables/column-basics/6", preview!(table: Customer, CustomerPolicy, tables_columns::column_basics::searchable::table)),
        ("tables/column-basics/12", list_scene::<tables_columns::column_basics::alignment::CustomerResource>()),
        ("tables/editable-cells/1", list_scene::<tables_columns::editable_cells::add_editable_columns::ProductResource>()),
        ("tables/layout/empty-state-1", list_scene::<tables::layout::empty_state::word_list::ProductResource>()),
        ("tables/filters/1", list_scene::<tables_filters::filters::usage::OrderResource>()),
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
        ("tables/icon-column/progress-column-1", list_scene::<tables_columns::icon_column::progress_column::usage::ProductResource>()),
        ("tables/icon-column/progress-column-5", preview!(table: Product, ProductPolicy, tables_columns::icon_column::progress_column::thresholds::table)),
        ("tables/icon-column/progress-column-7", preview!(table: Product, ProductPolicy, tables_columns::icon_column::progress_column::description_with::table)),
        ("tables/icon-column/progress-column-8", list_scene::<tables_columns::icon_column::progress_column::count::CustomerResource>()),
        ("tables/index/stock", preview!(table: Product, ProductPolicy, (|_| tables::index::stock::stock_table()))),
        ("tables/index/2", list_scene::<tables::index::table_resource::ProductResource>()),
        ("tables/layout/3", preview!(table: Order, OrderPolicy, tables::layout::head_columns_together::table)),
        ("tables/layout/4", preview!(table: Order, OrderPolicy, tables::layout::let_users_arrange_columns::table)),
        ("tables/search/pagination-1", list_scene::<tables::search::pagination::pick_page_sizes::OrderResource>()),
        ("tables/search/pagination-6", preview!(table: Category, CategoryPolicy, tables::search::pagination::show_every_record_one::table)),
        ("tables/filters/query-filter-4", list_scene::<tables_filters::filters::query_filter::default::OrderResource>()),
        ("tables/relationship-columns/1", list_scene::<tables_columns::relationship_columns::usage::OrderResource>()),
        ("tables/relationship-columns/2", list_scene::<tables_columns::relationship_columns::textcolumnrelationship::OrderResource>()),
        ("tables/relationship-columns/3", list_scene::<tables_columns::relationship_columns::textcolumncount::CustomerResource>()),
        ("tables/relationship-columns/4", list_scene::<tables_columns::relationship_columns::textcolumnexists::ProductResource>()),
        ("tables/relationship-columns/5", list_scene::<tables_columns::relationship_columns::textcolumnsum::CustomerResource>()),
        ("tables/relationship-columns/6", list_scene::<tables_columns::relationship_columns::textcolumnavg::CustomerResource>()),
        ("tables/search/1", list_scene::<tables::search::make_column_searchable::OrderResource>()),
        ("tables/search/3", list_scene::<tables::search::word_box_pace_search::OrderResource>()),
        ("tables/search/6", preview!(table: Customer, CustomerPolicy, tables::search::give_column_own_search::table)),
        ("tables/editable-cells/select-column-1", list_scene::<tables_columns::editable_cells::select_column::usage::OrderResource>()),
        ("tables/editable-cells/select-column-4", preview!(table: Order, OrderPolicy, tables_columns::editable_cells::select_column::options_1::table)),
        ("tables/search/sort-1", list_scene::<tables::search::sort::let_users_sort_column::OrderResource>()),
        ("tables/search/sort-2", preview!(table: Customer, CustomerPolicy, tables::search::sort::set_default_order::table)),
        ("tables/search/sort-4", preview!(table: Order, OrderPolicy, tables::search::sort::put_empty_values_first::table)),
        ("tables/saved-views/tabs-1", list_scene::<tables::saved_views::tabs::add_tabs::OrderResource>()),
        ("tables/saved-views/tabs-4", list_scene::<tables::saved_views::tabs::open_another_tab_first::OrderResource>()),
        ("tables/editable-cells/text-input-column-1", list_scene::<tables_columns::editable_cells::text_input_column::usage::ProductResource>()),
        ("tables/editable-cells/text-input-column-5", preview!(table: Customer, CustomerPolicy, tables_columns::editable_cells::text_input_column::input_mode::table)),
        ("tables/editable-cells/text-input-column-7", preview!(table: Product, ProductPolicy, tables_columns::editable_cells::text_input_column::prefix::table)),
        ("tables/editable-cells/text-input-column-8", preview!(table: Customer, CustomerPolicy, tables_columns::editable_cells::text_input_column::suffix_icon::table)),
        ("tables/editable-cells/toggle-column-1", list_scene::<tables_columns::editable_cells::toggle_column::usage::ProductResource>()),
        ("tables/editable-cells/toggle-column-4", preview!(table: Product, ProductPolicy, tables_columns::editable_cells::toggle_column::icon::table)),
    ]
}
