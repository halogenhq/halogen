use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ActionItem, Breadcrumb, Responsive, Table, Version, Width, components};

/// A model managed by a panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    /// The schema version, always [`crate::VERSION`].
    pub v: Version,
    /// The URL segment of the resource's pages, such as `blog-posts`.
    pub slug: String,
    /// What one record is called, such as "blog post".
    pub model_label: String,
    /// What the records are called, such as "blog posts".
    pub plural_model_label: String,
    /// The label of the resource's link in the sidebar, such as "Blog Posts".
    pub navigation_label: String,
    /// The column whose value identifies a record in the resource's URLs, such as `id` or `slug`.
    pub record_route_key_name: String,
    /// The attribute that names a record in titles and messages, when the resource has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_title_attribute: Option<String>,
    /// The create and edit form.
    pub form: Form,
    /// What the View page shows of a record, when the resource has an infolist, rather than its
    /// form read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub infolist: Option<Infolist>,
    /// The list page's table.
    pub table: Table,
    /// How wide the content of the resource's pages is at most, or the panel's `maxContentWidth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_width: Option<Width>,
    /// Whether the create and edit pages keep the form's buttons in a bar at the bottom of the
    /// window, which says whether the form has unsaved changes.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub form_actions_are_sticky: bool,
    /// How many milliseconds the edit page waits after the user's last change before it saves the
    /// form on its own, when the resource autosaves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autosave: Option<u32>,
    /// The pages above a nested resource's own, which its breadcrumbs start with: its parent's list
    /// and its parent record. A nested resource's `slug` is then its path under the panel, below its
    /// parent record's, such as `meetups/12/agenda-items`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
}

/// The key under which a record carries its title, as its resource's `record_title` writes it,
/// beside its attributes, for a resource whose title isn't one attribute. No model column can be
/// named so.
pub const RECORD_TITLE: &str = "$title";

/// What a page shows above its content in place of its defaults, each part that is set: the title
/// of the browser's tab, the heading, which follows the title unless set, the line under the
/// heading, and the page's own breadcrumb, the last.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageHeading {
    /// The title of the browser's tab, and the heading unless the heading is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The page's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The line under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subheading: Option<String>,
    /// The last breadcrumb, which names the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breadcrumb: Option<String>,
}

impl PageHeading {
    /// Whether no part is set, so that the page shows its defaults.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A page of the panel besides the resources', such as its settings: a form of fields, entries and
/// layouts, which it submits when it has a submit handler, and the actions in its header.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// The schema version, always [`crate::VERSION`].
    pub v: Version,
    /// The URL segment of the page, under the panel's path.
    pub slug: String,
    /// The page's heading and title.
    pub title: String,
    /// The line under the page's heading, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subheading: Option<String>,
    /// The page's form, of fields, entries and layouts.
    pub form: Form,
    /// Whether the page submits its form. A page that doesn't shows its form read-only.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub has_submit: bool,
    /// The label of the form's submit button, which says what submitting does: "Save changes" when
    /// the page sets none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    /// Why the user may not submit the page's form, which shows above the form, read-only and without
    /// its submit button, when the page submits but its `authorize_submit` denies the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_denial: Option<String>,
    /// The actions in the page's header, which run on no record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<ActionItem>,
    /// How wide the page's content is at most, or the panel's `maxContentWidth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_width: Option<Width>,
}

/// The create and edit form of a resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Form {
    /// The columns that the form lays its components out in. Each spans all of them unless it sets
    /// its `columnSpan`.
    pub columns: Responsive<u8>,
    /// How wide the form is at most. Without it, the form fills the page's content width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Width>,
    /// Whether the form lists the headings of its sections that show above them, as links that
    /// jump to each one.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub table_of_contents: bool,
    /// Whether the record can't be saved as it stands, as a resource's `form_locked` or the form's
    /// `disabled_when` decides. The renderer then offers no Save and no save shortcut, since the
    /// server refuses the save with a `409`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub locked: bool,
    /// The form's fields, entries and layouts, in order.
    pub components: Vec<Component>,
}

/// What the View page shows of a record: entries, and layouts that hold them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Infolist {
    /// The columns that the infolist lays its components out in. Each spans all of them unless it
    /// sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// The infolist's entries and layouts, in order.
    pub components: Vec<Component>,
}

impl Infolist {
    /// The keys of its lazy sections, nested ones included, each once.
    pub fn lazy_sections(&self) -> Vec<&str> {
        fn collect<'a>(component: &'a str, props: &'a Map<String, Value>, keys: &mut Vec<&'a str>) {
            if let ("Section", Some(Value::String(key))) = (component, props.get("lazy"))
                && !keys.contains(&key.as_str())
            {
                keys.push(key);
            }
            let children = props.get("children").and_then(Value::as_array).into_iter().flatten();
            for child in children.filter_map(Value::as_object) {
                if let Some(Value::String(component)) = child.get("component") {
                    collect(component, child, keys);
                }
            }
        }
        let mut keys = Vec::new();
        for component in &self.components {
            collect(&component.component, &component.props, &mut keys);
        }
        keys
    }
}

/// A form component, such as a field or a layout.
///
/// The model is open so that plugins can add components: `component` names the renderer, for
/// example `TextInput`, and every other key is a prop, for example `name`, `label` or `hiddenOn`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Component {
    /// The name of the renderer, such as `TextInput`.
    pub component: String,
    /// The component's props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// The page a form is shown on, for props such as `hiddenOn`. The View page shows it read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    /// The create page.
    Create,
    /// The edit page.
    Edit,
    /// The View page.
    View,
}

impl Operation {
    /// The operation's name, as the schema writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
            Self::View => "view",
        }
    }
}
