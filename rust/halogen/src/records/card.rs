use std::collections::{BTreeMap, BTreeSet};

use laravel::str::Str;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::query::ListQuery;
use super::shape::{column_labels, entry_labels, labelled, text};
use super::{Asked, ExposedSchema, ResourceError, UserRecords};
use crate::PanelUser;
use crate::entries::reading_paths;
use crate::form::Operation;
use crate::form::fields::rich_editor::{Piece, escape, is_tag, pieces, unescape};
use crate::icon_nodes;
use crate::offered::unread_column;
use crate::resource::pages::summarizes;
use crate::resource::{Narrowing, PageForm, option_labels};
use crate::schema::props::{RecordUrls, RecordView, ResourceRecord};
use crate::schema::{
    self, CELL_STATES, CURRENCIES, Component, ContainerSize, DateFormat, EntryBase, EntryStates, IconEntry, MAX_VALUES,
    RECORD_COLOR, RECORD_LOCALES, RECORD_TITLE, Responsive, TableWidgetData, TextEntry,
};
use crate::widgets::{named_columns, urls_outside_the_list};

/// The most records that a card holds, since a client cuts a long answer.
pub(crate) const CARD_ROWS: u32 = 10;

const LONGEST_TEXT: usize = 500;

// The columns and the entries that a card has the code for. The rest are the host's own, files, images and code.
const COLUMNS: [&str; 9] = [
    "TextColumn",
    "IconColumn",
    "ColorColumn",
    "ToggleColumn",
    "CheckboxColumn",
    "SelectColumn",
    "TextInputColumn",
    "ProgressColumn",
    "SparklineColumn",
];
const ENTRIES: [&str; 7] = [
    "TextEntry",
    "IconEntry",
    "ColorEntry",
    "KeyValueEntry",
    "ProgressEntry",
    "SparklineEntry",
    "RepeatableEntry",
];

/// A page of records that a card draws, which asks the server for nothing more.
pub(crate) struct CardTable {
    pub(crate) data: TableWidgetData,
    /// How many records match. None for a store that doesn't count its records.
    pub(crate) count: Option<u64>,
    pub(crate) schema: ExposedSchema,
    /// The columns that the card was asked for and has no code to draw.
    pub(crate) not_drawn: Vec<String>,
}

impl CardTable {
    /// The rows as the model reads them, each with its key.
    pub(crate) fn told(&self) -> Vec<Value> {
        let (route_key, table) = (&self.data.resource.record_route_key_name, &self.data.resource.table);
        let labels = column_labels(table);
        let rows = self.data.records["data"].as_array().into_iter().flatten();
        rows.filter_map(Value::as_object)
            .map(|row| {
                let key = row.get(route_key).and_then(text);
                let shown = table.columns.iter().filter_map(|column| {
                    let value = row.get(&column.name)?.clone();
                    Some((column.name.clone(), value))
                });
                json!({ "key": key, "attributes": labelled(shown.collect(), &labels) })
            })
            .collect()
    }
}

/// The record as the model reads it, whose title and values `view` shows.
pub(crate) fn told_record(view: &RecordView) -> laravel::Result<Value> {
    let labels = match &view.resource.infolist {
        Some(infolist) => entry_labels(infolist)?,
        None => Map::new(),
    };
    Ok(json!({
        "resource": view.resource.slug,
        "key": view.record.0.get(&view.resource.record_route_key_name).and_then(text),
        "title": view.record.0.get(RECORD_TITLE),
        "attributes": labelled(view.record.0.clone(), &labels),
    }))
}

