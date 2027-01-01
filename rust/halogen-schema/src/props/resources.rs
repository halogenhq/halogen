use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{RelationManagerProp, ResourceRecord, SharedProps, WidgetData, WidgetProp};
use crate::{
    ActionItem, ActivityPage, Breadcrumb, Discussion, EntryStates, Filter, FilterForm, FilterIndicator, Form, Icon,
    IconNodes, Infolist, NavigationBadge, PageHeading, RecordActionState, Resource, SelectOption, SubNavigationItem,
    TableDensity, Widget,
};

/// The props of a resource's list, `Halogen/Resources/Index`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcesIndexProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The resource, as the user may see it.
    #[serde(default)]
    pub resource: Resource,
    /// The table's filters with the options that each visit reads again for the user, unlike the
    /// kept schema: a relationship filter's related records and a select filter's options that a
    /// closure reads. None when the table has neither.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub filters: Option<Option<Vec<Filter>>>,
    /// The page of records that the query asks for, absent from the first response of a list whose
    /// table is lazily loaded, which asks for it right after it paints. On a list that scrolls
    /// infinitely, a partial reload whose query string's `row` names a record's route key holds that
    /// record's row alone, which the browser matches to the row it holds by the route key, as a cell's
    /// write asks for it.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub records: Value,
    /// What the user may do to each record of the page, absent where `records` is.
    #[serde(default)]
    pub can: RecordAbilities,
    /// Where the rows that the table's `record_url` gives a URL lead.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_urls: Option<Option<RecordUrls>>,
    /// What each record action is on each record of the page.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_actions: Option<Option<RecordActionStates>>,
    /// The drawings of the icons that the records' cells and record actions name, from the closures of
    /// the columns and the actions.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub record_icon_nodes: IconNodes,
    /// The bulk actions that each record of the page allows.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub bulk_actions: Option<Option<BulkActionNames>>,
    /// The version of each record that a bulk action requiring versions may select.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_versions: Option<Option<RecordVersions>>,
    /// Which record each record of the page is under, when the table has a `tree` and the query shows it as
    /// one. Null when the records stand in flat rows: a search, a filter, a tab, another sort or more
    /// records than the page holds.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_parents: Option<Option<RecordParents>>,
    /// The groups of the page's records, in order, when the query groups them.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub groups: Option<Option<Vec<RecordGroup>>>,
    /// The columns of the table's board, in order, when the query lays the list out as one, whose
    /// `records` hold the first ones of each column.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub board_columns: Option<Option<Vec<BoardColumnRecords>>>,
    /// The rows of the table's planner, in order, when the query lays the list out as one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub planner_rows: Option<Option<Vec<PlannerRow>>>,
    /// The summaries of the page's records, for the columns that summarize their values: none for a table
    /// without any, and for a list with one page or one that scrolls on without pages.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub page_summaries: Option<Option<ColumnSummaries>>,
    /// The summaries of all the records that the list's search, filters and tab match, which load after
    /// the page: none for a table without any.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub all_summaries: Option<Option<ColumnSummaries>>,
    /// The values of the table's lazy columns, by the route key of each record and then by column name,
    /// which the page asks for as its rows show: those of the page's records, or those of the records
    /// whose route keys the query string's `lazy[]` names alone, as a list asks for the rows that it
    /// appended or reloaded. None for a table without lazy columns.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub lazy_states: Option<Option<BTreeMap<String, ResourceRecord>>>,
    /// The table's search, sort, group, filters, tab and page, absent where `records` is.
    #[serde(default)]
    pub query: TableQuery,
    /// Whether the search engine found more records than the list reads of it, so that the search
    /// should be refined.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub search_capped: bool,
    /// The values of the filters with a form that the query sets, by filter name, with the labels of
    /// the records that they choose. A value that the form's rules refuse has none. None for a table
    /// without such a filter.
    pub filter_forms: Option<BTreeMap<String, FilterForm>>,
    /// What the custom filters that the query sets keep, by filter name, as their `indicators`
    /// say: none for a filter without them, whose chip shows its label.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub filter_indicators: BTreeMap<String, Vec<FilterIndicator>>,
    /// How many records each tab with a badge keeps, by name, which load after the page: none
    /// when no tab counts, or when the counting fails.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub tab_counts: Option<Option<BTreeMap<String, u64>>>,
    /// The views of the list that the user may apply, which the panel's `saved_views` keeps: none
    /// for a panel without them and for a table `without_saved_views`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub saved_views: Option<Option<SavedViews>>,
    /// Whether the user may create a record.
    #[serde(default)]
    pub can_create: bool,
    /// The header's actions that the user sees, such as the import, which run on no record.
    #[serde(default)]
    pub header_actions: Vec<ActionItem>,
    /// What each action of the header and the table's toolbar that runs on no record is for the
    /// user, by name.
    #[serde(default)]
    pub action_states: BTreeMap<String, RecordActionState>,
    /// The badges of the header's and the toolbar's actions whose `countBadge` is set, by name, which
    /// the page loads after it shows: an action with nothing to show has none. Absent when no action
    /// that the user sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The widgets above the table that the user may see, which read its query.
    #[serde(default)]
    pub header_widgets: Vec<Widget>,
    /// The widgets below the table that the user may see.
    #[serde(default)]
    pub footer_widgets: Vec<Widget>,
    /// Whether the resource is simple: the list creates and edits its records in modals, as it has
    /// no create or edit pages.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub simple: bool,
    /// What the modal that creates a record of a simple resource, or edits the record that the query
    /// string's `edit` names, starts from, which the page asks for as the modal opens.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_modal: Option<Option<RecordModal>>,
    /// What the page shows above its content in place of its title, heading, subheading and last
    /// breadcrumb, as the resource sets them.
    #[serde(default, skip_serializing_if = "PageHeading::is_empty")]
    pub heading: PageHeading,
    /// The sub-navigation of the page: a nested resource's parent record's, whose page the list is,
    /// the cluster's that the resource joins, with its members' lenses, or else the list itself and the
    /// resource's lenses, when it has any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the sub-navigation, by item URL, which the page loads after it shows: a nested
    /// resource's parent record's are those of the resources nested under that record, and the cluster's
    /// those of its members. None when no item has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The data of each widget, under its prop; a prop of any other name is refused.
    #[serde(flatten)]
    pub widgets: WidgetData,
}

