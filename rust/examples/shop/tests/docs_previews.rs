//! Writes the docs' preview scenes, `previews/<region>.json`, from the samples' own
//! builders in `app::docs`, and fails on a stale or obsolete file, as the schema corpus
//! does.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use app::docs::{
    actions, forms, infolists, layouts, notifications, resources, tables, widgets,
};
use app::models::{
    Category, CategoryPolicy, Customer, CustomerPolicy, Order, OrderPolicy, Product,
    ProductPolicy, User,
};
use halogen::action::Actions;
use halogen::entries::Infolist;
use halogen::form::Form;
use halogen::table::Table;
use halogen::widgets::{ChartWidget, Stat, StatsOverviewWidget, WidgetContent};
use halogen::{ModelResource, Notification, Resource, schema};
use pulldown_cmark::{Event, Parser, Tag};
use serde::Serialize;
use serde_json::{Map, Value, json};

trait Sample {
    fn records() -> Value {
        json!([])
    }

    fn option_labels() -> Value {
        json!({})
    }

    fn options() -> Value {
        json!({})
    }
}

impl Sample for Customer {
    fn records() -> Value {
        json!([
            {
                "id": 2,
                "name": "Ethan Carter",
                "email": "ethan.carter@example.com",
                "phone": "+1 415 555 0142",
                "country": "United States",
                "region": "California",
                "newsletters": ["new_arrivals", "offers"],
                "discount": 10,
                "tags": ["wholesale", "vip"],
                "birthday": "1988-04-12",
                "created_at": "2025-11-03T10:15:00Z",
                "contact_channels": ["email", "sms"],
                "orders_count": 7,
                "orders_sum_total": "1149.00",
                "orders_avg_total": "164.14",
                "orders_exists": true,
                "addresses": [
                    {
                        "label": "Home",
                        "street": "1480 Valencia Street",
                        "postal_code": "94110",
                        "city": "San Francisco",
                        "country": "United States",
                        "primary": true,
                    },
                    {
                        "label": "Office",
                        "street": "600 Montgomery Street",
                        "postal_code": "94111",
                        "city": "San Francisco",
                        "country": "United States",
                        "primary": false,
                    },
                ],
                "orders": [
                    { "number": "10263", "status": "shipped", "total": "378.00", "placed_at": "2026-11-14T09:30:00Z" },
                    { "number": "10198", "status": "delivered", "total": "129.00", "placed_at": "2026-10-02T17:41:00Z" },
                    { "number": "10154", "status": "delivered", "total": "64.50", "placed_at": "2026-08-21T11:02:00Z" },
                    { "number": "10121", "status": "delivered", "total": "249.00", "placed_at": "2026-07-09T15:26:00Z" },
                    { "number": "10087", "status": "delivered", "total": "42.00", "placed_at": "2026-05-30T10:13:00Z" },
                    { "number": "10042", "status": "delivered", "total": "199.00", "placed_at": "2026-03-12T19:48:00Z" },
                    { "number": "10013", "status": "delivered", "total": "87.50", "placed_at": "2026-01-18T08:55:00Z" },
                ],
                "orders__number": ["10263", "10198", "10154", "10121", "10087", "10042", "10013"],
            },
            {
                "id": 3,
                "name": "Poppy Turner",
                "email": "poppy.turner@example.com",
                "phone": null,
                "country": "United Kingdom",
                "region": null,
                "newsletters": [],
                "discount": 0,
                "tags": [],
                "birthday": null,
                "created_at": "2025-11-18T16:40:00Z",
                "contact_channels": ["email"],
                "orders_count": 1,
                "orders_sum_total": "129.00",
                "orders_avg_total": "129.00",
                "orders_exists": true,
                "addresses": [],
                "orders": [
                    { "number": "10264", "status": "processing", "total": "129.00", "placed_at": "2026-11-20T14:12:00Z" },
                ],
                "orders__number": ["10264"],
            },
        ])
    }
}

impl Sample for Product {
    fn records() -> Value {
        json!([
            {
                "id": 1,
                "category_id": 5,
                "name": "Aria Wireless Headphones",
                "slug": "aria-wireless-headphones",
                "description": "<p>Over-ear headphones with <strong>active noise cancelling</strong> and 40 hours of battery.</p><ul><li>Folds flat into its case</li><li>USB-C fast charging</li></ul>",
                "sku": "AUD-1001",
                "price": "249.00",
                "stock": 25,
                "status": "active",
                "featured": true,
                "colors": ["#1f2937", "#e5e7eb", "#1d4ed8"],
                "specifications": { "Weight": "250 g", "Battery": "40 hours", "Bluetooth": "5.3" },
                "structured_data": "{\n  \"@context\": \"https://schema.org\",\n  \"@type\": \"Product\",\n  \"brand\": { \"@type\": \"Brand\", \"name\": \"Aria\" },\n  \"gtin13\": \"4006381333931\"\n}",
                "sale_price": "199.00",
                "sale_starts_at": "2026-11-27T00:00:00Z",
                "sale_ends_at": "2026-11-30T23:45:00Z",
                "cost": "118.50",
                "keywords": "over-ear,noise cancelling,bluetooth,travel",
                "category__name": "Headphones",
                "tags": [1, 2, 3, 5],
                "stock_levels": [10, 60],
                "images": ["products/aria-front.jpg", "products/aria-side.jpg", "products/aria-case.jpg"],
                "order_items_exists": true,
            },
            {
                "id": 2,
                "category_id": 5,
                "name": "Pulse Sport Earbuds",
                "slug": "pulse-sport-earbuds",
                "description": "<p>Sweat-proof earbuds that stay put on a run.</p>",
                "sku": "AUD-1002",
                "price": "129.00",
                "stock": 64,
                "status": "active",
                "featured": false,
                "colors": ["#111827"],
                "specifications": { "Weight": "28 g", "Battery": "8 hours" },
                "structured_data": null,
                "sale_price": null,
                "sale_starts_at": null,
                "sale_ends_at": null,
                "cost": "58.00",
                "keywords": "earbuds,running,sweat-proof",
                "category__name": "Headphones",
                "tags": [1, 6],
                "stock_levels": [20, 120],
                "images": ["products/pulse-front.jpg"],
                "order_items_exists": true,
            },
        ])
    }

    fn option_labels() -> Value {
        json!({
            "category_id": "Headphones",
            "tags": [
                { "value": "1", "label": "Wireless" },
                { "value": "2", "label": "Noise cancelling" },
                { "value": "3", "label": "Bestseller" },
                { "value": "5", "label": "Travel" },
            ],
        })
    }

    fn options() -> Value {
        json!({
            "category_id": [
                { "value": "1", "label": "Audio" },
                { "value": "5", "label": "Headphones", "parent": "1" },
                { "value": "6", "label": "Speakers", "parent": "1" },
                { "value": "2", "label": "Kitchen" },
                { "value": "7", "label": "Coffee", "parent": "2" },
                { "value": "8", "label": "Cookware", "parent": "2" },
            ],
            "tags": [
                { "value": "1", "label": "Wireless" },
                { "value": "2", "label": "Noise cancelling" },
                { "value": "3", "label": "Bestseller" },
                { "value": "4", "label": "Gift idea" },
                { "value": "5", "label": "Travel" },
                { "value": "6", "label": "Sport" },
            ],
        })
    }
}

impl Sample for Order {
    fn records() -> Value {
        json!([
            {
                "id": 263,
                "customer_id": 2,
                "customer__name": "Ethan Carter",
                "number": "10263",
                "status": "shipped",
                "total": "378.00",
                "shipping_country": "United States",
                "notes": "Leave the parcel with the building's front desk; the side entrance is locked after 6 pm, so ring the concierge and ask for the parcel room.",
                "placed_at": "2026-11-14T09:30:00Z",
                "shipped_at": "2026-11-15T16:05:00Z",
                "shipping_method": "express",
                "gift_wrap": true,
                "deliver_after": "18:30:00",
                "items": [
                    { "product_id": 1, "quantity": 1, "unit_price": "249.00" },
                    { "product_id": 2, "quantity": 1, "unit_price": "129.00" },
                ],
                "items_count": 2,
                "items_sum_quantity": 2,
            },
            {
                "id": 264,
                "customer_id": 3,
                "customer__name": "Poppy Turner",
                "number": "10264",
                "status": "processing",
                "total": "129.00",
                "shipping_country": "United Kingdom",
                "notes": null,
                "placed_at": "2026-11-20T14:12:00Z",
                "shipped_at": null,
                "shipping_method": "standard",
                "gift_wrap": false,
                "deliver_after": null,
                "items": [{ "product_id": 2, "quantity": 1, "unit_price": "129.00" }],
                "items_count": 1,
                "items_sum_quantity": 1,
            },
            {
                "id": 265,
                "customer_id": 9,
                "customer__name": "Hugo Fontaine",
                "number": "10265",
                "status": "pending",
                "total": "64.50",
                "shipping_country": "France",
                "notes": null,
                "placed_at": "2026-11-21T08:47:00Z",
                "shipped_at": null,
                "shipping_method": "pickup",
                "gift_wrap": false,
                "deliver_after": null,
                "items": [{ "product_id": 3, "quantity": 3, "unit_price": "21.50" }],
                "items_count": 1,
                "items_sum_quantity": 3,
            },
        ])
    }