impl<U: PanelUser> UserRecords<'_, U> {
    /// Whether the resource says itself what a program reads of a record, which has no columns to draw.
    pub(crate) fn is_represented(&self) -> bool {
        self.exposure().representation.is_some()
    }

    // Whether the program reads every field. A function of the host's, such as a cell's tooltip or a record's URL, may
    // read one that is kept out.
    pub(crate) fn is_whole(&self) -> bool {
        self.exposure().excluded_fields().is_empty()
    }

    /// The first `size` records that `request` matches, in the columns named, or else every one that a card draws. The
    /// program doesn't read the records that the columns named by `closed` choose.
    pub(crate) async fn card_table(
        &self,
        request: ListQuery,
        names: &[String],
        size: u32,
        closed: &[&str],
    ) -> Result<CardTable, ResourceError> {
        Ok(self.drawn_table(request, names, size, closed).await?)
    }

    async fn drawn_table(
        &self,
        request: ListQuery,
        names: &[String],
        size: u32,
        closed: &[&str],
    ) -> laravel::Result<CardTable> {
        let (lens, Asked { schema, mut query }) = self.asked(request).await?;
        let mut invalid = InvalidInput::new();
        for (index, name) in names.iter().enumerate() {
            if !schema.columns.contains(&name.as_str()) {
                invalid.add(format!("columns[{index}]"), unread_column(name, &schema.columns));
            }
        }
        if !invalid.is_empty() {
            return Err(invalid.into());
        }
        let list = self.over(lens.as_ref());
        let resource = list.resource();
        let answer = resource.schema().schema_answer(Some(self.user)).await?;
        let mut declared = resource.schema().schema_for(&answer);
        let mut columns = std::mem::take(&mut declared.table.columns);
        columns.retain(|column| {
            schema.columns.contains(&column.name.as_str()) && COLUMNS.contains(&column.component.as_str())
        });
        let mut not_drawn = names.to_vec();
        not_drawn.retain(|name| !columns.iter().any(|column| column.name == *name));
        if !names.is_empty() {
            columns = named_columns(columns, names);
        }
        let mut declared = still(declared, columns);
        declared.icon_nodes = icon_nodes::of(&declared);
        (query.page, query.per_page) = (None, Some(size.into()));
        let withheld = self.exposure().excluded_fields().to_vec();
        let narrowing = Narrowing::of_client(self.interface, withheld, CARD_ROWS.into()).counting();
        let mut index = resource
            .reads()
            .index(Some(self.user), query.clone(), narrowing)
            .await?;
        let (count, _) = index.matching(schema.count_limit);
        let is_whole = self.is_whole();
        // A title that no hook of the host's gives comes from its column.
        let is_titled = is_whole
            || !resource.identity().has_own_title()
                && declared
                    .table
                    .columns
                    .iter()
                    .any(|column| Some(&column.name) == declared.record_title_attribute.as_ref());
        let rows: Vec<Value> = match index.records.get_mut("data").map(Value::take) {
            Some(Value::Array(rows)) => rows
                .into_iter()
                .filter_map(|row| match row {
                    Value::Object(row) => Some(Value::Object(drawn_row(row, &declared, (is_whole, is_titled), closed))),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let urls = if is_whole { index.record_urls } else { BTreeMap::new() };
        let urls = urls_outside_the_list(resource, &index.can, urls)?;
        let summaries = if summarizes(&declared.table) {
            list.summaries(query.clone(), None).await?
        } else {
            None
        };
        let data = TableWidgetData {
            resource: declared,
            records: page(rows, count, size),
            record_icon_nodes: if is_whole {
                index.record_icon_nodes
            } else {
                schema::IconNodes::default()
            },
            record_urls: (!urls.is_empty()).then_some(RecordUrls(urls)),
            query: serde_json::from_value(serde_json::to_value(query)?)?,
            summaries,
            ..TableWidgetData::default()
        };
        Ok(CardTable {
            data,
            count,
            schema,
            not_drawn,
        })
    }

    /// The record of `key` as its infolist shows it, or its form where it has none, without what a card has no code for
    /// and the fields named by `closed`, whose related records the program doesn't read.
    pub(crate) async fn card_record(&self, key: &str, closed: &[&str]) -> laravel::Result<RecordView> {
        let resource = self.resource();
        let entries = self.panel.entry_resources(resource);
        let mut seen = reading_paths(resource.reads().view_record(Some(self.user), key, &entries)).await?;
        let form = match seen.form().filter(|_| seen.infolist().is_none()) {
            Some(PageForm::OfRecord(form)) => Some(form.clone()),
            Some(PageForm::Seen(access)) => Some(resource.schema().form_schema_for(access)),
            None => None,
        };
        let (access, urls) = (seen.infolist().cloned(), seen.take_entry_urls());
        let drawn = seen.values().as_object().cloned().unwrap_or_default();
        let title = self.title_of(seen.record()).ok();
        let read = self.for_program(seen).await?.into_values();
        let route_key = resource.identity().record_route_key_name();
        let key = read.get(route_key).cloned().unwrap_or_else(|| Value::from(key));

        let is_whole = self.is_whole();
        let mut states = EntryStates::default();
        let mut infolist = match (resource.schema().infolist(), access, form) {
            (Some(spec), Some(access), _) => {
                let whole = spec.to_schema_for(&access);
                let shown = components_in(&serde_json::to_value(whole.components)?);
                let names: Vec<String> = spec
                    .all_entries()
                    .map(|entry| entry.entry.base().name())
                    .filter(|name| {
                        read.contains_key(*name) && shown.get(*name).is_some_and(|entry| tells(entry, is_whole))
                    })
                    .map(str::to_owned)
                    .collect();
                let peeked = spec.peeked(&access, Some(&names));
                peeked.add_states(&mut states, drawn, urls);
                let html: BTreeSet<&str> = spec
                    .all_entries()
                    .filter(|shown| shown.entry.renders_html() && !shown.entry.base().is_hidden_on(Operation::View))
                    .map(|shown| shown.entry.base().name())
                    .collect();
                fit(&mut states.values, &read, &html);
                states.icon_nodes = spec.value_icons(&states.values);
                schema::Infolist {
                    locales: whole.locales,
                    ..peeked.schema
                }
            }
            (_, _, Some(form)) => schema::Infolist {
                components: self.form_entries(&form, &read, closed, &mut states.values).await?,
                ..schema::Infolist::default()
            },
            _ => schema::Infolist::default(),
        };
        infolist.columns = Responsive::new(1).from(ContainerSize::Md, 2);
        if !is_whole {
            states.urls.clear();
            states
                .values
                .retain(|name, _| !name.starts_with('$') || name == RECORD_LOCALES);
        }
        let mut record = states.values;
        record.insert(route_key.to_owned(), key);
        record.insert(RECORD_TITLE.to_owned(), json!(title));
        let answer = resource.schema().schema_answer(Some(self.user)).await?;
        let mut declared = still(resource.schema().schema_for(&answer), Vec::new());
        declared.icon_nodes = icon_nodes::of(&infolist);
        declared.icon_nodes.extend(states.icon_nodes);
        declared.infolist = Some(infolist);
        Ok(RecordView {
            resource: declared,
            record: ResourceRecord(record),
            entry_urls: states.urls,
            ..RecordView::default()
        })
    }

    // The entries that show the fields of `form`, whose values go to `values`: each as `read` has it, or the label of a
    // choice.
    async fn form_entries(
        &self,
        form: &schema::Form,
        read: &Map<String, Value>,
        closed: &[&str],
        values: &mut Map<String, Value>,
    ) -> laravel::Result<Vec<Component>> {
        let shown = components_in(&serde_json::to_value(&form.components)?);
        let mut names: Vec<&str> = Vec::new();
        for field in self.resource().schema().form_fields() {
            let name = field.name();
            let is_shown = !field.is_hidden_on(Operation::View) && shown.contains_key(name) && read.contains_key(name);
            if is_shown && !closed.contains(&name) && !names.contains(&name) {
                names.push(name);
            }
        }
        let held: Map<String, Value> = names
            .iter()
            .filter_map(|name| Some(((*name).to_owned(), read.get(*name)?.clone())))
            .collect();
        let held = Value::Object(held);
        let mut labels = option_labels(self.panel, Some(self.user), self.resource(), &held, Operation::View).await?;
        let mut entries = Vec::new();
        for name in names {
            let field = &shown[name];
            let mut value = chosen(held[name].clone(), labels.remove(name), field);
            let Some(entry) = entry_of(name, field, &value) else {
                continue;
            };
            if let (Some("RichEditor"), Value::String(html)) = (component_of(field), &value) {
                value = Value::String(plain_text(html));
            }
            shorten(&mut value, false);
            values.insert(name.to_owned(), value);
            entries.push(entry);
        }
        Ok(entries)
    }
}

// What a card reads of a resource to draw `columns`, without what asks the server for more.
fn still(resource: schema::Resource, columns: Vec<schema::Column>) -> schema::Resource {
    let table = resource.table;
    schema::Resource {
        form: schema::Form {
            columns: Responsive::new(1),
            ..schema::Form::default()
        },
        table: schema::Table {
            columns: columns
                .into_iter()
                .map(|column| schema::Column {
                    sortable: false,
                    searchable: false,
                    searchable_individually: false,
                    ..column
                })
                .collect(),
            columns_layout: table.columns_layout,
            column_groups: table.column_groups,
            column_borders: table.column_borders,
            content_grid: table.content_grid,
            density: table.density,
            striped: table.striped,
            locales: table.locales,
            without_stacked_on_mobile: table.without_stacked_on_mobile,
            without_pagination: true,
            default_pagination_page_option: CARD_ROWS.into(),
            max_selectable_records: table.max_selectable_records,
            filters_layout: table.filters_layout,
            filters_form_columns: table.filters_form_columns,
            ..schema::Table::default()
        },
        v: resource.v,
        slug: resource.slug,
        model_label: resource.model_label,
        plural_model_label: resource.plural_model_label,
        navigation_label: resource.navigation_label,
        record_route_key_name: resource.record_route_key_name,
        record_title_attribute: resource.record_title_attribute,
        ..schema::Resource::default()
    }
}

// The row with the values of the card's columns alone, what a function of the host's gives them when `is_whole`, and its
// title when `is_titled`. A cell's label is the title of the record that it chooses.
fn drawn_row(
    row: Map<String, Value>,
    resource: &schema::Resource,
    (is_whole, is_titled): (bool, bool),
    closed: &[&str],
) -> Map<String, Value> {
    let column = |name: &str| resource.table.columns.iter().find(|column| column.name == name);
    row.into_iter()
        .filter_map(|(name, mut value)| {
            match name.as_str() {
                name if name == resource.record_route_key_name => {}
                RECORD_TITLE if is_titled => shorten(&mut value, false),
                RECORD_COLOR if is_whole => {}
                RECORD_LOCALES | CELL_STATES | MAX_VALUES | CURRENCIES if is_whole || name == RECORD_LOCALES => {
                    value.as_object_mut()?.retain(|name, _| column(name).is_some());
                }
                CELL_STATES => {
                    let cells = value.as_object_mut()?;
                    cells.retain(|name, cell| {
                        let is_named = column(name).is_some() && !closed.contains(&name.as_str());
                        let label = cell.get("label").filter(|_| is_named).cloned();
                        *cell = json!({ "label": label });
                        label.is_some()
                    });
                    if cells.is_empty() {
                        return None;
                    }
                }
                name => shorten(&mut value, column(name)?.props.get("html") == Some(&Value::Bool(true))),
            }
            Some((name, value))
        })
        .collect()
}

fn page(rows: Vec<Value>, count: Option<u64>, size: u32) -> Value {
    let from = (!rows.is_empty()).then_some(1);
    let to = (!rows.is_empty()).then_some(rows.len());
    let mut page = json!({
        "current_page": 1, "data": rows, "first_page_url": null, "from": from, "next_page_url": null, "path": null,
        "per_page": size, "prev_page_url": null, "to": to,
    });
    if let (Some(count), Some(page)) = (count, page.as_object_mut()) {
        page.extend([
            ("last_page".to_owned(), json!(1)),
            ("last_page_url".to_owned(), Value::Null),
            ("links".to_owned(), json!([])),
            ("total".to_owned(), json!(count)),
        ]);
    }
    page
}

// The components of `value` that have a name, by it, those in its layouts too. The items of a repeatable entry are its
// own.
fn components_in(value: &Value) -> Map<String, Value> {
    fn collect(value: &Value, components: &mut Map<String, Value>) {
        match value {
            Value::Object(component) => match (component.get("component"), component.get("name")) {
                (Some(_), Some(Value::String(name))) => {
                    components.entry(name.as_str()).or_insert_with(|| value.clone());
                }
                _ => component.values().for_each(|value| collect(value, components)),
            },
            Value::Array(items) => items.iter().for_each(|item| collect(item, components)),
            _ => {}
        }
    }
    let mut components = Map::new();
    collect(value, &mut components);
    components
}

fn component_of(component: &Value) -> Option<&str> {
    component.get("component")?.as_str()
}

// Whether a card draws `entry`, and those of its items, which name columns of their own.
fn tells(entry: &Value, is_whole: bool) -> bool {
    let is_drawn = component_of(entry).is_some_and(|component| ENTRIES.contains(&component));
    if !is_drawn || component_of(entry) != Some("RepeatableEntry") {
        return is_drawn;
    }
    let items = components_in(&json!([entry.get("schema"), entry.get("children")]));
    is_whole && items.values().all(|item| tells(item, is_whole))
}

// `value` as the labels of its options, those that `label` found or `field` offers, or as it is without one.
fn chosen(value: Value, label: Option<Value>, field: &Value) -> Value {
    fn add(options: Option<&Value>, known: &mut Map<String, Value>) {
        for option in options.and_then(Value::as_array).into_iter().flatten() {
            if let (Some(value), Some(label)) = (option.get("value").and_then(text), option.get("label")) {
                known.insert(value, label.clone());
            }
            add(option.get("options"), known);
        }
    }
    if let Some(label @ Value::String(_)) = label {
        return label;
    }
    let mut known = Map::new();
    add(field.get("options"), &mut known);
    add(label.as_ref(), &mut known);
    let named = |value: Value| {
        let label = text(&value).and_then(|value| known.get(&value).cloned());
        label.unwrap_or(value)
    };
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(named).collect()),
        value => named(value),
    }
}

