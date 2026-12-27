// What the assistant reads of a record in its discussion, and what keeps `discussion_fields` from naming a column: every
// reader of the discussion reads what it says, so each page with the discussion shows the column to all of them.

use serde_json::{Map, Value};

use super::ResourceParts;
use crate::entries::EntrySpec;
use crate::form::fields::rich_editor::text_of;
use crate::form::{Field, Operation, translatable};
use crate::i18n::Label;
use crate::resource::ErasedRecord;
use crate::rich_content;
use crate::schema::{BuiltinComponent, Component};
use crate::table::option_text;

pub(super) fn problems<U: Send + Sync + 'static>(parts: &ResourceParts<U>, has_own_title: bool) -> Vec<String> {
    let Some(columns) = &parts.ai.discussion_fields else {
        return Vec::new();
    };
    let slug = &parts.labels.slug;
    let mut problems = Vec::new();
    if !parts.facts.has_discussions {
        problems.push(format!(
            "the resource `{slug}` lets people ask the assistant in a discussion that no record has: add `discussions` to \
             its `#[halogen::resource]`, or drop `discussion_fields`"
        ));
    }
    problems.extend(columns.iter().filter_map(|column| {
        let problem = problem_of(parts, column, has_own_title)?;
        Some(format!(
            "the resource `{slug}` names `{column}` in `discussion_fields`, {problem}"
        ))
    }));
    problems
}

fn problem_of<U: Send + Sync + 'static>(parts: &ResourceParts<U>, column: &str, has_own_title: bool) -> Option<String> {
    if parts.ai.excluded_fields.contains(&column) {
        return Some("and in `without_fields`: keep one of the two".to_owned());
    }
    if shown_by(parts, column).any(|shown| !shown.is_text()) {
        return Some("which takes no file, no password, no list of items and no related record".to_owned());
    }
    if parts.facts.title_attribute == Some(column) && !has_own_title {
        return None;
    }
    let pages = parts.facts.record_pages;
    let form = |operation| {
        in_form(parts, column)
            .filter(|shown| shown.is_on(operation))
            .collect::<Vec<_>>()
    };
    let mut discussed = Vec::new();
    if pages.view {
        let shown = match &parts.infolist {
            Some(_) => in_infolist(parts, column)
                .filter(|shown| shown.is_on(Operation::View))
                .collect(),
            None => form(Operation::View),
        };
        discussed.push(("the View page", shown));
    }
    if pages.edit && !parts.facts.is_simple {
        discussed.push(("the edit page", form(Operation::Edit)));
    }
    discussed.into_iter().find_map(|(page, shown)| {
        if shown.is_empty() {
            return Some(format!(
                "and {page} doesn't show it to those who read the discussion there"
            ));
        }
        shown.iter().all(|shown| shown.is_conditional).then(|| {
            "and a rule hides it from some of those who read the discussion: drop the rule, or the name".to_owned()
        })
    })
}

pub(super) fn labels<U: Send + Sync + 'static>(parts: &ResourceParts<U>, columns: &[&'static str]) -> Vec<String> {
    columns.iter().map(|column| label(parts, column)).collect()
}

fn label<U: Send + Sync + 'static>(parts: &ResourceParts<U>, column: &'static str) -> String {
    shown_by(parts, column)
        .next()
        .map_or_else(|| Label::attribute(column).text(), |shown| shown.label())
}

/// The label of each of `columns` and its value in words, none for a blank one.
pub(super) async fn values<U: Send + Sync + 'static>(
    parts: &ResourceParts<U>,
    columns: &[&'static str],
    record: &ErasedRecord<'_>,
) -> laravel::Result<Vec<(String, Option<String>)>> {
    let mut values = parts.record.attributes(record, columns, Map::new())?;
    let translated: Vec<&str> = columns
        .iter()
        .copied()
        .filter(|column| shown_by(parts, column).any(|shown| shown.is_translatable()))
        .collect();
    if !translated.is_empty()
        && let Some((driver, locale)) = translatable::shown_in().await
    {
        translatable::translate(&mut values, record, &translated, &*driver, &locale)?;
    }
    let mut read = Vec::with_capacity(columns.len());
    for column in columns {
        let value = values.get(*column).unwrap_or(&Value::Null);
        let text = if shown_by(parts, column).any(|shown| shown.is_html()) {
            html_text(value).await?
        } else {
            text(value, &value_labels(parts, column))
        };
        let text = text.trim();
        read.push((label(parts, column), (!text.is_empty()).then(|| text.to_owned())));
    }
    Ok(read)
}

async fn html_text(value: &Value) -> laravel::Result<String> {
    Ok(match value {
        Value::String(html) => text_of(html),
        Value::Object(_) => {
            let mut document = value.clone();
            leave_out_images(&mut document);
            text_of(rich_content::render(&document).to_html().await?.as_str())
        }
        _ => String::new(),
    })
}

// The renderer asks the disk of each image for its address.
fn leave_out_images(node: &mut Value) {
    if let Some(Value::Array(children)) = node.get_mut("content") {
        children.retain(|child| child["type"] != "image");
        children.iter_mut().for_each(leave_out_images);
    }
}

fn text(value: &Value, labels: &[(String, String)]) -> String {
    match value {
        Value::Null => String::new(),
        Value::Array(items) => items
            .iter()
            .map(|item| text(item, labels))
            .collect::<Vec<_>>()
            .join(", "),
        Value::Object(_) => value.to_string(),
        value => {
            let text = option_text(value).unwrap_or_default();
            labels
                .iter()
                .find(|(value, _)| *value == text)
                .map_or(text, |(_, label)| label.clone())
        }
    }
}