    fn option_labels() -> Value {
        json!({
            "customer_id": "Ethan Carter",
            "items.product_id": [
                { "value": "1", "label": "Aria Wireless Headphones" },
                { "value": "2", "label": "Pulse Sport Earbuds" },
            ],
        })
    }

    fn options() -> Value {
        json!({
            "customer_id": [
                { "value": "2", "label": "Ethan Carter" },
                { "value": "3", "label": "Poppy Turner" },
                { "value": "9", "label": "Hugo Fontaine" },
            ],
        })
    }
}

impl Sample for Category {
    fn records() -> Value {
        json!([{
            "id": 5,
            "parent_id": 1,
            "name": "Headphones",
            "slug": "headphones",
            "color": "#1d4ed8",
            "position": 0,
            "page": [
                {
                    "type": "banner",
                    "data": { "heading": "Hear every detail", "subheading": "Headphones for the commute, the gym and the studio.", "image": null },
                },
                {
                    "type": "text",
                    "data": { "content": "Every pair ships with a **two-year warranty** and free returns." },
                },
                { "type": "product", "data": { "product_id": 1, "note": "Our pick for long flights" } },
            ],
        }])
    }

    fn option_labels() -> Value {
        json!({ "page.product.product_id": [{ "value": "1", "label": "Aria Wireless Headphones" }] })
    }
}

// A free table or infolist builder goes into a resource of its model, since only a resource names the
// relations of its relationship columns and entries.
macro_rules! preview {
    (table: $model:ident, $policy:ident, $table:expr) => {{
        // The resource's code calls its policy with its own bindings, which an argument's
        // span can't see.
        type Policy = $policy;
        #[halogen::resource(model = $model, policy = Policy, user = User)]
        impl Preview {
            fn form(form: Form<$model>) -> Form<$model> {
                form
            }

            fn table(table: Table<$model>) -> Table<$model> {
                $table(table)
            }
        }
        list_scene::<Preview>()
    }};
    (infolist: $model:ident, $policy:ident, $infolist:expr) => {{
        // The resource's code calls its policy with its own bindings, which an argument's
        // span can't see.
        type Policy = $policy;
        #[halogen::resource(model = $model, policy = Policy, user = User)]
        impl Preview {
            fn infolist(infolist: Infolist<$model>) -> Infolist<$model> {
                $infolist(infolist)
            }

            fn form(form: Form<$model>) -> Form<$model> {
                form
            }

            fn table(table: Table<$model>) -> Table<$model> {
                table
            }
        }
        infolist_scene::<Preview>()
    }};
}

