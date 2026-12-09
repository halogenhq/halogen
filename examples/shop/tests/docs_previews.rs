//! Writes the scenes of the docs' live previews, `examples/shop/previews/<section>/<page>/<n>.json`,
//! from the pages' own samples: `build.rs` includes each sample whose fence has a `preview`, the `n`th
//! fenced code block of its page, and its `scene` calls the sample's builder. A scene is what
//! `@halogenhq/conformance` mounts without a server: a resource's form on its Edit page, its list page,
//! its infolist, an action's modal open over its page's header, a widget, or a resource's whole page,
//! over a few of the seed's records, which the site draws with the React renderer under the sample.
//!
//! As the schema corpus does, the test rewrites a stale file and fails, so that a sample's change shows
//! in the committed scene, and removes the scene of a sample that no longer asks for a preview.

use std::fs;
use std::path::{Path, PathBuf};

// The samples name the shop's models and resources as `crate::models` and `crate::admin`, as code in its
// crate does.
use app::admin;
use app::models::{self, Category, Customer, Order, Product, User};
use halogen::action::Actions;
use halogen::form::Form;
use halogen::widgets::{ChartWidget, Stat, StatsOverviewWidget, WidgetContent};
use halogen::{ModelResource, Resource};
use serde::Serialize;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/docs_previews.rs"));

/// The records that a model's previews show, as the page receives them, with the labels of the records that their
/// relationship fields choose (by path for a select in a list's items), and the options that those
/// fields load, by field, as the field's `fields/{field}/options` endpoint answers them, which the
/// preview frame answers for it. A sample's own input struct has no records, and its form shows on a
/// Create page.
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

/// The first record of `M`'s samples.
fn record<M: Sample>() -> Value {
    M::records()[0].clone()
}

/// Its model's last sample record, which the actions and the Edit page's header run on: its order waits
/// to ship, as the actions on an order mostly ask.
fn last_record<M: Sample>() -> Value {
    M::records().as_array().unwrap().last().unwrap().clone()
}

/// A form on the Edit page of its model's first sample record, or on a Create page when the model has
/// no records.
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

/// A resource's list page over its model's sample records.
fn list_scene<R>() -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    json!({ "resource": R::default().schema(), "records": R::Model::records() })
}

/// A resource's infolist on the View page of its model's first sample record.
fn infolist_scene<R>() -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let infolist = serde_json::to_value(R::default().schema().infolist).unwrap();
    let mut record = record::<R::Model>();
    entry_states(&infolist, &mut record);
    json!({ "infolist": infolist, "record": record })
}

/// The header of the action's page, its resource's last sample record's, or the resource's list for an
/// action that runs on no record, with the action's modal open as a click on its trigger opens it.
fn action_scene<R>(actions: Actions<R>) -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let actions = serde_json::to_value(actions.to_schema()).unwrap();
    let action = &actions[0];
    let mut scene = json!({ "actions": actions, "open": action["name"], "resource": R::default().schema() });
    if action["isResourceAction"] != true {
        scene["record"] = last_record::<R::Model>();
    }
    scene
}

/// What a widget shows, from a sample's free function: a stats overview, a stat or stats in an overview of
/// their own, or a chart.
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

/// A widget of `content` on a dashboard, with its data as the page receives it.
fn widget_scene(content: impl Content) -> Value {
    json!({
        "widgets": [{ "name": "preview", "component": content.component() }],
        "data": { "preview": content.data() },
    })
}

/// A resource's whole `page`, `index`, `create`, `edit` or `view`, with the actions of its header: its list
/// over its model's sample records, its Edit page of the last, or its View page of the first, which fills
/// every entry, with the form's states that `form_states` formats.
fn resource_page_scene<R>(page: &str, form_states: impl Fn(Value) -> Value) -> Value
where
    R: ModelResource + Resource<User> + Default,
    R::Model: Sample,
{
    let resource = R::default();
    let (schema, headers) = (resource.schema(), resource.page_headers());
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
            scene["simple"] = resource.is_simple().into();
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

/// The items of the record's repeatable entries as the View page sends them, each item's values with
/// the URLs of its entries: `{ "values": …, "urls": {} }`.
fn entry_states(schema: &Value, record: &mut Value) {
    match schema {
        Value::Object(object) if object.get("component") == Some(&json!("RepeatableEntry")) => {
            let name = object["name"].as_str().unwrap();
            if let Some(Value::Array(items)) = record.get_mut(name) {
                for item in items {
                    *item = json!({ "values": item.take(), "urls": {} });
                }
            }
        }
        Value::Object(object) => object.values().for_each(|value| entry_states(value, record)),
        Value::Array(values) => values.iter().for_each(|value| entry_states(value, record)),
        _ => {}
    }
}

/// The names of the fields, columns and entries that `schema` holds, at any depth of its layouts. A
/// named component's own components, such as a repeater's, read its value rather than the record.
fn names(schema: &Value, found: &mut Vec<String>) {
    match schema {
        Value::Object(object) => {
            if let (Some(_), Some(Value::String(name))) = (object.get("component"), object.get("name")) {
                found.push(name.clone());
            } else {
                object.values().for_each(|value| names(value, found));
            }
        }
        Value::Array(values) => values.iter().for_each(|value| names(value, found)),
        _ => {}
    }
}

/// What the scene shows that its record holds no value for: a renamed column, or a sample that
/// reaches a column the model's samples leave out.
fn missing(scene: &Value) -> Vec<String> {
    let (schema, record) = match scene {
        _ if scene["operation"] == "create" => return Vec::new(),
        _ if scene.get("form").is_some() => (&scene["form"], &scene["record"]),
        _ if scene.get("infolist").is_some() => (&scene["infolist"], &scene["record"]),
        // An action's modal holds its input's fields, which start empty, and a widget names no record.
        _ if scene.get("actions").is_some() || scene.get("widgets").is_some() => return Vec::new(),
        _ if scene["resourcePage"] == "create" => return Vec::new(),
        _ if scene["resourcePage"] == "view" && !scene["resource"]["infolist"].is_null() => {
            (&scene["resource"]["infolist"], &scene["record"])
        }
        _ if scene.get("record").is_some() => (&scene["resource"]["form"], &scene["record"]),
        _ => (&scene["resource"]["table"]["columns"], &scene["records"][0]),
    };
    let mut found = Vec::new();
    names(schema, &mut found);
    found.retain(|name| record.get(name).is_none());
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
    let (mut stale, mut empty, mut written) = (Vec::new(), Vec::new(), Vec::new());
    for (name, scene) in scenes() {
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
