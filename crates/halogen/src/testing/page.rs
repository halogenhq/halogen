use std::fmt::Display;
use std::ops::Deref;

use laravel::inertia::AssertablePage;
use serde::Serialize;
use serde_json::{Value, json};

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
    pub fn new(page: AssertablePage) -> Self {
        Self { page }
    }

    /// The Inertia page underneath.
    pub fn inertia(&self) -> &AssertablePage {
        &self.page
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

    /// Assert that the page shows the record whose route key is `key`: a row of a list page, or
    /// the record of an edit page.
    #[track_caller]
    pub fn has_record(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let keys = self.record_keys();
        assert!(
            keys.contains(&key),
            "expected the page to show the record `{key}`, but it shows {keys:?}"
        );
        self
    }

    /// Assert that the page doesn't show the record whose route key is `key`.
    #[track_caller]
    pub fn missing_record(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let keys = self.record_keys();
        assert!(
            !keys.contains(&key),
            "expected the page not to show the record `{key}`, but it shows {keys:?}"
        );
        self
    }

    /// Assert that the resource's table has the column `name`.
    #[track_caller]
    pub fn has_column(&self, name: &str) -> &Self {
        let columns = self.expect("resource.table.columns").as_array();
        let names: Vec<&str> = columns
            .into_iter()
            .flatten()
            .filter_map(|column| column["name"].as_str())
            .collect();
        assert!(
            names.contains(&name),
            "expected the table to have the column `{name}`, but it has {names:?}"
        );
        self
    }

    /// Assert that the resource's form has the field `name`, inside a layout component or not.
    #[track_caller]
    pub fn form_has_field(&self, name: &str) -> &Self {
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

    /// Assert the toast that the page shows, such as `toast("success", "Saved.")`. A write flashes
    /// its toast for the page it redirects to.
    #[track_caller]
    pub fn toast(&self, kind: &str, message: &str) -> &Self {
        self.page.flash("toast", json!({ "type": kind, "message": message }));
        self
    }

    /// The prop at the given path, such as `records.next_cursor`.
    pub fn prop(&self, path: &str) -> Option<&Value> {
        self.page.prop(path)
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

    /// Assert the page's flash data at the given path.
    #[track_caller]
    pub fn flash(&self, path: &str, expected: impl Serialize) -> &Self {
        self.page.flash(path, expected);
        self
    }

    /// The route keys of the records the page shows.
    #[track_caller]
    fn record_keys(&self) -> Vec<String> {
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        let key = |record: &Value| record.get(key_name).and_then(key_string);
        if let Some(record) = self.page.prop("record") {
            return key(record).into_iter().collect();
        }
        match self.page.prop("records.data").and_then(Value::as_array) {
            Some(records) => records.iter().filter_map(key).collect(),
            None => panic!(
                "expected a page with records, such as a list or edit page\n\n{:#}",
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

fn field_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        names.extend(component["name"].as_str());
        field_names(&component["children"], names);
    }
}

#[cfg(test)]
mod tests {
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
            "table": { "columns": [{ "component": "TextColumn", "name": "name" }] },
        })
    }

    #[test]
    fn records_are_found_by_their_route_key_on_list_and_edit_pages() {
        page(json!({ "resource": resource("slug"), "records": { "data": [{ "id": 1, "slug": "news" }] } }))
            .component("Halogen/Resources/Index")
            .resource("categories")
            .has_record("news")
            .missing_record(1);
        page(json!({ "resource": resource("id"), "record": { "id": 7, "slug": "news" } }))
            .has_record(7)
            .missing_record(8);
    }

    #[test]
    fn fields_are_found_inside_layout_components() {
        let page = page(json!({ "resource": resource("id") }));
        page.form_has_field("name").form_has_field("slug").has_column("name");
        assert_eq!(page.form_field("slug")["component"], "TextInput");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `title`, but it has [\"name\", \"slug\"]")]
    fn a_missing_field_names_the_fields_there_are() {
        page(json!({ "resource": resource("id") })).form_has_field("title");
    }

    #[test]
    #[should_panic(expected = "expected the page to show the record `2`, but it shows [\"1\"]")]
    fn a_missing_record_names_the_records_there_are() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }] } })).has_record(2);
    }

    #[test]
    #[should_panic(expected = "expected the Halogen page `Halogen/Resources/Edit`")]
    fn the_component_is_compared_without_a_page_file() {
        page(json!({})).component("Halogen/Resources/Edit");
    }
}
