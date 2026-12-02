use std::fmt::Display;
use std::ops::Deref;

use laravel::inertia::AssertablePage;
use serde::Serialize;
use serde_json::Value;

use crate::schema::{self, Status};

/// A page that Halogen rendered, such as a resource's list or edit page. Each assertion panics with
/// a descriptive message when it fails.
///
/// The page dereferences to the framework's `AssertablePage` for the other Inertia assertions, and
/// repeats the common ones so that they chain with Halogen's: `.resource("posts").equals(…)`.
#[derive(Clone, Debug)]
pub struct AssertableHalogenPage {
    page: AssertablePage,
}

impl AssertableHalogenPage {
    pub(super) fn new(page: AssertablePage) -> Self {
        Self { page }
    }

    /// Assert the page component, such as `Halogen/Resources/Index`. Unlike `AssertablePage`'s, it
    /// doesn't look for a page file in the host's `resources/js/pages`.
    #[track_caller]
    pub fn component(&self, expected: &str) -> &Self {
        let actual = &self.page.page().component;
        assert!(
            actual == expected,
            "expected the Halogen page `{expected}`, but it's `{actual}`\n\n{:#}",
            self.props()
        );
        self
    }

    /// Assert that the page belongs to the resource with the given slug, such as `posts`.
    #[track_caller]
    pub fn resource(&self, slug: &str) -> &Self {
        let actual = self.expect("resource.slug").as_str();
        assert!(
            actual == Some(slug),
            "expected the page of the `{slug}` resource, but it's of `{}`",
            actual.unwrap_or_default()
        );
        self
    }

    /// Assert that the table shows the records whose route keys are `keys`: ids, or slugs when the
    /// model's route key is a slug.
    #[track_caller]
    pub fn assert_can_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            assert!(
                shown.contains(&key),
                "expected the table to show the record `{key}`, but it shows {shown:?}"
            );
        }
        self
    }

    /// Assert that the table doesn't show the records whose route keys are `keys`.
    #[track_caller]
    pub fn assert_can_not_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            assert!(
                !shown.contains(&key),
                "expected the table not to show the record `{key}`, but it shows {shown:?}"
            );
        }
        self
    }

    /// Assert the number of records that the table matches, which is the paginator's `total`.
    /// Simple and cursor pagination don't count the records, so on those tables it's the number of
    /// rows on the page.
    #[track_caller]
    pub fn assert_count_table_records(&self, count: usize) -> &Self {
        let actual = match self.page.prop("records.total").and_then(Value::as_u64) {
            Some(total) => total as usize,
            None => self.table_records().len(),
        };
        assert!(
            actual == count,
            "expected the table to have {count} records, but it has {actual}"
        );
        self
    }

    /// Assert that the resource's table has the column `name`.
    #[track_caller]
    pub fn assert_table_column_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.columns"));
        assert!(
            names.contains(&name),
            "expected the table to have the column `{name}`, but it has {names:?}"
        );
        self
    }

    /// Assert that the resource's table has the filter `name`, which reads `filter[name]`.
    #[track_caller]
    pub fn assert_table_filter_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.filters"));
        assert!(
            names.contains(&name),
            "expected the table to have the filter `{name}`, but it has {names:?}"
        );
        self
    }

    /// Assert that the resource's form has the field `name`, inside a layout component or not.
    #[track_caller]
    pub fn assert_form_field_exists(&self, name: &str) -> &Self {
        self.form_field(name);
        self
    }

    /// The form field `name`, with its props, such as `field["maxLength"]`. Fields inside layout
    /// components are found too.
    ///
    /// # Panics
    ///
    /// Panics when the form has no such field.
    #[track_caller]
    pub fn form_field(&self, name: &str) -> &Value {
        let components = self.expect("resource.form.components");
        match find_field(components, name) {
            Some(field) => field,
            None => {
                let mut names = Vec::new();
                field_names(components, &mut names);
                panic!("expected the form to have the field `{name}`, but it has {names:?}")
            }
        }
    }

    /// Assert the notification that the page shows as a toast, such as
    /// `assert_notified(Status::Success, "Saved.")`, without a body. A write flashes its
    /// notification for the page it redirects to.
    #[track_caller]
    pub fn assert_notified(&self, status: Status, title: &str) -> &Self {
        let toast = schema::Notification {
            title: title.into(),
            body: None,
            status,
        };
        self.page.flash("toast", toast);
        self
    }

    /// Assert that the prop exists.
    #[track_caller]
    pub fn has(&self, path: &str) -> &Self {
        self.page.has(path);
        self
    }

    /// Assert the number of items in the prop, such as `has_count("records.data", 2)`.
    #[track_caller]
    pub fn has_count(&self, path: &str, count: usize) -> &Self {
        self.page.has_count(path, count);
        self
    }

    /// Assert that the prop doesn't exist.
    #[track_caller]
    pub fn missing(&self, path: &str) -> &Self {
        self.page.missing(path);
        self
    }

    /// Assert the prop's value.
    #[track_caller]
    pub fn equals(&self, path: &str, expected: impl Serialize) -> &Self {
        self.page.equals(path, expected);
        self
    }

    /// The route keys of the records the table shows.
    #[track_caller]
    fn table_record_keys(&self) -> Vec<String> {
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        self.table_records()
            .iter()
            .filter_map(|record| record.get(key_name).and_then(key_string))
            .collect()
    }

    #[track_caller]
    fn table_records(&self) -> &Vec<Value> {
        match self.page.prop("records.data").and_then(Value::as_array) {
            Some(records) => records,
            None => panic!(
                "expected a list page, with the prop `records.data`\n\n{:#}",
                self.props()
            ),
        }
    }

    #[track_caller]
    fn expect(&self, path: &str) -> &Value {
        match self.page.prop(path) {
            Some(value) => value,
            None => panic!(
                "expected a resource's page, with the prop `{path}`, but it's `{}`\n\n{:#}",
                self.page.page().component,
                self.props()
            ),
        }
    }

    fn props(&self) -> Value {
        Value::Object(self.page.page().props.clone())
    }
}