fn scenes() -> Vec<(&'static str, Value)> {
    vec![
        ("actions/confirmation/1", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::ask_user_confirm::CancelOrder>())),
        ("actions/confirmation/3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::show_record_user_confirms_2::CancelOrder>())),
        ("actions/confirmation/4", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::confirmation::ask_password_first::RefundOrder>())),
        ("actions/modals/1", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::give_action_input::Restock>())),
        ("actions/modals/3", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::modals::reuse_relationship_select::ChangeCustomer>())),
        ("actions/modals/4", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::upload_files::AddPhotos>())),
        ("actions/modals/5", action_scene(Actions::<app::admin::resources::CustomerResource>::new().add::<actions::modals::divide_input_steps::TakePhoneOrder>())),
        ("actions/modals/6", action_scene(Actions::<app::admin::resources::ProductResource>::new().add::<actions::modals::offer_another_action_footer::Restock>())),
        ("actions/placing-actions/2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add_resource_action::<actions::placing_actions::run_action_no_record::CancelStaleOrders>())),
        ("actions/write-an-action/2", action_scene(Actions::<app::admin::resources::OrderResource>::new().add::<actions::write_an_action::write_does::CancelOrder>())),
        ("forms/builder/1", form_scene(forms::builder::usage::form(Form::new()))),
        ("forms/checkbox/1", form_scene(forms::checkbox::usage::form(Form::new()))),
        ("forms/checkbox-list/1", form_scene(forms::checkbox_list::usage::form(Form::new()))),
        ("forms/checkbox-list/3", form_scene(forms::checkbox_list::options_1::form(Form::new()))),
        ("forms/checkbox-list/4", form_scene(forms::checkbox_list::enum_options::form(Form::new()))),
        ("forms/checkbox-list/6", form_scene(forms::checkbox_list::descriptions::form(Form::new()))),
        ("forms/checkbox-list/7", form_scene(forms::checkbox_list::disabled_options::form(Form::new()))),
        ("forms/checkbox-list/8", form_scene(forms::checkbox_list::max_items::form(Form::new()))),
        ("forms/checkbox-list/9", form_scene(forms::checkbox_list::columns::form(Form::new()))),
        ("forms/checkbox-list/10", form_scene(forms::checkbox_list::checkboxlistbelongs_many::form(Form::new()))),
        ("forms/code-editor/1", form_scene(forms::code_editor::usage::form(Form::new()))),
        ("forms/color-picker/1", form_scene(forms::color_picker::usage::form(Form::new()))),
        ("forms/date-range-picker/1", form_scene(forms::date_range_picker::usage::form(Form::new()))),
        ("forms/date-range-picker/3", form_scene(forms::date_range_picker::label::form(Form::new()))),
        ("forms/date-range-picker/4", form_scene(forms::date_range_picker::helper_text::form(Form::new()))),
        ("forms/date-range-picker/5", form_scene(forms::date_range_picker::required::form(Form::new()))),
        ("forms/date-range-picker/6", form_scene(forms::date_range_picker::without_time::form(Form::new()))),
        ("forms/date-range-picker/7", form_scene(forms::date_range_picker::without_seconds::form(Form::new()))),
        ("forms/date-range-picker/9", form_scene(forms::date_range_picker::timezone::form(Form::new()))),
        ("forms/date-range-picker/12", form_scene(forms::date_range_picker::visible::form(Form::new()))),
        ("forms/date-time-picker/1", form_scene(forms::date_time_picker::usage::form(Form::new()))),
        ("forms/date-time-picker/3", form_scene(forms::date_time_picker::datepicker::form(Form::new()))),
        ("forms/date-time-picker/6", form_scene(forms::date_time_picker::timezone::form(Form::new()))),
        ("forms/expressions/1", form_scene(forms::expressions::show_field_while_another::form(Form::new()))),
        ("forms/expressions/2", form_scene(forms::expressions::combine_expressions::form(Form::new()))),
        ("forms/expressions/3", form_scene(forms::expressions::require_field_while_expression::form(Form::new()))),
        ("forms/expressions/4", form_scene(forms::expressions::disable_field_while_expression::form(Form::new()))),
        ("forms/expressions/5", form_scene(forms::expressions::show_hide_group_fields::form(Form::new()))),
        ("forms/expressions/7", form_scene(forms::expressions::show_field_some_pages::form(Form::new()))),
        ("forms/expressions/8", form_scene(forms::expressions::show_field_some_pages_2::form(Form::new()))),
        ("forms/field-basics/1", form_scene(forms::field_basics::usage::form(Form::new()))),
        ("forms/field-basics/2", form_scene(forms::field_basics::label::form(Form::new()))),
        ("forms/field-basics/3", form_scene(forms::field_basics::hidden_label::form(Form::new()))),
        ("forms/field-basics/4", form_scene(forms::field_basics::inline_label::form(Form::new()))),
        ("forms/field-basics/5", form_scene(forms::field_basics::placeholder::form(Form::new()))),
        ("forms/field-basics/6", form_scene(forms::field_basics::helper_text::form(Form::new()))),
        ("forms/field-basics/7", form_scene(forms::field_basics::hint::form(Form::new()))),
        ("forms/field-basics/8", form_scene(forms::field_basics::hint_icon::form(Form::new()))),
        ("forms/field-basics/9", form_scene(forms::field_basics::hint_color::form(Form::new()))),
        ("forms/field-basics/11", form_scene(forms::field_basics::label_2::form(Form::new()))),
        ("forms/field-basics/12", form_scene(forms::field_basics::below_content::form(Form::new()))),
        ("forms/field-basics/13", form_scene(forms::field_basics::required::form(Form::new()))),
        ("forms/field-basics/14", form_scene(forms::field_basics::required_2::form(Form::new()))),
        ("forms/field-basics/15", form_scene(forms::field_basics::without_required_mark::form(Form::new()))),
        ("forms/field-basics/21", form_scene(forms::field_basics::disabled::form(Form::new()))),
        ("forms/field-basics/22", form_scene(forms::field_basics::disabled_2::form(Form::new()))),
        ("forms/field-basics/23", form_scene(forms::field_basics::read_only::form(Form::new()))),
        ("forms/field-basics/25", form_scene(forms::field_basics::column_span::form(Form::new()))),
        ("forms/field-basics/26", form_scene(forms::field_basics::column_span_full::form(Form::new()))),
        ("forms/field-basics/27", form_scene(forms::field_basics::column_start::form(Form::new()))),
        ("forms/field-basics/28", form_scene(forms::field_basics::column_order::form(Form::new()))),
        ("forms/field-basics/30", form_scene(forms::field_basics::hint_client_action::form(Form::new()))),
        ("forms/form-actions/4", form_scene(forms::form_actions::clientactionset::form(Form::new()))),
        ("forms/form-actions/5", form_scene(forms::form_actions::clientactioncopy::form(Form::new()))),
        ("forms/index/2", form_scene(forms::index::declare_resource_form::form(Form::new()))),
        ("forms/key-value/1", form_scene(forms::key_value::usage::form(Form::new()))),
        ("forms/key-value/3", form_scene(forms::key_value::without_editing_values::form(Form::new()))),
        ("forms/markdown-editor/1", form_scene(forms::markdown_editor::usage::form(Form::new()))),
        ("forms/markdown-editor/3", form_scene(forms::markdown_editor::without_toolbar_buttons::form(Form::new()))),
        ("forms/markdown-editor/5", form_scene(forms::markdown_editor::images::form(Form::new()))),
        ("forms/one-time-code-input/1", form_scene(forms::one_time_code_input::usage::form(Form::new()))),
        ("forms/one-time-code-input/2", form_scene(forms::one_time_code_input::length::form(Form::new()))),
        ("forms/radio/1", form_scene(forms::radio::usage::form(Form::new()))),
        ("forms/radio/3", form_scene(forms::radio::options_1::form(Form::new()))),
        ("forms/radio/4", form_scene(forms::radio::enum_options::form(Form::new()))),
        ("forms/radio/5", form_scene(forms::radio::boolean::form(Form::new()))),
        ("forms/radio/7", form_scene(forms::radio::descriptions::form(Form::new()))),
        ("forms/radio/8", form_scene(forms::radio::disabled_options::form(Form::new()))),
        ("forms/radio/9", form_scene(forms::radio::inline::form(Form::new()))),
        ("forms/radio/10", form_scene(forms::radio::columns::form(Form::new()))),
        ("forms/radio/11", form_scene(forms::radio::grid_direction::form(Form::new()))),
        ("forms/relationship-select/1", form_scene(forms::relationship_select::usage::form(Form::new()))),
        ("forms/relationship-select/4", form_scene(forms::relationship_select::selectbelongs_many::form(Form::new()))),
        ("forms/relationship-select/5", form_scene(forms::relationship_select::selecttree::form(Form::new()))),
        ("forms/repeater/1", form_scene(forms::repeater::usage::form(Form::new()))),
        ("forms/repeater/7", form_scene(forms::repeater::table::form(Form::new()))),
        ("forms/repeater/8", form_scene(forms::repeater::grid::form(Form::new()))),
        ("forms/repeater/9", form_scene(forms::repeater::simple::form(Form::new()))),
        ("forms/repeater/10", form_scene(forms::repeater::compact::form(Form::new()))),
        ("forms/repeater/11", form_scene(forms::repeater::item_label::form(Form::new()))),
        ("forms/repeater/12", form_scene(forms::repeater::item_numbers::form(Form::new()))),
        ("forms/repeater/14", form_scene(forms::repeater::add_action_label::form(Form::new()))),
        ("forms/repeater/15", form_scene(forms::repeater::add_action_alignment::form(Form::new()))),
        ("forms/repeater/16", form_scene(forms::repeater::add_between::form(Form::new()))),
        ("forms/repeater/17", form_scene(forms::repeater::max_items::form(Form::new()))),
        ("forms/repeater/19", form_scene(forms::repeater::cloneable::form(Form::new()))),
        ("forms/repeater/20", form_scene(forms::repeater::collapsible::form(Form::new()))),
        ("forms/repeater/21", form_scene(forms::repeater::collapsed::form(Form::new()))),
        ("forms/repeater/22", form_scene(forms::repeater::without_adding::form(Form::new()))),
        ("forms/repeater/23", form_scene(forms::repeater::without_deleting::form(Form::new()))),
        ("forms/repeater/25", form_scene(forms::repeater::extra_item_actions::form(Form::new()))),
        ("forms/repeater/26", form_scene(forms::repeater::without_reordering::form(Form::new()))),
        ("forms/repeater/27", form_scene(forms::repeater::reorderable_buttons::form(Form::new()))),
        ("forms/repeater/28", form_scene(forms::repeater::repeaterhas_many::form(Form::new()))),
        ("forms/rich-editor/1", form_scene(forms::rich_editor::usage::form(Form::new()))),
        ("forms/rich-editor/4", form_scene(forms::rich_editor::toolbarbuttongroup::form(Form::new()))),
        ("forms/rich-editor/5", form_scene(forms::rich_editor::without_toolbar_buttons::form(Form::new()))),
        ("forms/rich-editor/8", form_scene(forms::rich_editor::max_height::form(Form::new()))),
        ("forms/rich-editor/11", form_scene(forms::rich_editor::custom_block_2::form(Form::new()))),
        ("forms/rich-editor/13", form_scene(forms::rich_editor::merge_tags::form(Form::new()))),
        ("forms/select/1", form_scene(forms::select::usage::form(Form::new()))),
        ("forms/select/3", form_scene(forms::select::options_1::form(Form::new()))),
        ("forms/select/4", form_scene(forms::select::enum_options::form(Form::new()))),
        ("forms/select/6", form_scene(forms::select::boolean::form(Form::new()))),
        ("forms/select/11", form_scene(forms::select::multiple::form(Form::new()))),
        ("forms/select/13", form_scene(forms::select::reorderable::form(Form::new()))),
        ("forms/select/21", form_scene(forms::select::prefix::form(Form::new()))),
        ("forms/select/22", form_scene(forms::select::suffix::form(Form::new()))),
        ("forms/select/23", form_scene(forms::select::prefix_icon::form(Form::new()))),
        ("forms/select/24", form_scene(forms::select::suffix_icon::form(Form::new()))),
        ("forms/slider/1", form_scene(forms::slider::usage::form(Form::new()))),
        ("forms/slider/4", form_scene(forms::slider::ranges::form(Form::new()))),
        ("forms/tags-input/1", form_scene(forms::tags_input::usage::form(Form::new()))),
        ("forms/tags-input/3", form_scene(forms::tags_input::tagsinputseparated::form(Form::new()))),
        ("forms/tags-input/5", form_scene(forms::tags_input::tag_prefix::form(Form::new()))),
        ("forms/tags-input/6", form_scene(forms::tags_input::tag_suffix::form(Form::new()))),
        ("forms/tags-input/7", form_scene(forms::tags_input::color::form(Form::new()))),
        ("forms/tags-input/9", form_scene(forms::tags_input::reorderable::form(Form::new()))),
        ("forms/tags-input/10", form_scene(forms::tags_input::reorderable_buttons::form(Form::new()))),
        ("forms/text-input/1", form_scene(forms::text_input::usage::form(Form::new()))),
        ("forms/text-input/7", form_scene(forms::text_input::revealable::form(Form::new()))),
        ("forms/text-input/17", form_scene(forms::text_input::prefix::form(Form::new()))),
        ("forms/text-input/18", form_scene(forms::text_input::suffix::form(Form::new()))),
        ("forms/text-input/19", form_scene(forms::text_input::prefix_icon::form(Form::new()))),
        ("forms/text-input/20", form_scene(forms::text_input::suffix_icon::form(Form::new()))),
        ("forms/text-input/23", form_scene(forms::text_input::suffix_client_action::form(Form::new()))),
        ("forms/text-input/24", form_scene(forms::text_input::money::form(Form::new()))),
        ("forms/textarea/1", form_scene(forms::textarea::usage::form(Form::new()))),
        ("forms/textarea/3", form_scene(forms::textarea::rows::form(Form::new()))),
        ("forms/textarea/5", form_scene(forms::textarea::cols::form(Form::new()))),
        ("forms/time-picker/1", form_scene(forms::time_picker::usage::form(Form::new()))),
        ("forms/time-picker/4", form_scene(forms::time_picker::without_seconds::form(Form::new()))),
        ("forms/time-picker/5", form_scene(forms::time_picker::seconds::form(Form::new()))),
        ("forms/time-picker/7", form_scene(forms::time_picker::native::form(Form::new()))),
        ("forms/toggle/1", form_scene(forms::toggle::usage::form(Form::new()))),
        ("forms/toggle/5", form_scene(forms::toggle::off_icon::form(Form::new()))),
        ("forms/toggle/6", form_scene(forms::toggle::off_color::form(Form::new()))),
        ("forms/toggle/7", form_scene(forms::toggle::without_inline::form(Form::new()))),
        ("forms/toggle-buttons/1", form_scene(forms::toggle_buttons::usage::form(Form::new()))),
        ("forms/toggle-buttons/3", form_scene(forms::toggle_buttons::options_1::form(Form::new()))),
        ("forms/toggle-buttons/4", form_scene(forms::toggle_buttons::boolean::form(Form::new()))),
        ("forms/toggle-buttons/5", form_scene(forms::toggle_buttons::multiple::form(Form::new()))),
        ("forms/toggle-buttons/6", form_scene(forms::toggle_buttons::colors::form(Form::new()))),
        ("forms/toggle-buttons/7", form_scene(forms::toggle_buttons::icons::form(Form::new()))),
        ("forms/toggle-buttons/8", form_scene(forms::toggle_buttons::hidden_button_labels::form(Form::new()))),
        ("forms/toggle-buttons/9", form_scene(forms::toggle_buttons::disabled_options::form(Form::new()))),
        ("forms/toggle-buttons/10", form_scene(forms::toggle_buttons::grouped::form(Form::new()))),
        ("forms/toggle-buttons/11", form_scene(forms::toggle_buttons::columns::form(Form::new()))),
        ("forms/toggle-buttons/12", form_scene(forms::toggle_buttons::grid_direction::form(Form::new()))),
        ("forms/toggle-buttons/13", form_scene(forms::toggle_buttons::size::form(Form::new()))),
        ("forms/toggle-buttons/14", form_scene(forms::toggle_buttons::full_width::form(Form::new()))),
        ("forms/validation/2", form_scene(forms::validation::require_value::form(Form::new()))),
        ("infolists/code-entry/1", preview!(infolist: Product, ProductPolicy, infolists::code_entry::usage::infolist)),
        ("infolists/color-entry/1", preview!(infolist: Product, ProductPolicy, infolists::color_entry::usage::infolist)),
        ("infolists/entry-basics/1", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::usage::infolist)),
        ("infolists/entry-basics/2", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::label::infolist)),
        ("infolists/entry-basics/4", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_span::infolist)),
        ("infolists/entry-basics/5", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_start::infolist)),
        ("infolists/entry-basics/6", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::column_order::infolist)),
        ("infolists/entry-basics/16", preview!(infolist: Product, ProductPolicy, infolists::entry_basics::infolistcolumns::infolist)),
        ("infolists/icon-entry/1", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::usage::infolist)),
        ("infolists/icon-entry/4", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::boolean::infolist)),
        ("infolists/icon-entry/5", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::true_icon::infolist)),
        ("infolists/icon-entry/6", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::true_color::infolist)),
        ("infolists/icon-entry/7", preview!(infolist: Customer, CustomerPolicy, infolists::icon_entry::false_color::infolist)),
        ("infolists/icon-entry/8", preview!(infolist: Order, OrderPolicy, infolists::icon_entry::icons::infolist)),
        ("infolists/icon-entry/9", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::icon_only::infolist)),
        ("infolists/icon-entry/10", preview!(infolist: Product, ProductPolicy, infolists::icon_entry::size::infolist)),
        ("infolists/key-value-entry/1", preview!(infolist: Product, ProductPolicy, infolists::key_value_entry::usage::infolist)),
        ("infolists/key-value-entry/4", preview!(infolist: Product, ProductPolicy, infolists::key_value_entry::value_label::infolist)),
        ("infolists/repeatable-entry/1", infolist_scene::<infolists::repeatable_entry::usage::CustomerResource>()),
        ("infolists/repeatable-entry/4", preview!(infolist: Customer, CustomerPolicy, infolists::repeatable_entry::repeatableentrynew_2::infolist)),
        ("infolists/repeatable-entry/7", preview!(infolist: Customer, CustomerPolicy, infolists::repeatable_entry::without_container::infolist)),
        ("infolists/text-entry/1", infolist_scene::<infolists::text_entry::usage::OrderResource>()),
        ("infolists/text-entry/4", preview!(infolist: Order, OrderPolicy, infolists::text_entry::prefix::infolist)),
        ("infolists/text-entry/5", preview!(infolist: Product, ProductPolicy, infolists::text_entry::suffix::infolist)),
        ("infolists/text-entry/6", preview!(infolist: Product, ProductPolicy, infolists::text_entry::limit::infolist)),
        ("infolists/text-entry/7", preview!(infolist: Product, ProductPolicy, infolists::text_entry::words::infolist)),
        ("infolists/text-entry/8", preview!(infolist: Order, OrderPolicy, infolists::text_entry::line_clamp::infolist)),
        ("infolists/text-entry/9", preview!(infolist: Product, ProductPolicy, infolists::text_entry::size::infolist)),
        ("infolists/text-entry/10", preview!(infolist: Product, ProductPolicy, infolists::text_entry::font_family::infolist)),
        ("infolists/text-entry/11", preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon::infolist)),
        ("infolists/text-entry/12", preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon_color::infolist)),
        ("infolists/text-entry/13", preview!(infolist: Order, OrderPolicy, infolists::text_entry::icon_position::infolist)),
        ("infolists/text-entry/14", preview!(infolist: Order, OrderPolicy, infolists::text_entry::badge::infolist)),
        ("infolists/text-entry/15", preview!(infolist: Product, ProductPolicy, infolists::text_entry::color::infolist)),
        ("infolists/text-entry/16", preview!(infolist: Order, OrderPolicy, infolists::text_entry::date::infolist)),
        ("infolists/text-entry/17", preview!(infolist: Order, OrderPolicy, infolists::text_entry::date_time::infolist)),
        ("infolists/text-entry/18", preview!(infolist: Order, OrderPolicy, infolists::text_entry::time::infolist)),
        ("infolists/text-entry/19", preview!(infolist: Order, OrderPolicy, infolists::text_entry::date_style::infolist)),
        ("infolists/text-entry/20", preview!(infolist: Order, OrderPolicy, infolists::text_entry::time_style::infolist)),
        ("infolists/text-entry/22", preview!(infolist: Order, OrderPolicy, infolists::text_entry::timezone::infolist)),
        ("infolists/text-entry/24", preview!(infolist: Product, ProductPolicy, infolists::text_entry::numeric::infolist)),
        ("infolists/text-entry/25", preview!(infolist: Order, OrderPolicy, infolists::text_entry::money::infolist)),
        ("infolists/text-entry/27", preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::list::infolist)),
        ("infolists/text-entry/28", preview!(infolist: Customer, CustomerPolicy, infolists::text_entry::bulleted::infolist)),
        ("infolists/text-entry/29", infolist_scene::<infolists::text_entry::limit_list::CustomerResource>()),
        ("infolists/text-entry/30", preview!(infolist: Product, ProductPolicy, infolists::text_entry::separator::infolist)),
        ("infolists/text-entry/32", preview!(infolist: Product, ProductPolicy, infolists::text_entry::html::infolist)),
        ("infolists/text-entry/33", infolist_scene::<infolists::text_entry::textentryrelationship::ProductResource>()),
        ("layouts/compose/1", form_scene(layouts::compose::group_related_fields_sections::form(Form::new()))),
        ("layouts/compose/2", form_scene(layouts::compose::set_forms_columns::form(Form::new()))),
        ("layouts/compose/3", form_scene(layouts::compose::container_sizes::form(Form::new()))),
        ("layouts/compose/4", form_scene(layouts::compose::group_fields_tabs::form(Form::new()))),
        ("layouts/compose/5", form_scene(layouts::compose::set_labels_beside_inputs::form(Form::new()))),
        ("layouts/compose/7", form_scene(layouts::compose::list_sections_above_form::form(Form::new()))),
        ("layouts/content/1", form_scene(layouts::content::usage::form(Form::new()))),
        ("layouts/content/2", form_scene(layouts::content::new::form(Form::new()))),
        ("layouts/content/3", form_scene(layouts::content::description::form(Form::new()))),
        ("layouts/content/4", form_scene(layouts::content::status::form(Form::new()))),
        ("layouts/content/5", form_scene(layouts::content::icon::form(Form::new()))),
        ("layouts/content/6", form_scene(layouts::content::color::form(Form::new()))),
        ("layouts/content/7", form_scene(layouts::content::footer_actions::form(Form::new()))),
        ("layouts/content/8", form_scene(layouts::content::control_actions::form(Form::new()))),
        ("layouts/content/9", form_scene(layouts::content::empty_state::form(Form::new()))),
        ("layouts/content/10", form_scene(layouts::content::primetext::form(Form::new()))),
        ("layouts/content/12", form_scene(layouts::content::primeunorderedlist::form(Form::new()))),
        ("layouts/fused-group/1", form_scene(layouts::fused_group::usage::form(Form::new()))),
        ("layouts/grid-and-flex/1", form_scene(layouts::grid_and_flex::usage::form(Form::new()))),
        ("layouts/grid-and-flex/2", form_scene(layouts::grid_and_flex::column_span::form(Form::new()))),
        ("layouts/grid-and-flex/3", form_scene(layouts::grid_and_flex::forms_grid::form(Form::new()))),
        ("layouts/grid-and-flex/4", form_scene(layouts::grid_and_flex::from::form(Form::new()))),
        ("layouts/section-and-fieldset/1", form_scene(layouts::section_and_fieldset::usage::form(Form::new()))),
        ("layouts/section-and-fieldset/2", form_scene(layouts::section_and_fieldset::description::form(Form::new()))),
        ("layouts/section-and-fieldset/3", form_scene(layouts::section_and_fieldset::icon::form(Form::new()))),
        ("layouts/section-and-fieldset/5", form_scene(layouts::section_and_fieldset::compact::form(Form::new()))),
        ("layouts/section-and-fieldset/6", form_scene(layouts::section_and_fieldset::secondary::form(Form::new()))),
        ("layouts/section-and-fieldset/7", form_scene(layouts::section_and_fieldset::collapsible::form(Form::new()))),
        ("layouts/section-and-fieldset/8", form_scene(layouts::section_and_fieldset::collapsed::form(Form::new()))),
        ("layouts/section-and-fieldset/9", form_scene(layouts::section_and_fieldset::fieldsets_unframed_groups::form(Form::new()))),
        ("layouts/section-and-fieldset/10", form_scene(layouts::section_and_fieldset::without_border::form(Form::new()))),
        ("layouts/section-and-fieldset/11", form_scene(layouts::section_and_fieldset::without_border_2::form(Form::new()))),
        ("layouts/section-and-fieldset/12", form_scene(layouts::section_and_fieldset::columns::form(Form::new()))),
        ("layouts/section-and-fieldset/13", form_scene(layouts::section_and_fieldset::inline_label::form(Form::new()))),
        ("layouts/tabs/1", form_scene(layouts::tabs::usage::form(Form::new()))),
        ("layouts/tabs/3", form_scene(layouts::tabs::active_tab::form(Form::new()))),
        ("layouts/tabs/4", form_scene(layouts::tabs::without_container::form(Form::new()))),
        ("layouts/tabs/5", form_scene(layouts::tabs::inline_label::form(Form::new()))),
        ("layouts/tabs/6", form_scene(layouts::tabs::tabbadge::form(Form::new()))),
        ("layouts/tabs/7", form_scene(layouts::tabs::tabbadge_color::form(Form::new()))),
        ("layouts/tabs/8", form_scene(layouts::tabs::tabbadge_count::form(Form::new()))),
        ("layouts/wizard/1", form_scene(layouts::wizard::usage::form(Form::new()))),
        ("layouts/wizard/2", form_scene(layouts::wizard::completed_icon::form(Form::new()))),
        ("notifications/broadcast/3", notification_scene(notifications::broadcast::send_durable_live_feedback_2::low_stock_notification())),
        ("notifications/broadcast/5", notification_scene(notifications::broadcast::address_several_recipients_2::sold_out_notification())),
        ("notifications/database/5", notification_scene(notifications::database::send_notification_user_2::low_stock_notification())),
        ("notifications/database/7", notification_scene(notifications::database::queue_delivery_several_users_2::sold_out_notification())),
        ("notifications/database/9", notification_scene(notifications::database::queue_delivery_several_users_4::cancelled_notification())),
        ("notifications/reference/1", notification_scene(notifications::reference::usage::saved_notification())),
        ("notifications/reference/2", notification_scene(notifications::reference::status::notification())),
        ("notifications/reference/3", notification_scene(notifications::reference::status_2::notification())),
        ("notifications/reference/4", notification_scene(notifications::reference::status_3::notification())),
        ("notifications/reference/5", notification_scene(notifications::reference::body::stock_notification())),
        ("notifications/reference/6", notification_scene(notifications::reference::background::gift_notification())),
        ("notifications/reference/7", notification_scene(notifications::reference::icon::shipping_notification())),
        ("notifications/reference/8", notification_scene(notifications::reference::icon_2::shipping_notification())),
        ("notifications/reference/9", notification_scene(notifications::reference::actions::order_notification())),
        ("notifications/reference/12", notification_scene(notifications::reference::lifetime::price_list_notification())),
        ("resources/definition/1", resource_page_scene::<resources::definition::usage::OrderResource>("index", |record| resources::definition::usage::form(Form::new()).format_states(record).unwrap())),
        ("resources/edit-page/5", resource_page_scene::<resources::edit_page::add_header_actions::OrderResource>("edit", |record| resources::edit_page::add_header_actions::form(Form::new()).format_states(record).unwrap())),
        ("resources/edit-page/7", resource_page_scene::<resources::edit_page::save_one_section_own::ProductResource>("edit", |record| resources::edit_page::save_one_section_own::form(Form::new()).format_states(record).unwrap())),
        ("resources/index/2", resource_page_scene::<resources::index::record_workflow::CustomerResource>("index", |record| resources::index::record_workflow::form(Form::new()).format_states(record).unwrap())),
        ("resources/list-page/1", resource_page_scene::<resources::list_page::offer_header_actions::OrderResource>("index", |record| resources::list_page::offer_header_actions::form(Form::new()).format_states(record).unwrap())),
        ("resources/list-page/3", resource_page_scene::<resources::list_page::split_list_tabs::OrderResource>("index", |record| resources::list_page::split_list_tabs::form(Form::new()).format_states(record).unwrap())),
        ("resources/simple-resources/1", resource_page_scene::<resources::simple_resources::declare_modal_editing::CategoryResource>("index", |record| resources::simple_resources::declare_modal_editing::form(Form::new()).format_states(record).unwrap())),
        ("resources/soft-deletes/3", resource_page_scene::<resources::soft_deletes::configure_resource::CustomerResource>("index", |record| resources::soft_deletes::configure_resource::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/1", resource_page_scene::<resources::view_page::build_read_only_summary::OrderResource>("view", |record| resources::view_page::build_read_only_summary::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/3", resource_page_scene::<resources::view_page::separate_reading_editing_2::OrderResource>("view", |record| resources::view_page::separate_reading_editing_2::form(Form::new()).format_states(record).unwrap())),
        ("resources/view-page/4", resource_page_scene::<resources::view_page::place_record_operations_header::OrderResource>("view", |record| resources::view_page::place_record_operations_header::form(Form::new()).format_states(record).unwrap())),
        ("tables/checkbox-column/1", list_scene::<tables::checkbox_column::usage::ProductResource>()),
        ("tables/color-column/1", list_scene::<tables::color_column::usage::ProductResource>()),
        ("tables/column-basics/1", list_scene::<tables::column_basics::usage::CustomerResource>()),
        ("tables/column-basics/2", list_scene::<tables::column_basics::label::CustomerResource>()),
        ("tables/column-basics/3", preview!(table: Order, OrderPolicy, tables::column_basics::header_tooltip::table)),
        ("tables/column-basics/4", list_scene::<tables::column_basics::wrap_header::CustomerResource>()),
        ("tables/column-basics/5", preview!(table: Order, OrderPolicy, tables::column_basics::sortable::table)),
        ("tables/column-basics/6", preview!(table: Customer, CustomerPolicy, tables::column_basics::searchable::table)),
        ("tables/column-basics/12", list_scene::<tables::column_basics::alignment::CustomerResource>()),
        ("tables/editable-cells/1", list_scene::<tables::editable_cells::add_editable_columns::ProductResource>()),
        ("tables/empty-state/1", list_scene::<tables::empty_state::word_list::ProductResource>()),
        ("tables/filter-basics/1", list_scene::<tables::filter_basics::usage::OrderResource>()),
        ("tables/grouping/1", list_scene::<tables::grouping::offer_groups::OrderResource>()),
        ("tables/grouping/3", preview!(table: Order, OrderPolicy, tables::grouping::group_start::table)),
        ("tables/icon-column/1", list_scene::<tables::icon_column::usage::OrderResource>()),
        ("tables/icon-column/3", list_scene::<tables::icon_column::icons::OrderResource>()),
        ("tables/icon-column/4", list_scene::<tables::icon_column::colors::OrderResource>()),
        ("tables/icon-column/5", preview!(table: Order, OrderPolicy, tables::icon_column::size::table)),
        ("tables/icon-column/6", preview!(table: Product, ProductPolicy, tables::icon_column::boolean::table)),
        ("tables/icon-column/7", preview!(table: Product, ProductPolicy, tables::icon_column::true_icon::table)),
        ("tables/icon-column/8", preview!(table: Product, ProductPolicy, tables::icon_column::false_icon::table)),
        ("tables/icon-column/9", preview!(table: Product, ProductPolicy, tables::icon_column::true_color::table)),
        ("tables/icon-column/10", preview!(table: Product, ProductPolicy, tables::icon_column::false_color::table)),
        ("tables/icon-column/14", preview!(table: Order, OrderPolicy, tables::icon_column::sortable::table)),
        ("tables/icon-column/15", list_scene::<tables::icon_column::iconcolumnlist::CustomerResource>()),
        ("tables/icon-column/16", preview!(table: Customer, CustomerPolicy, tables::icon_column::wrap::table)),
        ("tables/icon-column/17", list_scene::<tables::icon_column::iconcolumnexists::CustomerResource>()),
        ("tables/index/2", list_scene::<tables::index::table_resource::ProductResource>()),
        ("tables/layout/3", preview!(table: Order, OrderPolicy, tables::layout::head_columns_together::table)),
        ("tables/layout/4", preview!(table: Order, OrderPolicy, tables::layout::let_users_arrange_columns::table)),
        ("tables/pagination/1", list_scene::<tables::pagination::pick_page_sizes::OrderResource>()),
        ("tables/pagination/6", preview!(table: Category, CategoryPolicy, tables::pagination::show_every_record_one::table)),
        ("tables/query-filter/4", list_scene::<tables::query_filter::default::OrderResource>()),
        ("tables/relationship-columns/1", list_scene::<tables::relationship_columns::usage::OrderResource>()),
        ("tables/relationship-columns/2", list_scene::<tables::relationship_columns::textcolumnrelationship::OrderResource>()),
        ("tables/relationship-columns/3", list_scene::<tables::relationship_columns::textcolumncount::CustomerResource>()),
        ("tables/relationship-columns/4", list_scene::<tables::relationship_columns::textcolumnexists::ProductResource>()),
        ("tables/relationship-columns/5", list_scene::<tables::relationship_columns::textcolumnsum::CustomerResource>()),
        ("tables/relationship-columns/6", list_scene::<tables::relationship_columns::textcolumnavg::CustomerResource>()),
        ("tables/search/1", list_scene::<tables::search::make_column_searchable::OrderResource>()),
        ("tables/search/3", list_scene::<tables::search::word_box_pace_search::OrderResource>()),
        ("tables/search/6", preview!(table: Customer, CustomerPolicy, tables::search::give_column_own_search::table)),
        ("tables/select-column/1", list_scene::<tables::select_column::usage::OrderResource>()),
        ("tables/select-column/4", preview!(table: Order, OrderPolicy, tables::select_column::options_1::table)),
        ("tables/sort/1", list_scene::<tables::sort::let_users_sort_column::OrderResource>()),
        ("tables/sort/2", preview!(table: Customer, CustomerPolicy, tables::sort::set_default_order::table)),
        ("tables/sort/4", preview!(table: Order, OrderPolicy, tables::sort::put_empty_values_first::table)),
        ("tables/tabs/1", list_scene::<tables::tabs::add_tabs::OrderResource>()),
        ("tables/tabs/4", list_scene::<tables::tabs::open_another_tab_first::OrderResource>()),
        ("tables/text-column/1", list_scene::<tables::text_column::usage::OrderResource>()),
        ("tables/text-column/5", preview!(table: Customer, CustomerPolicy, tables::text_column::searchable::table)),
        ("tables/text-column/7", preview!(table: Customer, CustomerPolicy, tables::text_column::searchable_individually::table)),
        ("tables/text-column/8", preview!(table: Customer, CustomerPolicy, tables::text_column::without_global_search::table)),
        ("tables/text-column/9", preview!(table: Order, OrderPolicy, tables::text_column::description::table)),
        ("tables/text-column/10", preview!(table: Order, OrderPolicy, tables::text_column::prefix::table)),
        ("tables/text-column/11", preview!(table: Product, ProductPolicy, tables::text_column::suffix::table)),
        ("tables/text-column/12", preview!(table: Order, OrderPolicy, tables::text_column::placeholder::table)),
        ("tables/text-column/13", preview!(table: Customer, CustomerPolicy, tables::text_column::default::table)),
        ("tables/text-column/16", preview!(table: Order, OrderPolicy, tables::text_column::wrap::table)),
        ("tables/text-column/17", preview!(table: Order, OrderPolicy, tables::text_column::line_clamp::table)),
        ("tables/text-column/18", preview!(table: Product, ProductPolicy, tables::text_column::size::table)),
        ("tables/text-column/19", preview!(table: Product, ProductPolicy, tables::text_column::weight::table)),
        ("tables/text-column/20", preview!(table: Product, ProductPolicy, tables::text_column::font_family::table)),
        ("tables/text-column/21", preview!(table: Order, OrderPolicy, tables::text_column::icon::table)),
        ("tables/text-column/22", preview!(table: Product, ProductPolicy, tables::text_column::copyable::table)),
        ("tables/text-column/24", preview!(table: Product, ProductPolicy, tables::text_column::badge::table)),
        ("tables/text-column/25", preview!(table: Customer, CustomerPolicy, tables::text_column::color::table)),
        ("tables/text-column/26", preview!(table: Order, OrderPolicy, tables::text_column::colors::table)),
        ("tables/text-column/27", preview!(table: Product, ProductPolicy, tables::text_column::labels::table)),
        ("tables/text-formatting/1", preview!(table: Product, ProductPolicy, tables::text_formatting::usage::table)),
        ("tables/text-formatting/2", preview!(table: Customer, CustomerPolicy, tables::text_formatting::date::table)),
        ("tables/text-formatting/3", preview!(table: Order, OrderPolicy, tables::text_formatting::date_time::table)),
        ("tables/text-formatting/4", preview!(table: Order, OrderPolicy, tables::text_formatting::time::table)),
        ("tables/text-formatting/5", preview!(table: Order, OrderPolicy, tables::text_formatting::since::table)),
        ("tables/text-formatting/6", preview!(table: Order, OrderPolicy, tables::text_formatting::date_style::table)),
        ("tables/text-formatting/7", preview!(table: Order, OrderPolicy, tables::text_formatting::time_style::table)),
        ("tables/text-formatting/12", preview!(table: Order, OrderPolicy, tables::text_formatting::timezone::table)),
        ("tables/text-formatting/14", preview!(table: Product, ProductPolicy, tables::text_formatting::money::table)),
        ("tables/text-formatting/15", preview!(table: Product, ProductPolicy, tables::text_formatting::divide::table)),
        ("tables/text-formatting/16", preview!(table: Order, OrderPolicy, tables::text_formatting::locale::table)),
        ("tables/text-formatting/18", preview!(table: Product, ProductPolicy, tables::text_formatting::list::table)),
        ("tables/text-formatting/19", preview!(table: Product, ProductPolicy, tables::text_formatting::bulleted::table)),
        ("tables/text-formatting/20", preview!(table: Product, ProductPolicy, tables::text_formatting::limit_list::table)),
        ("tables/text-formatting/21", preview!(table: Product, ProductPolicy, tables::text_formatting::expandable_limited_list::table)),
        ("tables/text-formatting/22", preview!(table: Order, OrderPolicy, tables::text_formatting::separator::table)),
        ("tables/text-formatting/24", preview!(table: Product, ProductPolicy, tables::text_formatting::html::table)),
        ("tables/text-input-column/1", list_scene::<tables::text_input_column::usage::ProductResource>()),
        ("tables/text-input-column/5", preview!(table: Customer, CustomerPolicy, tables::text_input_column::input_mode::table)),
        ("tables/text-input-column/7", preview!(table: Product, ProductPolicy, tables::text_input_column::prefix::table)),
        ("tables/text-input-column/8", preview!(table: Customer, CustomerPolicy, tables::text_input_column::suffix_icon::table)),
        ("tables/toggle-column/1", list_scene::<tables::toggle_column::usage::ProductResource>()),
        ("tables/toggle-column/4", preview!(table: Product, ProductPolicy, tables::toggle_column::icon::table)),
        ("widgets/charts/2", widget_scene(widgets::charts::chart_kinds::chart())),
        ("widgets/charts/4", widget_scene(widgets::charts::chart_kinds_3::chart())),
        ("widgets/charts/5", widget_scene(widgets::charts::category_data::chart())),
        ("widgets/charts/11", widget_scene(widgets::charts::empty_content::chart())),
        ("widgets/stats/2", widget_scene(widgets::stats::cards::overview())),
        ("widgets/stats/4", widget_scene(widgets::stats::supplied_values::stat())),
        ("widgets/stats/9", widget_scene(widgets::stats::money::stat())),
        ("widgets/stats/10", widget_scene(widgets::stats::icons::stat())),
        ("widgets/stats/11", widget_scene(widgets::stats::descriptions::stat())),
        ("widgets/stats/13", widget_scene(widgets::stats::colors::stat())),
        ("widgets/stats/14", widget_scene(widgets::stats::links::stat())),
    ]
}