/// The props of a resource's create page, `Halogen/Resources/Create`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResourcesCreateProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The resource, as the user may see it.
    #[serde(default)]
    pub resource: Resource,
    /// The labels of the records that the form's relationship selects start with for the user.
    #[serde(default)]
    pub option_labels: OptionLabels,
    /// What each of the form's actions that run on the server is for the user, by name.
    #[serde(default)]
    pub form_actions: BTreeMap<String, RecordActionState>,
    /// The header's actions that the user sees, which run on no record.
    #[serde(default)]
    pub header_actions: Vec<ActionItem>,
    /// What each of the header's actions is for the user, by name.
    #[serde(default)]
    pub action_states: BTreeMap<String, RecordActionState>,
    /// The badges of the header's actions whose `countBadge` is set, by name, which the page loads
    /// after it shows: an action with nothing to show has none. Absent when no action that the user
    /// sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// What the page shows above its content in place of its title, heading, subheading and last
    /// breadcrumb, as the resource sets them.
    #[serde(default, skip_serializing_if = "PageHeading::is_empty")]
    pub heading: PageHeading,
    /// The sub-navigation of the cluster that the resource joins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows:
    /// none when no member of the cluster has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
}

/// The props of a record's edit page, `Halogen/Resources/Edit`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcesEditProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The resource, as the user may see it.
    #[serde(default)]
    pub resource: Resource,
    /// The record, without the fields that the user may not see.
    #[serde(default)]
    pub record: ResourceRecord,
    /// The labels of the records that the record's relationship fields have chosen.
    #[serde(default)]
    pub option_labels: OptionLabels,
    /// The URLs of the files that the record's file fields hold.
    #[serde(default)]
    pub file_urls: FileUrls,
    /// The signed URLs that download the files of the record's `downloadable` fields, under their
    /// original names where the field keeps them.
    #[serde(default)]
    pub download_urls: FileUrls,
    /// The files of the record's `openable` fields that the user may open, for the renderer to show
    /// over the page. Absent where no field is `openable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_details: Option<FileDetailsByPath>,
    /// The URLs that the record's entries link to, by name.
    #[serde(default)]
    pub entry_urls: BTreeMap<String, String>,
    /// The header's actions that the user sees on the record, by default the built-in View and Delete.
    #[serde(default)]
    pub header_actions: Vec<ActionItem>,
    /// What each of the header's actions is on the record, by name.
    #[serde(default)]
    pub action_states: BTreeMap<String, RecordActionState>,
    /// The badges of the header's actions whose `countBadge` is set, by name, which the page loads
    /// after it shows: an action with nothing to show has none. Absent when no action that the user
    /// sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// What each of the form's actions that run on the server is on the record, by name.
    #[serde(default)]
    pub form_actions: BTreeMap<String, RecordActionState>,
    /// Whether the user may open the record's View page, which its breadcrumb then links to.
    #[serde(default)]
    pub can_view: bool,
    /// The tabs of the record's relation managers, under the form.
    #[serde(default)]
    pub relation_managers: Vec<RelationManagerTab>,
    /// The record's neighbours in the list that the page's `list` query holds, which the page asks for
    /// after it shows. `null` for a list that the user can't open. A page without a `list` query has none, as
    /// has a resource `without_record_navigation`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_navigation: Option<Option<RecordNavigation>>,
    /// The badges of the managers' tabs, by relation, which the page loads after it shows.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub relation_manager_badges: Option<Option<BTreeMap<String, NavigationBadge>>>,
    /// Whether the managers' tabs follow a first tab of the record's own, in one row.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub relation_managers_combined: bool,
    /// The widgets above the form that the user may see, which read the record's key.
    #[serde(default)]
    pub header_widgets: Vec<Widget>,
    /// The widgets below the form that the user may see.
    #[serde(default)]
    pub footer_widgets: Vec<Widget>,
    /// What the page shows above its content in place of its title, heading, subheading and last
    /// breadcrumb, as the resource sets them.
    #[serde(default, skip_serializing_if = "PageHeading::is_empty")]
    pub heading: PageHeading,
    /// The record's sub-navigation, the pages of the record that the user may open, or else the
    /// sub-navigation of the cluster that the resource joins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's
    /// are those of the resources nested under it, and the cluster's those of its members. None when no
    /// item has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The name of the record's presence channel without its `presence-` prefix, in a panel that
    /// broadcasts: the form shows who else has the record open, and the field each of them is in.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub presence: Option<Option<String>>,
    /// The record's discussion, for a user who may read it, when the resource has one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub discussion: Option<Option<Discussion>>,
    /// The relation managers' tables and the widgets' data, each under its prop.
    #[serde(flatten)]
    pub keyed: RecordKeyedProps,
}

