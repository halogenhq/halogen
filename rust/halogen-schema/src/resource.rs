use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ActionItem, Breadcrumb, IconNodes, Responsive, Table, Version, Visibility, Width, components};

/// A model managed by a panel.
#[serde_with::skip_serializing_none]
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
    pub record_title_attribute: Option<String>,
    /// The create and edit form.
    pub form: Form,
    /// What the View page shows of a record, when the resource has an infolist, rather than its
    /// form read-only.
    pub infolist: Option<Infolist>,
    /// The list page's table.
    pub table: Table,
    /// How wide the content of the resource's pages is at most, or the panel's `maxContentWidth`.
    pub max_content_width: Option<Width>,
    /// Whether the create and edit pages keep the form's buttons in a bar at the bottom of the
    /// window, which says whether the form has unsaved changes.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub form_actions_are_sticky: bool,
    /// Whether a record's pages lead to no previous or next record, so that a link from the list to one
    /// leaves out the list's query.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_record_navigation: bool,
    /// Whether the assistant may read the resource's records, so that its pages offer themselves to a
    /// message.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub open_to_ai: bool,
    /// How many milliseconds the edit page waits after the user's last change before it saves the
    /// form on its own, when the resource autosaves.
    pub autosave: Option<u32>,
    /// The name of the lens whose table the list shows in place of the resource's own, such as
    /// `top-writers`, on the lens's page alone. What the list asks for goes under
    /// `{slug}/lenses/{lens}`, and the pages of its records stay under `slug`.
    pub lens: Option<String>,
    /// The pages above the resource's own, which its breadcrumbs start with: the cluster that it
    /// joins, the list and the record of a nested resource's parent, and for a lens the resource's
    /// list. A nested resource's `slug` is its path under the panel, below its parent record's, such
    /// as `meetups/12/agenda-items`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
    /// The drawings of the icons that the schema names.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// The key under which a record carries its title beside its attributes, where its title attribute
/// doesn't hold it: what its resource's `record_title` gives it, or the value of a translated
/// attribute in the shown content locale. No model column can be named so.
pub const RECORD_TITLE: &str = "$title";

/// The key of a record that holds its version, which a save of its form sends in `If-Match`. Absent for a resource that
/// checks no versions.
pub const RECORD_VERSION: &str = "$version";

/// The key under which a record of a create or edit page carries the HTML of each text entry beside a field of its name,
/// by name. The record holds the field's own value under the name.
pub const RECORD_HTML: &str = "$html";

/// The key under which a record, a list's row or an infolist's entry states carry the content
/// locale that gave each translatable column's or entry's value, by name, where the shown locale had
/// none and the translation driver fell back to another.
pub const RECORD_LOCALES: &str = "$locales";

/// The key under which a record, a list's row or an infolist's entry states carry the value that fills
/// the bar of each progress column or entry whose maximum is the record's own, by name.
pub const MAX_VALUES: &str = "$maxValues";

/// The key under which a record or an infolist's entry states carry the ISO 4217 code of the currency
/// of each entry whose amount is in the record's own, by name.
pub const CURRENCIES: &str = "$currencies";

/// The key under which a record or an infolist's entry states carry the URL that answers the
/// [`RecordPeek`](crate::props::RecordPeek) of the related record of each entry that peeks at it, by
/// name.
pub const PEEKS: &str = "$peeks";

/// The key under which a record or an infolist's entry states carry the
/// [`EntryState`](crate::EntryState) of each entry whose closures give the record one, by name.
pub const ENTRY_STATES: &str = "$entries";

/// What a page shows above its content in place of its defaults, each part that is set: the title
/// of the browser's tab, the heading, which follows the title unless set, the line under the
/// heading, and the page's own breadcrumb, the last.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageHeading {
    /// The title of the browser's tab, and the heading unless the heading is set.
    pub title: Option<String>,
    /// The page's heading.
    pub heading: Option<String>,
    /// The line under the heading.
    pub subheading: Option<String>,
    /// The last breadcrumb, which names the page.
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
#[serde_with::skip_serializing_none]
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
    pub subheading: Option<String>,
    /// The page's form, of fields, entries and layouts.
    pub form: Form,
    /// Whether the page submits its form. A page that doesn't shows its form read-only.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub submit: bool,
    /// The label of the form's submit button, which says what submitting does: "Save changes" when
    /// the page sets none.
    pub submit_label: Option<String>,
    /// Why the user may not submit the page's form, which shows above the form, read-only and without
    /// its submit button, when the page submits but its `authorize_submit` denies the user.
    pub submit_denial: Option<String>,
    /// The actions in the page's header that the user sees, which run on no record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<ActionItem>,
    /// How wide the page's content is at most, or the panel's `maxContentWidth`.
    pub max_content_width: Option<Width>,
}

/// The create and edit form of a resource.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Form {
    /// The columns that the form lays its components out in, as many of two as its container fits
    /// unless it sets them. Each component spans all of them unless it sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// How wide the form is at most. Without it, the form fills the page's content width.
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
    /// The content locales that the form's translatable fields hold a value in, and the one that it
    /// shows first. Absent from a form without a translatable field.
    pub locales: Option<FormLocales>,
    /// The buttons beside the form's own save that the user may use, in order. Absent without one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub save_buttons: Vec<SaveButton>,
    /// The form's fields, entries and layouts, in order.
    pub components: Vec<Component>,
}

/// A button that saves a form with some of its fields set, such as Publish. The renderer sends the
/// form's own save with `_button={name}` in the query, and the server puts `values` over what the
/// form submits, under the fields' own rules. Its conditions read the form as it stands. None of its
/// fields may be hidden or disabled once `values` are in place: the renderer leaves such a button
/// out, and the server refuses it with a `403`, as one whose conditions hide it. The renderer also
/// leaves out a button whose values the form holds already.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveButton {
    /// What the save's query calls the button.
    pub name: String,
    /// What the button says.
    pub label: String,
    /// What the button sets, by field, as the fields submit it.
    pub values: Map<String, Value>,
    /// When the button is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

/// The content locales of a form with translatable fields: each that the switcher offers, in the
/// panel's order, and the one that the form shows first. The content locale is apart from the
/// interface's language: an editor may write Vietnamese in an English panel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormLocales {
    /// The locales that the switcher offers, in the panel's order. The first is the one whose value
    /// an expression over a translatable field reads, in the browser and on the server alike.
    pub available: Vec<ContentLocale>,
    /// The locale that the form shows first, one of `available`.
    pub active: String,
}

/// A content locale that a form's switcher offers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentLocale {
    /// Its BCP 47 tag, such as `vi`, under which a translatable field's value holds it.
    pub code: String,
    /// Its name in the interface's language, such as "Vietnamese".
    pub label: String,
}

/// What the View page shows of a record: entries, and layouts that hold them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Infolist {
    /// The columns that the infolist lays its components out in. Each spans all of them unless it
    /// sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// The infolist's entries, layouts and content, such as a callout, in order. A condition of theirs reads the
    /// record, so the backend answers it and leaves out what it hides.
    pub components: Vec<Component>,
    /// The content locales of an infolist with translatable entries, which a switcher above it
    /// offers. The page's `?locale=` names the one that the entries show, or else `active`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locales: Option<FormLocales>,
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