impl Sample for actions::modals::divide_input_steps::PhoneOrderInput {}
impl Sample for actions::modals::give_action_input::RestockInput {}
impl Sample for actions::modals::offer_another_action_footer::RestockAndActivateInput {}
impl Sample for actions::modals::offer_another_action_footer::RestockInput {}
impl Sample for actions::modals::reuse_relationship_select::ChangeCustomerInput {}
impl Sample for actions::modals::upload_files::AddPhotosInput {}
impl Sample for forms::field_basics::placeholder::ContactInput {}
impl Sample for forms::one_time_code_input::length::ConfirmPhoneInput {}
impl Sample for forms::one_time_code_input::usage::ConfirmPhoneInput {}
impl Sample for forms::rich_editor::custom_block_2::ProductCard {}
impl Sample for forms::rich_editor::merge_tags::OrderEmail {}
impl Sample for forms::text_input::revealable::TeamMember {}
impl Sample for layouts::content::empty_state::CustomerAddressInput {}

fn record<M: Sample>() -> Value {
    M::records()[0].clone()
}

fn last_record<M: Sample>() -> Value {
    M::records().as_array().unwrap().last().unwrap().clone()
}

fn form_scene<M: Sample + 'static>(form: Form<M>) -> Value {
    let (operation, record) = match M::records()[0].is_null() {
        true => ("create", json!({})),
        false => ("edit", form.format_states(record::<M>()).unwrap()),
    };
    json!({
        "form": form.to_schema(),
        "operation": operation,
        "record": record,
        "props": { "optionLabels": M::option_labels() },
        "options": M::options(),
    })
}