/// The props of a record's View page, `Halogen/Resources/View`: the record's
/// infolist with its lazy sections' entries, or else its form read-only with the labels and URLs
/// that the form shows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcesViewProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The resource, as the user may see it.
    #[serde(default)]
    pub resource: Resource,
    /// The record, with the states of the entries that the page shows outside lazy sections.
    #[serde(default)]
    pub record: ResourceRecord,
    /// The labels of the records that the form's relationship fields have chosen, which only the
    /// form needs.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub option_labels: Option<Option<OptionLabels>>,
    /// The URLs of the files that the form's file fields hold, which only the form needs.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub file_urls: Option<Option<FileUrls>>,
    /// The signed URLs that download the files of the form's `downloadable` fields, under their
    /// original names where the field keeps them, which only the form needs.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub download_urls: Option<Option<FileUrls>>,
    /// The files of the form's `openable` fields that the user may open, for the renderer to show
    /// over the page. Absent where no field is `openable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_details: Option<FileDetailsByPath>,
    /// The URLs that the record's entries link to, by name.
    #[serde(default)]
    pub entry_urls: BTreeMap<String, String>,
    /// The states of the entries of the infolist's lazy sections that have loaded, by section key.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub lazy_entries: Option<Option<BTreeMap<String, EntryStates>>>,
    /// The header's actions that the user sees on the record, by default the built-in Edit.
    #[serde(default)]
    pub header_actions: Vec<ActionItem>,
    /// What each of the header's actions is on the record, by name.
    #[serde(default)]
    pub action_states: BTreeMap<String, RecordActionState>,
    /// The badges of the header's actions whose `countBadge` is set, by name, which the page loads
    /// after it shows: an action with nothing to show has none. Absent when no action that the user
    /// sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// Whether the user may view the record, which the previews of its private files require.
    #[serde(default)]
    pub can_view: bool,
    /// The tabs of the record's relation managers, which only show the related records here.
    #[serde(default)]
    pub relation_managers: Vec<RelationManagerTab>,
    /// The record's neighbours in the list that the page's `list` query holds, which the page asks for
    /// after it shows. `null` for a list that the user can't open. A page without a `list` query has none, as
    /// has a resource `without_record_navigation`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record_navigation: Option<Option<RecordNavigation>>,
    /// The badges of the managers' tabs, by relation, which the page loads after it shows.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub relation_manager_badges: Option<Option<BTreeMap<String, NavigationBadge>>>,
    /// Whether the managers' tabs follow a first tab of the record's own, in one row.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub relation_managers_combined: bool,
    /// The widgets above the record that the user may see, which read its key.
    #[serde(default)]
    pub header_widgets: Vec<Widget>,
    /// The widgets below the record that the user may see.
    #[serde(default)]
    pub footer_widgets: Vec<Widget>,
    /// What the page shows above its content in place of its title, heading, subheading and last
    /// breadcrumb, as the resource sets them.
    #[serde(default, skip_serializing_if = "PageHeading::is_empty")]
    pub heading: PageHeading,
    /// The record's sub-navigation, the pages of the record that the user may open, or else the
    /// sub-navigation of the cluster that the resource joins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's
    /// are those of the resources nested under it, and the cluster's those of its members. None when no
    /// item has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// Whether the page shows the record's timeline of the panel's activity log, which the user may
    /// see: the resource's policy's `view_activity`, or else its `view`, allows them.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub has_activity: bool,
    /// The record's timeline, newest first, a page at a time, which the page asks for as its
    /// Activity section scrolls into view.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub activity: Option<Option<ActivityPage>>,
    /// The panel's Activity page filtered by the record, when the user may open it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub activity_url: Option<Option<String>>,
    /// The AI access of the user whom the record is, which the resource's policy's
    /// `revoke_ai_access` lets an admin see and revoke here.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub ai_access: Option<Option<super::AiAccessState>>,
    /// The record's discussion, for a user who may read it, when the resource has one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub discussion: Option<Option<Discussion>>,
    /// The relation managers' tables and the widgets' data, each under its prop.
    #[serde(flatten)]
    pub keyed: RecordKeyedProps,
}