// The words that a page shows for the column's values, such as an enum's.
fn value_labels<U: Send + Sync + 'static>(parts: &ResourceParts<U>, column: &str) -> Vec<(String, String)> {
    let mut labels = Vec::new();
    for shown in shown_by(parts, column) {
        if let Showing::Entry(entry) = shown.showing
            && let Some(BuiltinComponent::TextEntry(entry)) = builtin(&entry.to_builtin())
        {
            let shown = entry.labels.into_iter();
            labels.extend(shown.filter_map(|shown| Some((option_text(&shown.value)?, shown.label))));
        }
    }
    for component in &parts.form.to_schema().components {
        option_labels(component, column, &mut labels);
    }
    labels
}

fn option_labels(component: &Component, column: &str, labels: &mut Vec<(String, String)>) {
    // The fields of an item and of a related record have names of their own.
    let holds_records = component
        .props
        .get("relationship")
        .is_some_and(|related| !related.is_null());
    if holds_records || ["Repeater", "Builder", "RepeatableEntry"].contains(&component.component.as_str()) {
        return;
    }
    if component.props.get("name").and_then(Value::as_str) == Some(column) {
        let options = component.props.get("options").and_then(Value::as_array);
        labels.extend(options.into_iter().flatten().filter_map(|option| {
            let text = |key: &str| option.get(key).and_then(Value::as_str).map(str::to_owned);
            Some((text("value")?, text("label")?))
        }));
    }
    let children = component.props.get("children").and_then(Value::as_array);
    for child in children.into_iter().flatten() {
        if let Ok(child) = serde_json::from_value(child.clone()) {
            option_labels(&child, column, labels);
        }
    }
}

fn builtin(component: &Component) -> Option<BuiltinComponent> {
    serde_json::from_value(serde_json::to_value(component).ok()?).ok()
}

#[derive(Clone, Copy)]
enum Showing<'a> {
    Field(&'a Field),
    Entry(&'a dyn EntrySpec),
}

/// A field or an entry that shows a column of the record itself.
struct Shown<'a> {
    showing: Showing<'a>,
    // Whether a rule keeps it from some readers, or on some records.
    is_conditional: bool,
}

impl Shown<'_> {
    fn label(&self) -> String {
        match self.showing {
            Showing::Field(field) => field.label(),
            Showing::Entry(entry) => entry.base().label(),
        }
    }

    fn is_on(&self, operation: Operation) -> bool {
        match self.showing {
            Showing::Field(field) => field.is_shown_on(operation),
            Showing::Entry(entry) => !entry.base().is_hidden_on(operation),
        }
    }

    fn is_text(&self) -> bool {
        match self.showing {
            Showing::Field(field) => field.is_text(),
            Showing::Entry(entry) => !matches!(entry.to_builtin().component.as_str(), "FileEntry" | "ImageEntry"),
        }
    }

    fn is_html(&self) -> bool {
        match self.showing {
            Showing::Field(field) => field
                .upload()
                .and_then(|upload| upload.content())
                .is_some_and(|content| !content.is_markdown()),
            Showing::Entry(entry) => {
                matches!(builtin(&entry.to_builtin()), Some(BuiltinComponent::TextEntry(entry)) if entry.html)
            }
        }
    }

    fn is_translatable(&self) -> bool {
        match self.showing {
            Showing::Field(field) => field.is_translatable(),
            Showing::Entry(entry) => entry.base().is_translatable(),
        }
    }
}

fn shown_by<'a, U: Send + Sync + 'static>(
    parts: &'a ResourceParts<U>,
    column: &'a str,
) -> impl Iterator<Item = Shown<'a>> {
    in_form(parts, column).chain(in_infolist(parts, column))
}

fn in_form<'a, U: Send + Sync + 'static>(
    parts: &'a ResourceParts<U>,
    column: &'a str,
) -> impl Iterator<Item = Shown<'a>> {
    let form = &parts.form;
    let is_restricted = form.is_restricted(column);
    let fields = form
        .fields()
        .filter(move |field| field.name() == column && !field.is_extra_input() && !field.is_join_row())
        .map(move |field| Shown {
            showing: Showing::Field(field),
            is_conditional: is_restricted || field.is_conditional(),
        });
    let entries = form
        .entries()
        .filter(move |entry| shows_column(*entry, column))
        .map(move |entry| Shown {
            showing: Showing::Entry(entry),
            is_conditional: is_restricted || entry.base().is_conditional(),
        });
    fields.chain(entries)
}

fn in_infolist<'a, U: Send + Sync + 'static>(
    parts: &'a ResourceParts<U>,
    column: &'a str,
) -> impl Iterator<Item = Shown<'a>> {
    parts.infolist.iter().flat_map(move |infolist| {
        infolist
            .all_entries()
            .map(|shown| shown.entry)
            .filter(move |entry| shows_column(*entry, column))
            .map(move |entry| Shown {
                showing: Showing::Entry(entry),
                is_conditional: entry.base().is_conditional() || infolist.is_conditional(column),
            })
    })
}

fn shows_column(entry: &dyn EntrySpec, column: &str) -> bool {
    entry.base().name() == column
        && !entry.computes(column)
        && entry.relation().is_none()
        && entry.aggregate().is_none()
        && entry.trend().is_none()
}