fn list_scene<R>() -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let resource = R::default().schema().declared();
    let table = &resource.table;
    let words_empty_state = table.empty_state_heading.is_some()
        || table.empty_state_description.is_some()
        || table.empty_state_icon.is_some();
    let records = match words_empty_state {
        true => json!([]),
        false => R::Model::records(),
    };
    json!({ "resource": resource, "records": records })
}

fn list_state(name: &str, scene: &mut Value) {
    let table = scene["resource"]["table"].clone();
    let level = |level: &Value| Level {
        column: level["column"].as_str().unwrap().to_owned(),
        descending: level["descending"] == true,
    };
    let mut query = Query {
        sort: std::iter::once(&table["defaultSort"])
            .filter(|level| level.is_object())
            .chain(table["defaultSortThen"].as_array().into_iter().flatten())
            .map(level)
            .collect(),
        group: table["defaultGroup"]
            .as_object()
            .map(|_| level(&table["defaultGroup"])),
        nulls_first: false,
    };
    if let Some(chosen) = chosen_query(name) {
        query = chosen;
    }
    let filters: Map<String, Value> = table["filters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|filter| !filter["default"].is_null())
        .map(|filter| {
            (
                filter["name"].as_str().unwrap().to_owned(),
                filter["default"].clone(),
            )
        })
        .collect();
    let counted: Vec<&str> = (table["tabs"].as_array().into_iter().flatten())
        .filter(|tab| tab["badgeCount"] == true)
        .map(|tab| tab["name"].as_str().unwrap())
        .collect();
    if query.sort.is_empty()
        && query.group.is_none()
        && filters.is_empty()
        && counted.is_empty()
    {
        return;
    }

    let records = scene["records"].as_array_mut().unwrap();
    for filter in table["filters"].as_array().into_iter().flatten() {
        let Some(value) = filters.get(filter["name"].as_str().unwrap()) else {
            continue;
        };
        let keeps = keeps(name, filter, value);
        records.retain(|record| keeps(record));
    }
    let mut levels: Vec<Level> = query.group.iter().chain(&query.sort).cloned().collect();
    levels.push(Level {
        column: "id".to_owned(),
        descending: levels.last().is_some_and(|level| level.descending),
    });
    records.sort_by(|a, b| {
        levels
            .iter()
            .map(|level| {
                compare(
                    &a[&level.column],
                    &b[&level.column],
                    level.descending,
                    query.nulls_first,
                )
            })
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
    });

    let sort: Vec<Value> = query
        .sort
        .iter()
        .map(|level| json!({ "name": level.column, "descending": level.descending }))
        .collect();
    let mut props = json!({ "query": { "sort": sort, "filters": filters } });
    if let Some(group) = &query.group {
        let is_date = table["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|offered| {
                offered["name"] == group.column.as_str() && offered["date"] == true
            });
        assert!(
            is_date,
            "{name} groups by `{}`, and a preview titles a date group's days alone",
            group.column
        );
        let mut groups: Vec<Value> = Vec::new();
        for (index, record) in records.iter().enumerate() {
            let day = record[&group.column].as_str().map(|at| at[..10].to_owned());
            match groups.last_mut() {
                Some(last) if last["key"].as_str() == day.as_deref() => {
                    last["count"] = json!(last["count"].as_u64().unwrap() + 1);
                }
                _ => groups.push(
                    json!({ "key": day, "title": day, "start": index, "count": 1 }),
                ),
            }
        }
        props["query"]["group"] =
            json!({ "name": group.column, "descending": group.descending });
        props["groups"] = json!(groups);
    }
    if !counted.is_empty() {
        let counts: Map<String, Value> = counted
            .into_iter()
            .map(|tab| {
                (
                    tab.to_owned(),
                    json!(
                        records
                            .iter()
                            .filter(|record| in_tab(name, tab, record))
                            .count()
                    ),
                )
            })
            .collect();
        props["tabCounts"] = json!(counts);
    }
    scene["props"] = props;
}