/// The props of the panel's activity log, `Halogen/Activity/Index`: its entries in a table, newest
/// first, which filters them by actor, resource, event and date, leaves out the logins until a filter asks
/// for them, searches them by the record's title or key, and expands each to its changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityIndexProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The log's table, as a resource whose slug is the page's path segment, `activity`.
    #[serde(default)]
    pub resource: Resource,
    /// The page of entries that the query asks for, each an `ActivityEntry` under `entry` beside the
    /// columns' values.
    #[serde(default)]
    pub records: Value,
    /// What the user may do to each entry, which is nothing.
    #[serde(default)]
    pub can: RecordAbilities,
    /// Where each entry's row leads: its record's View page, or nowhere.
    #[serde(default)]
    pub record_urls: RecordUrls,
    /// The drawings of the icons that the fields of the entries' changes name.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub record_icon_nodes: IconNodes,
    /// The table's search, sort, filters and page.
    #[serde(default)]
    pub query: TableQuery,
}

/// The props of a record's page of its related records, `Halogen/Resources/Related`: one relation
/// manager of the record, alone on a page of its own, whose rows' and header's actions run as the
/// manager's do in a tab.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcesRelatedProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The owner record's resource, as the user may see it.
    #[serde(default)]
    pub resource: Resource,
    /// The owner record's route key and title.
    #[serde(default)]
    pub record: ResourceRecord,
    /// The manager, whose table the prop `relationManager:{name}` holds.
    #[serde(default)]
    pub relation: RelationManagerTab,
    /// The page's title, the manager's label.
    #[serde(default)]
    pub title: String,
    /// The page's breadcrumbs: the owner's list, the owner record and the page itself.
    #[serde(default)]
    pub breadcrumbs: Vec<Breadcrumb>,
    /// The owner record's sub-navigation: the pages of the record that the user may open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the owner record's sub-navigation, by item URL, which the page loads after it
    /// shows: those of the resources nested under the record. None when none of them has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The manager's table, under its prop.
    #[serde(flatten)]
    pub keyed: RecordKeyedProps,
}

/// The props of a record's edit and View pages that are keyed by name: each relation manager's
/// table and each widget's data. A prop of any other name is refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RecordKeyedProps {
    /// The relation managers' tables.
    #[serde(flatten)]
    pub relation_managers: RelationManagerTables,
    /// The widgets' data.
    #[serde(flatten)]
    pub widgets: WidgetData,
}

impl<'de> Deserialize<'de> for RecordKeyedProps {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Keyed;

        impl<'de> Visitor<'de> for Keyed {
            type Value = RecordKeyedProps;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("relation managers' tables and widgets' data")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RecordKeyedProps, A::Error> {
                let mut props = RecordKeyedProps::default();
                while let Some(key) = map.next_key::<String>()? {
                    if let Some(prop) = RelationManagerProp::parse(&key) {
                        props.relation_managers.0.insert(prop, map.next_value()?);
                    } else if let Some(prop) = WidgetProp::parse(&key) {
                        props.widgets.0.insert(prop, map.next_value()?);
                    } else {
                        return Err(de::Error::unknown_field(
                            &key,
                            &["relationManager:{relation}", "widget:{name}"],
                        ));
                    }
                }
                Ok(props)
            }
        }

        deserializer.deserialize_map(Keyed)
    }
}

/// The tables of a record's relation managers, each under its prop, which loads with the page
/// when the manager is eager or its tab is open, and otherwise when its tab shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RelationManagerTables(pub BTreeMap<RelationManagerProp, RelationManagerTable>);

/// A relation manager's tab under a record's edit and View pages, which their `relationManagers`
/// prop lists.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationManagerTab {
    /// The relation's name, which is also the tab's key.
    pub name: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    pub icon: Option<Icon>,
    /// A group's managers, one under the other in its tab.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub managers: Vec<RelationManagerTab>,
}

/// A relation manager's table, the page's prop `relationManager:{relation}`: the manager's
/// schema, with the header actions that the user may run, and a page of the owner's related
/// records, with what the user may do to each.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelationManagerTable {
    /// The manager's schema, as the user may see it.
    pub resource: Resource,
    /// The labels of the records that the create modal's relationship selects start with.
    pub option_labels: OptionLabels,
    /// The page of related records that the manager's query asks for.
    pub records: Value,
    /// What the user may do to each record of the page.
    pub can: RecordAbilities,
    /// The values of the filters with a form that the query sets, by filter name, with the labels of
    /// the records that they choose. A value that the form's rules refuse has none. None for a table
    /// without such a filter.
    pub filter_forms: Option<BTreeMap<String, FilterForm>>,
    /// What the custom filters that the query sets keep, by filter name, as their `indicators`
    /// say: none for a filter without them, whose chip shows its label. Absent when no filter has any.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub filter_indicators: BTreeMap<String, Vec<FilterIndicator>>,
    /// What each record action is on each record of the page.
    pub record_actions: RecordActionStates,
    /// The drawings of the icons that the records' cells and record actions name, from the closures of
    /// the columns and the actions.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub record_icon_nodes: IconNodes,
    /// Where the table's `record_url` leads the rows. None for a table without one, whose rows open
    /// the Edit action that they allow, else their View action, over the page, and lead nowhere without
    /// either.
    pub record_urls: Option<RecordUrls>,
    /// The toolbar actions that each record of the page allows, which make it selectable.
    pub bulk_actions: BulkActionNames,
    /// The version of each record that a toolbar action requiring versions may select.
    pub record_versions: Option<RecordVersions>,
    /// The groups of the page's records, in order, when the query groups them.
    pub groups: Option<Vec<RecordGroup>>,
    /// The summaries of the columns that summarize their values, when any does.
    pub summaries: Option<TableSummaries>,
    /// The table's search, sort, group, filters, tab and page.
    pub query: TableQuery,
}