// The entry that draws `value`, the value of `field`. An object, or a list of them, has none.
fn entry_of(name: &str, field: &Value, value: &Value) -> Option<Component> {
    let entry = EntryBase {
        name: name.to_owned(),
        label: field
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        ..EntryBase::default()
    };
    let shown = match value {
        Value::Object(_) => return None,
        Value::Bool(_) => {
            return Some(
                IconEntry {
                    entry,
                    boolean: true,
                    ..IconEntry::default()
                }
                .into(),
            );
        }
        Value::Array(items) if items.iter().any(|item| text(item).is_none()) => return None,
        Value::Array(_) => TextEntry {
            entry,
            badge: true,
            ..TextEntry::default()
        },
        // A day is the one that the moment behind it has in UTC, as its picker shows it.
        _ if component_of(field) == Some("DateTimePicker") && field.get("withoutTime") == Some(&Value::Bool(true)) => {
            TextEntry {
                entry,
                format: Some(DateFormat::DateOnly),
                timezone: Some("UTC".to_owned()),
                ..TextEntry::default()
            }
        }
        _ if component_of(field) == Some("DateTimePicker") => TextEntry {
            entry,
            format: Some(DateFormat::DateAndTime),
            timezone: field.get("timezone").and_then(Value::as_str).map(str::to_owned),
            ..TextEntry::default()
        },
        _ => TextEntry {
            entry,
            ..TextEntry::default()
        },
    };
    Some(shown.into())
}