fn in_tab(name: &str, tab: &str, record: &Value) -> bool {
    match name {
        // Each status's tab keeps the orders of that status.
        "tables/tabs/1" => record["status"] == tab,
        _ => panic!("{name}: which records the tab `{tab}` counts is the server's"),
    }
}

fn chosen_query(name: &str) -> Option<Query> {
    let level = |column: &str, descending| Level {
        column: column.to_owned(),
        descending,
    };
    match name {
        "tables/grouping/1" => Some(Query {
            group: Some(level("placed_at", true)),
            ..Query::default()
        }),
        "tables/sort/4" => Some(Query {
            sort: vec![level("shipped_at", false)],
            nulls_first: true,
            ..Query::default()
        }),
        _ => None,
    }
}

fn keeps(name: &str, filter: &Value, value: &Value) -> Box<dyn Fn(&Value) -> bool> {
    let column = filter["name"].as_str().unwrap().to_owned();
    match (filter["component"].as_str().unwrap(), name) {
        ("SelectFilter", _) => {
            let values: Vec<Value> = match value {
                Value::Array(values) => values.clone(),
                value => vec![value.clone()],
            };
            let name = name.to_owned();
            Box::new(move |record| {
                let value = (record.get(&column))
                    .unwrap_or_else(|| panic!("{name}: the records hold no `{column}` that its select filter reads"));
                values.contains(value)
            })
        }
        // `open`, the orders to ship.
        ("QueryFilter", "tables/query-filter/4") => Box::new(|order| {
            ["pending", "processing"].contains(&order["status"].as_str().unwrap())
        }),
        (component, _) => panic!(
            "{name}: which records the {component} `{column}` keeps by default is the server's"
        ),
    }
}

