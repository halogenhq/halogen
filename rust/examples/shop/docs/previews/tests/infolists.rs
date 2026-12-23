//! The preview scenes of docs/infolists, but its text entry's, which has a target of
//! its own.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{
    Category, CategoryPolicy, Customer, CustomerPolicy, Order, OrderPolicy, Product,
    ProductPolicy,
};
use common::{Scene, infolist_scene, resource_page_scene, run};
use preview::preview;

// The View page of a resource that shows the infolist.
macro_rules! view_page {
    ($resource:ident, $model:ident::$title:ident, $policy:ident, $infolist:expr) => {{
        use app::models::User;
        use halogen::entries::Infolist;
        use halogen::form::{Form, TextInput};
        use halogen::table::{Table, TextColumn};

        // As in preview!, the resource's code calls its policy with its own bindings.
        type Policy = $policy;
        #[halogen::resource(model = $model, policy = Policy, user = User, record_title_attribute = $model::$title)]
        impl halogen::ResourceHooks for $resource {
            fn infolist(infolist: Infolist<$model>) -> Infolist<$model> {
                $infolist(infolist)
            }

            fn form(form: Form<$model>) -> Form<$model> {
                form.components((TextInput::new($model::$title).required(),))
            }

            fn table(table: Table<$model>) -> Table<$model> {
                table.columns((TextColumn::new($model::$title),))
            }
        }
        resource_page_scene::<$resource>()
    }};
}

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
            "infolists/index/2",
            infolist_scene::<infolists::index::infolist_resource::ProductResource>(),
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
            "infolists/entry-basics/3",
            preview!(infolist: Order, OrderPolicy, infolists::entry_basics::placeholder::infolist),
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
            "infolists/entry-basics/7",
            preview!(infolist: Customer, CustomerPolicy, infolists::entry_basics::url::infolist),
        ),
        (
            "infolists/entry-basics/16",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::infolistcolumns::infolist),
        ),
        (
            "infolists/entry-basics/17",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::sectionlazy::infolist),
        ),
        (
            "infolists/entries/header-url-action",
            view_page!(
                OrderResource,
                Order::number,
                OrderPolicy,
                infolists::entry_basics::sectionheader_url::infolist
            ),
        ),
        (
            "infolists/entries/suffix-url-action",
            view_page!(
                ProductResource,
                Product::name,
                ProductPolicy,
                infolists::entry_basics::suffix_url_action::infolist
            ),
        ),
        (
            "infolists/entry-basics/18",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::sectionvisible::infolist),
        ),
        (
            "infolists/entries/alignment",
            preview!(infolist: Order, OrderPolicy, infolists::entry_basics::alignment::infolist),
        ),
        (
            "infolists/entries/column-span-full",
            preview!(infolist: Order, OrderPolicy, infolists::entry_basics::column_span_full::infolist),
        ),
        (
            "infolists/entries/helper-text",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::helper_text::infolist),
        ),
        (
            "infolists/entries/hidden-label",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::hidden_label::infolist),
        ),
        (
            "infolists/entries/inline-label",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::inline_label::infolist),
        ),
        (
            "infolists/entries/responsive",
            preview!(infolist: Product, ProductPolicy, infolists::entry_basics::responsive::infolist),
        ),
        (
            "infolists/entry-basics/13",
            resource_page_scene::<infolists::entry_basics::suffix_action::OrderResource>(
            ),
        ),
        (
            "infolists/entry-basics/19",
            resource_page_scene::<
                infolists::entry_basics::sectionheader_actions::OrderResource,
            >(),
        ),
        (
            "infolists/entry-basics/21",
            resource_page_scene::<infolists::entry_basics::entries_forms::OrderResource>(
            ),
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
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::false_color::infolist),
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
            "infolists/icon-entry/11",
            preview!(infolist: Customer, CustomerPolicy, infolists::icon_entry::wrap::infolist),
        ),
        (
            "infolists/icon-entry/stored",
            preview!(infolist: Category, CategoryPolicy, infolists::icon_entry::stored::infolist),
        ),
        (
            "infolists/icon-entry/image-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/image-entry-4",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::decorative::infolist),
        ),
        (
            "infolists/icon-entry/image-entry-5",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::disk::infolist),
        ),
        (
            "infolists/icon-entry/image-entry-7",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::default_url::infolist),
        ),
        (
            "infolists/icon-entry/image-entry-8",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::ring::infolist),
        ),
        (
            "infolists/image-entry/circular",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::circular::infolist),
        ),
        (
            "infolists/image-entry/size",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::size::infolist),
        ),
        (
            "infolists/image-entry/square",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::square::infolist),
        ),
        (
            "infolists/image-entry/width",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::image_width::infolist),
        ),
        (
            "infolists/image-entry/wrap",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::wrap::infolist),
        ),
        (
            "infolists/icon-entry/color-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::color_entry::usage::infolist),
        ),
        (
            "infolists/color-and-progress-entries/copyable",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::color_entry::copyable::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::usage::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-3",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::max::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-4",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::max_with::infolist),
        ),
        (
            "infolists/icon-entry/progress-entry-5",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::thresholds::infolist),
        ),
        (
            "infolists/color-and-progress-entries/lower-is-better",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::progress_entry::lower_is_better::infolist),
        ),
        (
            "infolists/icon-entry/code-entry-1",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::code_entry::usage::infolist),
        ),
        (
            "infolists/code-and-key-value-entries/copyable",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::code_entry::copyable::infolist),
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
            "infolists/icon-entry/progress-entry-6",
            infolist_scene::<
                infolists::icon_entry::progress_entry::count::CustomerResource,
            >(),
        ),
        (
            "infolists/icon-entry/progress-entry-7",
            infolist_scene::<infolists::icon_entry::progress_entry::sum::CustomerResource>(
            ),
        ),
        (
            "infolists/image-entry/openable",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::image_entry::openable::infolist),
        ),
        (
            "infolists/file-entry/manual",
            preview!(infolist: Product, ProductPolicy, infolists::file_entry::manual::infolist),
        ),
        (
            "infolists/file-entry/list",
            preview!(infolist: Product, ProductPolicy, infolists::file_entry::list::infolist),
        ),
        (
            "infolists/file-entry/file-names",
            preview!(infolist: Product, ProductPolicy, infolists::file_entry::file_names::infolist),
        ),
        (
            "infolists/sparkline-entry/1",
            infolist_scene::<
                infolists::icon_entry::sparkline_entry::trend::CustomerResource,
            >(),
        ),
        (
            "infolists/sparkline-entry/days",
            infolist_scene::<
                infolists::icon_entry::sparkline_entry::days::CustomerResource,
            >(),
        ),
        (
            "infolists/sparkline-entry/sum",
            infolist_scene::<infolists::icon_entry::sparkline_entry::sum::CustomerResource>(
            ),
        ),
        (
            "infolists/sparkline-entry/color",
            infolist_scene::<
                infolists::icon_entry::sparkline_entry::color::CustomerResource,
            >(),
        ),
        (
            "infolists/sparkline-entry/loaded",
            preview!(infolist: Product, ProductPolicy, infolists::icon_entry::sparkline_entry::loaded::infolist),
        ),
        (
            "infolists/repeatable-entry/1",
            infolist_scene::<infolists::repeatable_entry::usage::CustomerResource>(),
        ),
        (
            "infolists/repeatable-entry/4",
            view_page!(
                CustomerResource,
                Customer::name,
                CustomerPolicy,
                infolists::repeatable_entry::repeatableentrynew_2::infolist
            ),
        ),
        (
            "infolists/repeatable-entry/7",
            view_page!(
                CustomerResource,
                Customer::name,
                CustomerPolicy,
                infolists::repeatable_entry::without_container::infolist
            ),
        ),
        (
            "infolists/repeatable-entry/addresses",
            view_page!(
                CustomerResource,
                Customer::name,
                CustomerPolicy,
                infolists::repeatable_entry::addresses::infolist
            ),
        ),
        (
            "infolists/repeatable-entry/headings",
            preview!(infolist: Customer, CustomerPolicy, infolists::repeatable_entry::headings::infolist),
        ),
    ]
}
