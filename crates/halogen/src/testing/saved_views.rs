use serde_json::{Map, Value, json};

use crate::SavedViewChanges;
use crate::schema::props::TableLayout;

/// What the user picks in the Views menu's dialog as they save the list as a view: its name, whether
/// a visit to the list without a query applies it, whether the team sees it, and the layout of the
/// table's columns that it keeps. [`TestPanel::save_view`](super::TestPanel::save_view) sends it
/// with the list's query.
#[derive(Debug, Clone)]
pub struct SavedViewChoice {
    name: String,
    is_default: bool,
    shared: bool,
    layout: Option<TableLayout>,
}

impl SavedViewChoice {
    /// The view named `name`, private and not the default, which leaves the viewer's layout as it is.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            is_default: false,
            shared: false,
            layout: None,
        }
    }

    /// Opens the list with the view on a visit without a query.
    pub fn as_default(mut self) -> Self {
        self.is_default = true;
        self
    }

    /// Shares the view with the team, which the resource's policy's `share_views` allows.
    pub fn shared(mut self) -> Self {
        self.shared = true;
        self
    }

    /// Keeps `layout`, the layout of the table's columns, with the view.
    pub fn layout(mut self, layout: TableLayout) -> Self {
        self.layout = Some(layout);
        self
    }

    /// The request's body, with the list's `query` string.
    pub(super) fn into_body(self, query: &str) -> Value {
        json!({
            "name": self.name,
            "query": query,
            "layout": self.layout,
            "shared": self.shared,
            "isDefault": self.is_default,
        })
    }
}

/// The body of a change of a view, as the Views menu sends it: each field that `changes` sets.
pub(super) fn changes_body(changes: SavedViewChanges) -> Value {
    let mut body = Map::new();
    if let Some(name) = changes.name {
        body.insert("name".into(), name.into());
    }
    if let Some(state) = changes.state {
        body.insert("query".into(), state.query.into());
        body.insert("layout".into(), json!(state.layout));
    }
    if let Some(shared) = changes.shared {
        body.insert("shared".into(), shared.into());
    }
    if let Some(is_default) = changes.is_default {
        body.insert("isDefault".into(), is_default.into());
    }
    Value::Object(body)
}