/// A table's search, sort, group, filters, tab and page, as its query string sets them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableQuery {
    /// The search, `?search=..`.
    pub search: Option<String>,
    /// The searches of the columns that search on their own, by column name,
    /// `?search_columns[email]=..`.
    #[serde(default)]
    pub search_columns: BTreeMap<String, String>,
    /// The columns to sort by, in turn, `?sort=-published_at,title`: each later one orders the
    /// records that the ones before it order alike.
    #[serde(default)]
    pub sort: Vec<SortLevel>,
    /// The group that keeps the records together, which orders them before the sort, `?group=stage`
    /// or `?group=-stage` for the groups from the highest value down.
    #[serde(default)]
    pub group: Option<SortLevel>,
    /// The page, `?page=..`.
    pub page: Option<u64>,
    /// The page of a cursor-paginated table, `?cursor=..`.
    pub cursor: Option<String>,
    /// The page size, `?per_page=..`.
    pub per_page: Option<u64>,
    /// The filters' values, by filter name, `?filter[status]=draft`.
    pub filters: BTreeMap<String, FilterValue>,
    /// The open tab, `?tab=..`.
    pub tab: Option<String>,
    /// The content locale that a table with translatable columns shows, the page's `?locale=..`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The layout in place of the rows, `?layout=board`, `?layout=calendar` or `?layout=planner`, which
    /// the table must offer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ListLayout>,
    /// How many records each column of the board shows, by its value, `?limits[draft]=50`: one page
    /// of the table's page size for a column without one. The column of the records without a value
    /// has the empty key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<String, u64>,
    /// What the calendar shows, `?calendar=week`, or else its default view. The other layouts have
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<CalendarView>,
    /// What the planner shows, `?planner=week`, or else its default view. The other layouts have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planner: Option<PlannerView>,
    /// The date that the calendar or the planner shows, `?date=2026-12-24`, or else today in the
    /// panel's time zone. The other layouts have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// The views of a list that a user may apply: their own, then those that others share with the
/// team, each in name order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedViews {
    /// The views.
    pub views: Vec<SavedView>,
    /// Whether the resource's policy lets the user share their views with the team.
    pub can_share: bool,
}

/// A list's state saved under a name, which its owner applies, renames, updates, shares or
/// deletes, and others apply or copy once it is shared.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedView {
    /// The view's key, a ULID.
    pub id: String,
    /// The view's name.
    pub name: String,
    /// What the view applies, through the table's whitelist as it stands.
    pub state: TableState,
    /// Whether the team sees the view.
    pub shared: bool,
    /// Whether a visit to the list without a query applies the view, for its owner.
    pub is_default: bool,
    /// Whether the view is the user's own, which only they change.
    pub is_own: bool,
}

/// A view that the command palette opens, of any list that the user may open.
/// `GET {panel}/saved-views` answers them all: the user's own, then those that others share, each in
/// name order. A list under one record, such as a relation manager's, has none here.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedViewLink {
    /// The view's key, a ULID.
    pub id: String,
    /// The view's name.
    pub name: String,
    /// What the menu calls the list.
    pub list_label: String,
    /// The path of the list, without a query.
    pub list_url: String,
    /// Whether the view is the user's own.
    pub is_own: bool,
    /// What the view applies, through the table's whitelist as it stands.
    pub state: TableState,
}

/// The state of a list that a saved view keeps: its query and the layout of its columns.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableState {
    /// The list's query string without its `?`, as its URL holds it: the search, the filters, the
    /// sort, the group, the tab and the page size, without the page.
    pub query: String,
    /// How the view lays the table's columns out, or none to leave the viewer's layout as it is.
    #[serde(default)]
    pub layout: Option<TableLayout>,
}

/// How a viewer lays a table out: which columns show, in which order, which stay pinned at the
/// start while the rest scroll, how wide the columns they resized are, in pixels, and how dense
/// the rows are. The browser keeps it per user, panel and resource, and a saved view keeps it with
/// its query. It names the table's columns only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableLayout {
    /// Whether each toggleable column shows, by column name.
    pub column_visibility: BTreeMap<String, bool>,
    /// The columns in the viewer's order, which the others follow in the table's.
    pub column_order: Vec<String>,
    /// The columns pinned at the start, in order.
    pub pinned: Vec<String>,
    /// The width of each column that the viewer resized, in pixels, by column name.
    pub column_sizing: BTreeMap<String, u32>,
    /// How much room the rows take.
    pub density: TableDensity,
}

