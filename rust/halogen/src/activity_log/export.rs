// The file holds what the Activity page shows its reader, read again in chunks as the browser takes it.

use std::collections::BTreeMap;
use std::time::Instant;

use laravel::http::{Download, IntoResponse, Response};
use laravel::stream::try_stream;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::key_text;
use super::page::{ActivityRow, ActivitySource, CHUNK, SLUG, place_labels};
use crate::PanelUser;
use crate::export::{Csv, ExportFormat, ExportedColumn, TIMEOUT};
use crate::panel::AnyPanel;
use crate::schema;
use crate::table::SourceQuery;

const COLUMNS: [&str; 9] = [
    "time",
    "actor",
    "event",
    "resource",
    "record",
    "record_key",
    "field",
    "before",
    "after",
];

/// What the export's dialog sends, which the signed link to the file holds.
#[derive(Serialize, Deserialize)]
pub(crate) struct ActivityExport {
    #[serde(default)]
    pub(crate) query: String,
    columns: Option<Vec<String>>,
    format: Option<String>,
}

pub(crate) fn exporter<U: PanelUser>(panel: &AnyPanel<U>) -> schema::Exporter {
    let column = |name: &str| schema::ExportColumn {
        name: name.to_owned(),
        label: label(panel, name),
        selected: true,
    };
    schema::Exporter {
        columns: COLUMNS.into_iter().map(column).collect(),
        formats: vec![Csv.id().to_owned()],
        ..schema::Exporter::default()
    }
}

fn label<U: PanelUser>(panel: &AnyPanel<U>, column: &str) -> String {
    panel.trans(&format!("activity.column.{column}"), &[])
}

impl ActivityExport {
    /// The chosen columns, in the file's order.
    pub(crate) fn columns<U: PanelUser>(&self, panel: &AnyPanel<U>) -> laravel::Result<Vec<&'static str>> {
        let refused = |field: &str, message| Err(InvalidInput::new().with(field, message).into());
        if self.format.as_ref().is_some_and(|format| format != Csv.id()) {
            return refused("format", panel.trans("exports.format.unknown", &[]));
        }
        let Some(chosen) = &self.columns else {
            return Ok(COLUMNS.to_vec());
        };
        if let Some(unknown) = chosen.iter().find(|name| !COLUMNS.contains(&name.as_str())) {
            return refused(
                "columns",
                panel.trans("exports.columns.unknown", &[("column", unknown)]),
            );
        }
        if chosen.is_empty() {
            return refused("columns", panel.trans("exports.columns.required", &[]));
        }
        Ok(COLUMNS
            .into_iter()
            .filter(|name| chosen.iter().any(|chosen| chosen == name))
            .collect())
    }
}

/// The file of the entries that `asked` keeps, a row for each field that an entry changed.
pub(crate) async fn download<U: PanelUser>(
    source: ActivitySource<U>,
    user: U,
    columns: Vec<&'static str>,
    asked: SourceQuery,
) -> laravel::Result<Response> {
    let exported = |name: &&str| ExportedColumn {
        name: (*name).to_owned(),
        label: label(&source.panel, name),
        is_protected: true,
        is_numeric: false,
    };
    let sheet = columns.iter().map(exported).collect();
    let places = BTreeMap::from_iter(place_labels(&source.panel, &user).await?);
    let changed = source.panel.trans("activity.changed", &[]);
    let asked = SourceQuery {
        page: 1,
        per_page: CHUNK,
        ..asked
    };
    let deadline = Instant::now() + TIMEOUT;
    let rows = try_stream! {
        let mut before = None;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let page = laravel::task::timeout(remaining, source.read(&asked, &user, before)).await??;
            for row in &page.rows {
                for cells in cells(row, &columns, &places, &changed)? {
                    yield cells;
                }
            }
            if (page.rows.len() as u64) < CHUNK {
                break;
            }
            before = page.rows.last().map(|row| row.id.clone());
        }
    };
    let file = format!("{SLUG}.{}", Csv.extension());
    Ok(Download::try_stream(file, Csv.write(sheet, Box::pin(rows)))
        .content_type(Csv.content_type())
        .into_response())
}

