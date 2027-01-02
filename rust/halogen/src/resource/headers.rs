use std::collections::BTreeMap;

use serde::Serialize;

use crate::action::ActionBadges;
use crate::schema;

/// The table's actions as one user sees them, which [`ResourceSchema::table_actions_for`](super::ResourceSchema::table_actions_for) returns.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TableActions {
    /// The actions of each row.
    pub record_actions: Vec<schema::ActionItem>,
    /// The actions of the table's toolbar.
    pub toolbar_actions: Vec<schema::ActionItem>,
}

/// A page of a resource without a record, whose header shows only actions that run on none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RecordLessPage {
    /// The list, `/{resource}`.
    Index,
    /// The create page, `/{resource}/create`.
    Create,
}

/// A page's header as one user sees it: the list's or the create page's, which
/// [`ResourceSchema::page_header_for`](super::ResourceSchema::page_header_for) returns, or a schema, custom or dashboard page's.
#[derive(Debug, Clone, Default)]
pub struct PageHeader {
    /// The actions in the header, with their modals as the user may see them.
    pub actions: Vec<schema::ActionItem>,
    /// What each action that the page shows is for the user, by name. The page doesn't show one
    /// without a state.
    pub states: BTreeMap<String, schema::RecordActionState>,
    /// The badges that those actions read for the user, which the page loads after it shows.
    pub badges: ActionBadges,
}

/// The actions in the header of each page of a resource as declared, which
/// [`ResourceSchema::page_headers`](super::ResourceSchema::page_headers) returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageHeaders {
    /// The list's, `index_header_actions`.
    pub index: Vec<schema::ActionItem>,
    /// The create page's, `create_header_actions`.
    pub create: Vec<schema::ActionItem>,
    /// The edit page's, `edit_header_actions`.
    pub edit: Vec<schema::ActionItem>,
    /// The View page's, `view_header_actions`.
    pub view: Vec<schema::ActionItem>,
    /// Those that run on the record in the headers of its other pages and its relation managers, each with its place,
    /// such as "record page `shipping`".
    pub others: Vec<(String, Vec<schema::ActionItem>)>,
}