/// A level of a table's sort, or its group, and its direction: `name` in the query string, or
/// `-name` from the highest value down.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SortLevel {
    /// The column or the group.
    pub name: String,
    /// Whether it runs from the highest value down.
    pub descending: bool,
}

/// A column of a board as the list's query fills it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoardColumnRecords {
    /// The column's value as text, or none for the records without a value.
    #[serialize_always]
    pub value: Option<String>,
    /// The title of the related record that a board by a relation has as the column.
    pub label: Option<String>,
    /// How many of the matching records the column holds, of which the page has the first ones.
    pub total: u64,
}

/// A row of a planner for the user.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlannerRow {
    /// The key of the related record as text, or none for the row of the records without one.
    #[serialize_always]
    pub value: Option<String>,
    /// The title of the related record that the row is of.
    pub label: Option<String>,
    /// The time that the row isn't free, which the planner shades and which refuses nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable: Vec<UnavailableTime>,
}

/// A stretch of time in a row of a planner, whose moments are as its columns hold them: instants in
/// UTC, wall times, or dates.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnavailableTime {
    /// When it starts.
    pub start: String,
    /// When it ends: the moment itself, or the last day for a planner of dates.
    pub end: String,
}

/// A layout of a list's records in place of its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ListLayout {
    /// The columns of the table's [`Board`](crate::Board).
    Board,
    /// The table's [`Calendar`](crate::Calendar).
    Calendar,
    /// The table's [`Planner`](crate::Planner).
    Planner,
}

/// What a calendar shows around its date.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarView {
    /// The date's month, in whole weeks.
    #[default]
    Month,
    /// The date's week.
    Week,
    /// The date alone.
    Day,
    /// The date's month as a list, by day.
    Agenda,
}

/// What a planner shows across, around its date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlannerView {
    /// The hours of the date.
    Day,
    /// The days of the date's week.
    Week,
    /// The days of the date's month.
    Month,
}

/// The records of one group on a page of a grouped list: they follow each other from `start`, and a
/// group goes on to the next page when the page ends inside it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordGroup {
    /// The group's value as text, which tells the groups apart, or none for the records without a
    /// value.
    pub key: Option<String>,
    /// What the group's row says: the value's label, a related record's title or a day in ISO 8601,
    /// or none for the records without a value.
    pub title: Option<String>,
    /// The index on the page of the group's first record.
    pub start: u64,
    /// How many of the page's records the group holds.
    pub count: u64,
    /// The group's summaries, by column name, which the columns' summarizers fill.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub summaries: BTreeMap<String, Value>,
}

/// The neighbours of a record page's record in the list that the page's `list` query holds: the nearest
/// before and after it in the list's order whose same page the user may open, and its place among the
/// records that the list matches.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordNavigation {
    /// The route key of the record before it, or none for the first.
    pub previous: Option<String>,
    /// The route key of the record after it, or none for the last.
    pub next: Option<String>,
    /// The record's place in the list, from 1, or none for a record that the list doesn't match and one past
    /// the records that the backend counts.
    pub position: Option<u64>,
    /// How many records the list matches, or none for more than the backend counts: the table's count
    /// limit, and 10,000 at most.
    pub total: Option<u64>,
}

/// The values of a table's summaries, by column name and then by the summarizer's kind: a sum, an
/// average or a count as a number, or as text for a `Decimal` or a whole number past what a
/// JavaScript number holds, and a range as its `min` and `max`. A summary of no values is `null`.
pub type ColumnSummaries = BTreeMap<String, BTreeMap<String, Value>>;

/// The summaries of a list's columns: over the records of the page, when they aren't all the
/// matching records, and over all the records that the query matches.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableSummaries {
    /// The summaries of the page's records, which a list with one page, or one that scrolls on
    /// without pages, has none of.
    pub page: Option<ColumnSummaries>,
    /// The summaries of all the records that the list's search, filters and tab match: none for a
    /// table over a source whose page holds only some of them.
    #[serialize_always]
    pub all: Option<ColumnSummaries>,
}

/// A filter's value in the query string: one for `filter[name]`, a list for a repeated
/// `filter[name][]`, or the values of a filter's fields, keyed, for `filter[name][field]`, as a
/// custom filter's form and a query builder's rules send them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterValue {
    /// One value.
    One(String),
    /// A list of values.
    Many(Vec<String>),
    /// The values of the filter's fields, by key.
    Fields(BTreeMap<String, FilterValue>),
}

/// What the user may do to a record, as the `can` props name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordAbility {
    /// Open the record's View page.
    View,
    /// Edit the record.
    Update,
    /// Delete the record.
    Delete,
}

/// What the user may do to each record of a table's page, by route key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordAbilities(pub BTreeMap<String, Vec<RecordAbility>>);

/// The URLs that a table's `record_url` gives its rows, by route key: none for a row that isn't a
/// link. A row the table gives no URL links to its record's page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordUrls(pub BTreeMap<String, Option<String>>);