// Cuts `states`, what the entries of `shown` show, to what a card shows, with the record's own values of `read`.
// `html` names the columns that an entry renders as HTML, whatever others show.
fn fit(states: &mut Map<String, Value>, read: &Map<String, Value>, html: &BTreeSet<&str>) {
    for (name, value) in states {
        let is_html = html.contains(name.as_str());
        if let Some(own) = read.get(name).filter(|_| !is_html) {
            *value = own.clone();
        }
        shorten(value, is_html);
    }
}

// Cuts each text of `value` to what a card shows. HTML loads nothing there, and one too long to cut is its text.
fn shorten(value: &mut Value, is_html: bool) {
    match value {
        Value::String(text) if is_html => {
            let still = without_images(text);
            *text = if still.chars().count() > LONGEST_TEXT {
                escape(&plain_text(&still).limit_with(LONGEST_TEXT, "…"))
            } else {
                still
            };
        }
        Value::String(text) => *text = text.limit_with(LONGEST_TEXT, "…"),
        Value::Array(items) => items.iter_mut().for_each(|item| shorten(item, is_html)),
        Value::Object(members) => members.values_mut().for_each(|value| shorten(value, is_html)),
        _ => {}
    }
}

// The renderer's own HTML, which a column or an editor sanitized.
fn without_images(html: &str) -> String {
    pieces(html)
        .filter_map(|piece| match piece {
            Piece::Tag(tag) if is_tag(tag, "img") => None,
            Piece::Tag(piece) | Piece::Text(piece) => Some(piece),
        })
        .collect()
}

