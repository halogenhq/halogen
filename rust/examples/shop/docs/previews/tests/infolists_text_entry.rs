//! The preview scenes of docs/infolists/text-entry.

mod common;
mod preview;

use std::process::ExitCode;

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, Product, ProductPolicy};
use common::{Scene, infolist_scene, run};
use preview::preview;
use resources_structure::labels_and_urls::set_record_labels::TeamPolicy;

fn main() -> ExitCode {
    run(
        |region| region.starts_with("infolists/text-entry/"),
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "infolists/text-entry/1",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::usage::infolist),
        ),
        (
            "infolists/text-entry/4",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::prefix::infolist),
        ),
        (
            "infolists/text-entry/5",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::suffix::infolist),
        ),
        (
            "infolists/text-entry/6",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::limit::infolist),
        ),
        (
            "infolists/text-entry/7",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::words::infolist),
        ),
        (
            "infolists/text-entry/8",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::line_clamp::infolist),
        ),
        (
            "infolists/text-entry/9",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::size::infolist),
        ),
        (
            "infolists/text-entry/10",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::font_family::infolist),
        ),
        (
            "infolists/text-entry/11",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon::infolist),
        ),
        (
            "infolists/text-entry/12",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon_color::infolist),
        ),
        (
            "infolists/text-entry/13",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon_position::infolist),
        ),
        (
            "infolists/text-entry/14",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::badge::infolist),
        ),
        (
            "infolists/text-entry/badge-icon",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::badge_icon::infolist),
        ),
        (
            "infolists/text-entry/15",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::color::infolist),
        ),
        (
            "infolists/text-entry/16",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::date::infolist),
        ),
        (
            "infolists/text-entry/17",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::date_time::infolist),
        ),
        (
            "infolists/text-entry/18",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::time::infolist),
        ),
        (
            "infolists/text-entry/19",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::date_style::infolist),
        ),
        (
            "infolists/text-entry/20",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::time_style::infolist),
        ),
        (
            "infolists/text-entry/22",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::timezone::infolist),
        ),
        (
            "infolists/text-entry/24",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::numeric::infolist),
        ),
        (
            "infolists/text-entry/25",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::money::infolist),
        ),
        (
            "infolists/text-entry/money-with",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::money_with::infolist),
        ),
        (
            "infolists/text-entry/phone",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::phone::infolist),
        ),
        (
            "infolists/text-entry/country-name",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::country_name::infolist),
        ),
        (
            "infolists/text-entry/27",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::list::infolist),
        ),
        (
            "infolists/text-entry/avatar",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::avatar::infolist),
        ),
        (
            "infolists/text-entry/28",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::bulleted::infolist),
        ),
        (
            "infolists/text-entry/29",
            infolist_scene::<infolists::text_entry::limit_list::CustomerResource>(),
        ),
        (
            "infolists/text-entry/30",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::separator::infolist),
        ),
        (
            "infolists/text-entry/32",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::html::infolist),
        ),
        (
            "infolists/text-entry/attachments",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::attachments::infolist),
        ),
        (
            "infolists/text-entry/33",
            infolist_scene::<infolists::text_entry::textentryrelationship::ProductResource>(
            ),
        ),
        (
            "infolists/text-entry/without-wrap",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::without_wrap::infolist),
        ),
        (
            "infolists/text-entry/clock-time",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::clock_time::infolist),
        ),
        (
            "infolists/text-entry/since",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::since::infolist),
        ),
        (
            "infolists/text-entry/26",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::locale::infolist),
        ),
        (
            "infolists/text-entry/whole-money",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::whole_money::infolist),
        ),
        (
            "infolists/text-entry/currency-name",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::currency_name::infolist),
        ),
        (
            "infolists/text-entry/language-and-time-zone",
            preview!(infolist: User, TeamPolicy, infolists::text_entry::team::infolist),
        ),
        (
            "infolists/text-entry/limit-list",
            preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::limited::infolist),
        ),
        (
            "infolists/text-entry/31",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::markdown::infolist),
        ),
        (
            "infolists/text-entry/translated",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::translated::infolist),
        ),
        (
            "infolists/text-entry/35",
            preview!(infolist: Product, ProductPolicy, infolists::text_entry::textentrycomputed::infolist),
        ),
        (
            "infolists/text-entry/delivery",
            preview!(infolist: Order, OrderPolicy, infolists::text_entry::loaded::infolist),
        ),
        (
            "infolists/text-entry/peek",
            infolist_scene::<infolists::text_entry::peek::OrderResource>(),
        ),
        (
            "infolists/text-entry/peek-with",
            infolist_scene::<infolists::text_entry::peek_with::OrderResource>(),
        ),
        (
            "infolists/text-entry/36",
            infolist_scene::<infolists::text_entry::aggregates::OrderResource>(),
        ),
    ]
}