impl Deref for AssertableHalogenPage {
    type Target = AssertablePage;

    fn deref(&self) -> &AssertablePage {
        &self.page
    }
}

/// A route key as the URL spells it.
fn key_string(value: &Value) -> Option<String> {
    match value {
        Value::String(key) => Some(key.clone()),
        Value::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

/// The field `name` among `components`, or among the children of a layout component.
fn find_field<'a>(components: &'a Value, name: &str) -> Option<&'a Value> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name {
            Some(component)
        } else {
            find_field(&component["children"], name)
        }
    })
}

/// The names of a table's columns or filters.
fn component_names(components: &Value) -> Vec<&str> {
    components
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|component| component["name"].as_str())
        .collect()
}

fn field_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        names.extend(component["name"].as_str());
        field_names(&component["children"], names);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn page(props: Value) -> AssertableHalogenPage {
        let body =
            json!({ "component": "Halogen/Resources/Index", "props": props, "url": "/admin/posts", "version": "1" });
        AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()))
    }

    fn resource(key: &str) -> Value {
        json!({
            "slug": "categories",
            "recordRouteKeyName": key,
            "form": { "components": [
                { "component": "TextInput", "name": "name" },
                { "component": "Section", "children": [{ "component": "TextInput", "name": "slug" }] },
            ] },
            "table": {
                "columns": [{ "component": "TextColumn", "name": "name" }],
                "filters": [{ "component": "TernaryFilter", "name": "verified" }],
            },
        })
    }

    #[test]
    fn table_records_are_found_by_their_route_key() {
        page(json!({ "resource": resource("slug"), "records": { "data": [{ "id": 1, "slug": "news" }, { "id": 2, "slug": "tips" }] } }))
            .component("Halogen/Resources/Index")
            .resource("categories")
            .assert_can_see_table_records(["news", "tips"])
            .assert_can_not_see_table_records([1, 2]);
    }

    #[test]
    fn table_records_are_counted_by_the_total_or_else_on_the_page() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "total": 3 } }))
            .assert_count_table_records(3);
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "next_cursor": null } }))
            .assert_count_table_records(1);
    }

    #[test]
    fn columns_filters_and_fields_are_found_by_name() {
        let page = page(json!({ "resource": resource("id") }));
        page.assert_form_field_exists("name")
            .assert_form_field_exists("slug")
            .assert_table_column_exists("name")
            .assert_table_filter_exists("verified");
        assert_eq!(page.form_field("slug")["component"], "TextInput");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `title`, but it has [\"name\", \"slug\"]")]
    fn a_missing_field_names_the_fields_there_are() {
        page(json!({ "resource": resource("id") })).assert_form_field_exists("title");
    }

    #[test]
    #[should_panic(expected = "expected the table to have the filter `published`, but it has [\"verified\"]")]
    fn a_missing_filter_names_the_filters_there_are() {
        page(json!({ "resource": resource("id") })).assert_table_filter_exists("published");
    }

    #[test]
    #[should_panic(expected = "expected the table to show the record `2`, but it shows [\"1\"]")]
    fn a_missing_record_names_the_records_there_are() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }] } }))
            .assert_can_see_table_records([1, 2]);
    }

    #[test]
    #[should_panic(expected = "expected the table to have 2 records, but it has 3")]
    fn a_wrong_count_names_the_total() {
        page(json!({ "resource": resource("id"), "records": { "data": [], "total": 3 } }))
            .assert_count_table_records(2);
    }

    #[test]
    #[should_panic(expected = "expected the Halogen page `Halogen/Resources/Edit`")]
    fn the_component_is_compared_without_a_page_file() {
        page(json!({})).component("Halogen/Resources/Edit");
    }
}