// The text of `html` on one line.
fn plain_text(html: &str) -> String {
    let text: String = pieces(html)
        .map(|piece| match piece {
            Piece::Tag(_) => " ",
            Piece::Text(text) => text,
        })
        .collect();
    unescape(&text).squish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_and_html_loads_nothing() {
        let mut value = json!({ "body": "é".repeat(501), "title": "Rust" });
        shorten(&mut value, false);
        assert_eq!(
            value,
            json!({ "body": format!("{}…", "é".repeat(500)), "title": "Rust" })
        );
        let mut html = json!("<p>One <img src=\"https://example.com/a.png\" alt=\"a &gt; b\"><strong>two</strong></p>");
        shorten(&mut html, true);
        assert_eq!(html, "<p>One <strong>two</strong></p>");
        let mut long = json!(format!("<p>a &lt; b</p><p>{}</p>", "word ".repeat(120)));
        shorten(&mut long, true);
        let long = long.as_str().unwrap();
        assert!(long.starts_with("a &lt; b word") && long.ends_with('…'), "{long}");
    }

    #[test]
    fn a_card_shows_the_html_that_an_entry_renders() {
        let read = json!({ "care": "<p class=\"lead\">Wash cold</p>", "title": "Linen" });
        let mut states = json!({ "care": "<p>Wash cold</p>", "title": "LINEN" });
        fit(
            states.as_object_mut().unwrap(),
            read.as_object().unwrap(),
            &BTreeSet::from(["care"]),
        );
        assert_eq!(states, json!({ "care": "<p>Wash cold</p>", "title": "Linen" }));
    }

    #[test]
    fn a_choice_shows_the_labels_of_what_it_holds() {
        let field = json!({
            "component": "Select", "name": "stage",
            "options": [{ "value": "draft", "label": "Draft" }, { "label": "Later", "options": [{ "value": "2", "label": "Two" }] }],
        });
        assert_eq!(chosen(json!("draft"), None, &field), "Draft");
        assert_eq!(chosen(json!([2, "gone"]), None, &field), json!(["Two", "gone"]));
        assert_eq!(chosen(json!(7), Some(json!("Ada")), &field), "Ada");
        let found = json!([{ "value": "7", "label": "Ada" }]);
        assert_eq!(chosen(json!([7]), Some(found), &field), json!(["Ada"]));
    }

    #[test]
    fn an_object_has_no_entry() {
        let field = json!({ "component": "KeyValue", "name": "meta", "label": "Meta" });
        assert!(entry_of("meta", &field, &json!({ "a": 1 })).is_none());
        assert!(entry_of("meta", &field, &json!([{ "a": 1 }])).is_none());
        assert!(entry_of("meta", &field, &Value::Null).is_some());
    }

    #[test]
    fn a_date_shows_the_day_that_its_picker_does() {
        let zone = |field: Value| {
            let entry = entry_of("sent_at", &field, &json!("2026-12-02T00:00:00Z")).unwrap();
            serde_json::to_value(entry).unwrap()["timezone"].clone()
        };
        assert_eq!(
            zone(json!({ "component": "DateTimePicker", "withoutTime": true })),
            "UTC"
        );
        assert_eq!(
            zone(json!({ "component": "DateTimePicker", "timezone": "Asia/Tokyo" })),
            "Asia/Tokyo"
        );
    }

    #[test]
    fn a_repeatable_entry_shows_where_the_card_draws_each_of_its_items() {
        let of = |item: &str| {
            json!({
                "component": "RepeatableEntry", "name": "talks",
                "schema": [{ "component": "Section", "children": [{ "component": item, "name": "title" }] }],
            })
        };
        assert!(tells(&of("TextEntry"), true));
        assert!(!tells(&of("TextEntry"), false));
        assert!(!tells(&of("ImageEntry"), true));
    }
}