#[derive(Clone)]
struct Level {
    column: String,
    descending: bool,
}

#[derive(Default)]
struct Query {
    sort: Vec<Level>,
    group: Option<Level>,
    nulls_first: bool,
}

fn compare(a: &Value, b: &Value, descending: bool, nulls_first: bool) -> Ordering {
    let number = |value: &Value| match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    };
    let missing = match nulls_first {
        true => Ordering::Less,
        false => Ordering::Greater,
    };
    let order = match (a.is_null(), b.is_null()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return missing,
        (false, true) => return missing.reverse(),
        _ => match (number(a), number(b)) {
            (Some(a), Some(b)) => a.total_cmp(&b),
            _ => a
                .as_str()
                .unwrap_or_default()
                .cmp(b.as_str().unwrap_or_default()),
        },
    };
    match descending {
        true => order.reverse(),
        false => order,
    }
}

fn infolist_scene<R>() -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let infolist =
        serde_json::to_value(R::default().schema().declared().infolist).unwrap();
    let mut record = record::<R::Model>();
    entry_states(&infolist, &mut record);
    json!({ "infolist": infolist, "record": record })
}

fn action_scene<R>(actions: Actions<R>) -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let actions = serde_json::to_value(actions.to_schema()).unwrap();
    let action = &actions[0];
    let mut scene = json!({ "actions": actions, "open": action["name"], "resource": R::default().schema().declared() });
    if action["isResourceAction"] != true {
        scene["record"] = last_record::<R::Model>();
    }
    scene
}