fn cells(
    row: &ActivityRow,
    columns: &[&'static str],
    places: &BTreeMap<String, String>,
    changed: &str,
) -> laravel::Result<Vec<Vec<Value>>> {
    let time = row
        .created_at
        .parse::<laravel::time::Timestamp>()
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .to_zoned_datetime(crate::i18n::timezone())
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string();
    let time = match time.strip_suffix("+00:00") {
        Some(utc) => format!("{utc}Z"),
        None => time,
    };
    let place = row.resource.as_deref().unwrap_or_default();
    let place = places.get(place).map_or(place, String::as_str);
    let cells = |change: [String; 3]| {
        let [field, before, after] = change;
        let cell = |name: &&str| {
            Value::String(match *name {
                "time" => time.clone(),
                "actor" => row.actor.clone().unwrap_or_default(),
                "event" => row.label.clone(),
                "resource" => place.to_owned(),
                "record" => row.record.clone().unwrap_or_default(),
                "record_key" => row.record_key.clone().unwrap_or_default(),
                "field" => field.clone(),
                "before" => before.clone(),
                _ => after.clone(),
            })
        };
        columns.iter().map(cell).collect::<Vec<_>>()
    };
    let changes = &row.entry.changes;
    let tells_changes = columns.iter().any(|name| ["field", "before", "after"].contains(name));
    if !tells_changes || changes.is_empty() {
        return Ok(vec![cells(Default::default())]);
    }
    Ok(changes.iter().map(|change| cells(texts(change, changed))).collect())
}

// `conformance/vectors/activity-cells.json` has the texts.
fn texts(change: &schema::ActivityChange, changed: &str) -> [String; 3] {
    let field = change.label.clone();
    if change.masked {
        return [field, String::new(), changed.to_owned()];
    }
    let mut labels = BTreeMap::new();
    // A host's own component may call something else its options.
    let component = serde_json::to_value(&change.component).unwrap_or_default();
    let options = |value: &Value| Vec::<schema::SelectOption>::deserialize(value).unwrap_or_default();
    let grouped = component["optionGroups"].as_array().into_iter().flatten();
    let offered = [&component["options"]]
        .into_iter()
        .chain(grouped.map(|group| &group["options"]));
    for option in offered.flat_map(options) {
        labels.insert(option.value, option.label);
    }
    if let Some(schema::props::OptionLabel::Options(named)) = change.option_labels.0.get(&change.field) {
        labels.extend(named.iter().map(|option| (option.value.clone(), option.label.clone())));
    }
    [field, text(&change.old, &labels), text(&change.new, &labels)]
}

fn text(value: &Value, labels: &BTreeMap<String, String>) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(_) | Value::Object(_) => value.to_string(),
        Value::Array(items) if items.iter().any(|item| item.is_array() || item.is_object()) => value.to_string(),
        Value::Array(items) => {
            let items: Vec<_> = items.iter().map(|item| text(item, labels)).collect();
            items.join(", ")
        }
        _ => {
            let key = key_text(value);
            labels.get(&key).cloned().unwrap_or(key)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Case {
        change: schema::ActivityChange,
        before: String,
        after: String,
    }

    #[test]
    fn a_changes_cells_are_the_vectors() {
        let file = include_str!("../../../../conformance/vectors/activity-cells.json");
        let mut vector: Value = serde_json::from_str(file).unwrap();
        let cases: Vec<Case> = serde_json::from_value(vector["cases"].take()).unwrap();
        assert!(!cases.is_empty());
        for Case { change, before, after } in cases {
            assert_eq!(
                texts(&change, "changed"),
                [change.label.clone(), before, after],
                "{}",
                change.field
            );
        }
    }
}