/// The route key of each record's parent in a list that shows as a tree, by the record's own route key. A
/// record without a parent isn't here. One whose parent the list doesn't hold, such as one in the
/// trash, is null.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordParents(pub BTreeMap<String, Option<String>>);

/// What each record action is on each record of a table's page, by route key, then by action
/// name. A record doesn't show an action that it has no state for.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecordActionStates(pub BTreeMap<String, BTreeMap<String, RecordActionState>>);

/// The names of the bulk actions that each record of the list's page allows, by route key. A
/// record without any can't be selected.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkActionNames(pub BTreeMap<String, Vec<String>>);

/// The version token (D24) of each record of a table's page that a bulk action requiring versions
/// may select, by route key, which the action's run sends back for the selected records.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordVersions(pub BTreeMap<String, String>);

/// The labels of the records that a record's relationship fields have chosen, by field, or for a
/// select in a list's items, by its path, as `sections.story.post_id`, which the edit and View pages
/// preload. Those at such a path also name what an item that the user adds to the list starts with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OptionLabels(pub BTreeMap<String, OptionLabel>);

impl OptionLabels {
    /// Whether no field has a label.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What a relationship field has chosen: a record's label, or as options, a `belongs_to_many`
/// field's records, or the records that a select in a list's items chose across the items, those of a
/// polymorphic relation with their type as `parent`. For an icon picker, the drawings of the icons
/// that it holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptionLabel {
    /// The chosen record's label.
    Label(String),
    /// The chosen records, as options.
    Options(Vec<SelectOption>),
    /// The drawings of the icons that an icon picker holds.
    Icons(IconNodes),
}

/// What the modal of a simple resource's list starts from: blank, for a create, with the labels of
/// the records that its relationship selects start with, or the record that it edits, without the
/// fields that the user may not see, with the labels and the files that its fields hold, and the
/// form of a locked record, which the modal shows read-only.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordModal {
    /// The record that the modal edits, or none for a create.
    pub record: Option<ResourceRecord>,
    /// The labels of the records that the form's relationship fields hold.
    #[serde(default)]
    pub option_labels: OptionLabels,
    /// The URLs of the files that the record's file fields hold.
    #[serde(default)]
    pub file_urls: FileUrls,
    /// The signed URLs that download the files of the record's `downloadable` fields, under their
    /// original names where the field keeps them.
    #[serde(default)]
    pub download_urls: FileUrls,
    /// The files of the record's `openable` fields that the user may open, for the renderer to show
    /// over the page. Absent where no field is `openable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_details: Option<FileDetailsByPath>,
    /// The form of a record that the resource's `form_locked` locks, every field read-only.
    pub locked_form: Option<Form>,
}

/// URLs of the files that a record's file fields hold, by field and then by path, which preview or
/// download them. A signed URL expires.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileUrls(pub BTreeMap<String, BTreeMap<String, String>>);

/// The files that a record's `openable` file fields hold, by field and then by path, as [`FileUrls`]
/// keys its URLs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDetailsByPath(pub BTreeMap<String, BTreeMap<String, FileDetails>>);

/// A stored file as an entry, a column or a file field shows it. The server tells an image, a PDF,
/// audio and video by the file's first bytes, never by its name or the type that its disk reports,
/// and only such a file has a `viewer`. HTML, SVG and XML are none of them, so a renderer offers every
/// other file as a download. A file that its disk no longer has carries its `name` alone.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileDetails {
    /// The name that the file had on the computer it came from, where the record keeps it, or the last
    /// segment of its path.
    pub name: String,
    /// The file's size, in bytes.
    pub size: Option<u64>,
    /// The MIME type that the file's first bytes show, such as `application/pdf`, which `url` serves
    /// it as.
    #[serde(rename = "type")]
    pub mime_type: Option<String>,
    /// How a renderer shows the file over the page. Absent for one that it only downloads.
    pub viewer: Option<FileViewer>,
    /// The URL that shows the file in the page: signed, for an image, audio and video, or the panel's
    /// own for a PDF, which it serves without the sandbox that keeps some browsers from drawing one.
    pub url: Option<String>,
    /// The signed URL that downloads the file under its name.
    pub download_url: Option<String>,
    /// When `url` and `download_url` expire, in seconds since the Unix epoch. A renderer asks for the
    /// prop that holds the file again rather than use them past it.
    pub expires_at: Option<i64>,
}

/// An image that an [`ImageColumn`](crate::ImageColumn) or an [`ImageEntry`](crate::ImageEntry) shows
/// by its own name, such as one of a record's media.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NamedImage {
    /// The text under the image in an [`ImageEntry`](crate::ImageEntry), such as who took it. A column and a
    /// stack draw none.
    pub caption: Option<String>,
    /// The image's text alternative.
    pub name: String,
    /// The URL that shows the image. Absent for a file that has no picture, which shows as an icon.
    pub url: Option<String>,
}

/// How a renderer shows a file over the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileViewer {
    /// An image, which zooms.
    Image,
    /// A PDF, in the browser's own reader.
    Pdf,
    /// Audio.
    Audio,
    /// Video.
    Video,
}