trait Content {
    fn component(&self) -> &'static str;

    fn data(self) -> Value;
}

impl Content for StatsOverviewWidget {
    fn component(&self) -> &'static str {
        Self::COMPONENT
    }

    fn data(self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

impl Content for ChartWidget {
    fn component(&self) -> &'static str {
        Self::COMPONENT
    }

    fn data(self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

impl Content for Stat {
    fn component(&self) -> &'static str {
        StatsOverviewWidget::COMPONENT
    }

    fn data(self) -> Value {
        StatsOverviewWidget::new([self]).data()
    }
}

impl<const N: usize> Content for [Stat; N] {
    fn component(&self) -> &'static str {
        StatsOverviewWidget::COMPONENT
    }

    fn data(self) -> Value {
        StatsOverviewWidget::new(self).data()
    }
}

impl<T: Content> Content for laravel::Result<T> {
    fn component(&self) -> &'static str {
        self.as_ref().unwrap().component()
    }

    fn data(self) -> Value {
        self.unwrap().data()
    }
}

fn widget_scene(content: impl Content) -> Value {
    json!({
        "widgets": [{ "name": "preview", "component": content.component() }],
        "data": { "preview": content.data() },
    })
}

fn notification_scene(notification: Notification) -> Value {
    json!({ "toasts": [schema::Notification::from(notification)] })
}

fn resource_page_scene<R>(page: &str, form_states: impl Fn(Value) -> Value) -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let resource = R::default();
    let (schema, headers) = (
        resource.schema().declared(),
        resource.schema().page_headers(),
    );
    let header_actions = match page {
        "index" => headers.index,
        "create" => headers.create,
        "edit" => headers.edit,
        _ => headers.view,
    };
    let infolist = serde_json::to_value(&schema.infolist).unwrap();
    let mut scene = json!({
        "resourcePage": page,
        "resource": schema,
        "headerActions": header_actions,
        "props": { "optionLabels": R::Model::option_labels() },
        "options": R::Model::options(),
    });
    match page {
        "index" => {
            scene["records"] = R::Model::records();
            scene["simple"] = resource.identity().is_simple().into();
        }
        "create" => {}
        "view" if !infolist.is_null() => {
            let mut record = record::<R::Model>();
            entry_states(&infolist, &mut record);
            scene["record"] = record;
        }
        "edit" => scene["record"] = form_states(last_record::<R::Model>()),
        _ => scene["record"] = form_states(record::<R::Model>()),
    }
    scene
}

fn entry_states(schema: &Value, record: &mut Value) {
    match schema {
        Value::Object(object)
            if object.get("component") == Some(&json!("RepeatableEntry")) =>
        {
            let name = object["name"].as_str().unwrap();
            if let Some(Value::Array(items)) = record.get_mut(name) {
                for item in items {
                    *item = json!({ "values": item.take(), "urls": {} });
                }
            }
        }
        Value::Object(object) => object
            .values()
            .for_each(|value| entry_states(value, record)),
        Value::Array(values) => {
            values.iter().for_each(|value| entry_states(value, record))
        }
        _ => {}
    }
}

fn names(schema: &Value, found: &mut Vec<String>) {
    match schema {
        Value::Object(object) => {
            if let (Some(_), Some(Value::String(name))) =
                (object.get("component"), object.get("name"))
            {
                found.push(name.clone());
            } else {
                object.values().for_each(|value| names(value, found));
            }
        }
        Value::Array(values) => values.iter().for_each(|value| names(value, found)),
        _ => {}
    }
}

fn missing(scene: &Value) -> Vec<String> {
    let (schema, record) = match scene {
        _ if scene["operation"] == "create" => return Vec::new(),
        _ if scene.get("form").is_some() => (&scene["form"], &scene["record"]),
        _ if scene.get("infolist").is_some() => (&scene["infolist"], &scene["record"]),
        // An action's modal holds its input's fields, which start empty, and a widget and
        // a toast name no record.
        _ if scene.get("actions").is_some()
            || scene.get("widgets").is_some()
            || scene.get("toasts").is_some() =>
        {
            return Vec::new();
        }
        _ if scene["resourcePage"] == "create" => return Vec::new(),
        _ if scene["resourcePage"] == "view"
            && !scene["resource"]["infolist"].is_null() =>
        {
            (&scene["resource"]["infolist"], &scene["record"])
        }
        _ if scene.get("record").is_some() => {
            (&scene["resource"]["form"], &scene["record"])
        }
        _ if scene["records"] == json!([]) => return Vec::new(),
        _ => (&scene["resource"]["table"]["columns"], &scene["records"][0]),
    };
    let mut found = Vec::new();
    names(schema, &mut found);
    found.retain(|name| record.get(name).is_none());
    found
}

/// The regions that the Rust pages include with a `preview`, which the site draws by
/// name.
fn previewed() -> BTreeSet<String> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/rust");
    let mut pages = Vec::new();
    committed(&docs, &mut pages);
    let mut found = BTreeSet::new();
    for page in pages
        .into_iter()
        .filter(|page| page.extension().is_some_and(|extension| extension == "md"))
    {
        let markdown = fs::read_to_string(&page).unwrap();
        for (event, range) in Parser::new(&markdown).into_offset_iter() {
            let source = markdown[range].trim();
            if let Event::Start(Tag::Paragraph) = event
                && let Some(specifier) = source
                    .strip_prefix("::include[")
                    .and_then(|rest| rest.split_once(']'))
                && specifier.1.contains("preview=")
                && let Some((_, region)) = specifier.0.rsplit_once('#')
            {
                found.insert(region.to_owned());
            }
        }
    }
    found
}

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("previews")
}

fn pretty(value: &Value) -> String {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    value.serialize(&mut serializer).unwrap();
    String::from_utf8(out).unwrap() + "\n"
}

fn committed(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            committed(&path, files);
        } else {
            files.push(path);
        }
    }
}

#[test]
fn the_previews_are_what_the_docs_samples_produce() {
    let directory = directory();
    let scenes = scenes();
    let mapped: BTreeSet<String> =
        scenes.iter().map(|(name, _)| (*name).to_owned()).collect();
    let previewed = previewed();
    assert_eq!(
        mapped, previewed,
        "`scenes` maps each region that a page includes with a `preview` to the builder that the region shows"
    );
    let (mut stale, mut empty, mut written) = (Vec::new(), Vec::new(), Vec::new());
    for (name, mut scene) in scenes {
        if scene.get("records").is_some() {
            list_state(name, &mut scene);
        }
        let missing = missing(&scene);
        if !missing.is_empty() {
            empty.push(format!("{name}: {missing:?}"));
        }
        let path = directory.join(format!("{name}.json"));
        written.push(path.clone());
        let current = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        if current.as_ref() != Some(&scene) {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, pretty(&scene)).unwrap();
            stale.push(name.to_owned());
        }
    }
    let mut files = Vec::new();
    committed(&directory, &mut files);
    for file in files.into_iter().filter(|file| !written.contains(file)) {
        fs::remove_file(&file).unwrap();
        stale.push(file.display().to_string());
    }
    assert!(
        empty.is_empty(),
        "these previews show a field, column or entry that their record holds no value for; add it to the \
         model's `Sample`: {empty:?}"
    );
    assert!(
        stale.is_empty(),
        "the docs' previews were stale and have been regenerated: {stale:?}. Commit the new files"
    );
}