/// What a cell or an entry of a relationship shows of its related record in a card, `GET
/// {resource}/{key}/peek`, under the policy's `view`: the infolist of the record's View page with the
/// entries that `entries[]` names, in their order, or else with every entry outside a lazy section.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordPeek {
    /// The entries, as the user may see them on the record, without an action.
    pub infolist: Infolist,
    /// What the entries show.
    pub states: EntryStates,
    /// The drawings of the icons that the infolist names.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// What a record's View page shows of it in a modal, `GET {resource}/{key}/record-view`, under the
/// policy's `view`: the record's infolist with every lazy section's entries, or else its form
/// read-only with the labels and URLs that the form shows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordView {
    /// The resource, as the user may see it on the record.
    pub resource: Resource,
    /// The record, with the states of the entries that the infolist shows outside lazy sections.
    pub record: ResourceRecord,
    /// The labels of the records that the form's relationship fields have chosen, which only the
    /// form needs.
    pub option_labels: Option<OptionLabels>,
    /// The URLs of the files that the form's file fields hold, which only the form needs.
    pub file_urls: Option<FileUrls>,
    /// The signed URLs that download the files of the form's `downloadable` fields, under their
    /// original names where the field keeps them, which only the form needs.
    pub download_urls: Option<FileUrls>,
    /// The files of the form's `openable` fields that the user may open, for the renderer to show
    /// over the page. Absent where no field is `openable`.
    pub file_details: Option<FileDetailsByPath>,
    /// The URLs that the record's entries link to, by name.
    pub entry_urls: BTreeMap<String, String>,
    /// The states of the entries of the infolist's lazy sections, by section key.
    pub lazy_entries: Option<BTreeMap<String, EntryStates>>,
}

/// The records that a bulk action runs on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BulkSelection {
    /// The selected records by route key, with their versions as the page showed them for an action
    /// that requires them.
    Keys {
        /// The route keys of the selected records.
        keys: Vec<String>,
        /// The selected records' versions, by route key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        versions: Option<RecordVersions>,
    },
    /// Every record that the list's search, filters and tab match but those deselected since.
    All {
        /// Always `true`.
        all: bool,
        /// The route keys of the records deselected since. Without it, none was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        except: Option<Vec<String>>,
    },
}

/// The JSON body of a bulk action's run, `POST {resource}/bulk-actions/{action}` and a relation
/// manager's: the records that it runs on, beside the modal's input.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BulkActionRun {
    /// The records that the action runs on.
    #[serde(flatten)]
    pub selection: BulkSelection,
    /// The modal's input, by field.
    pub input: Map<String, Value>,
}

/// The JSON body that saves a list's state as a view, `POST {resource}/saved-views`, which needs a
/// `name`, or changes one of the user's views, `PATCH {resource}/saved-views/{id}`, which keeps what
/// it leaves out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedViewWrite {
    /// The view's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The list's query string, without its `?`, or none for the list's defaults.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub query: Option<Option<String>>,
    /// The layout of the list's columns, or none to leave the viewer's as it is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub layout: Option<Option<TableLayout>>,
    /// Whether the team sees the view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
    /// Whether a visit to the list without a query applies the view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_record_page_reads_its_keyed_props_and_refuses_any_other() {
        let table = json!({
            "resource": serde_json::to_value(crate::tests::resource()).unwrap(), "optionLabels": {}, "records": { "data": [] }, "can": {},
            "recordActions": {}, "bulkActions": {},
            "query": { "search": null, "searchColumns": {}, "sort": [], "group": null, "page": null, "cursor": null,
                "perPage": null, "filters": {} },
        });
        let page = json!({
            "record": { "id": 1 }, "canView": true,
            "relationManager:posts": table, "widget:posts-overview": { "total": 3 },
        });
        let edit: ResourcesEditProps = serde_json::from_value(page.clone()).unwrap();
        let table = &edit.keyed.relation_managers.0[&RelationManagerProp::new("posts")];
        assert_eq!(table.records, json!({ "data": [] }));
        assert_eq!(
            edit.keyed.widgets.0[&WidgetProp::new("posts-overview")],
            json!({ "total": 3 })
        );
        let mut unknown = page.clone();
        unknown["canEdit"] = json!(true);
        let error = serde_json::from_value::<ResourcesEditProps>(unknown).unwrap_err();
        assert_eq!(
            error.to_string(),
            "unknown field `canEdit`, expected `relationManager:{relation}` or `widget:{name}`"
        );
        let mut renamed = page;
        renamed["relationManager:posts"]["recordUrl"] = json!({});
        assert!(serde_json::from_value::<ResourcesEditProps>(renamed).is_err());
    }

    #[test]
    fn the_list_refuses_a_prop_that_isnt_a_widgets() {
        let error = serde_json::from_value::<ResourcesIndexProps>(json!({ "relationManager:posts": {} })).unwrap_err();
        assert_eq!(
            error.to_string(),
            "unknown field `relationManager:posts`, expected `widget:{name}`"
        );
    }
}
