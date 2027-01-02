use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{FileDetailsByPath, FileUrls, OptionLabels, ResourceRecord, SharedProps, WidgetData};
use crate::components::is_false;
use crate::{
    Breadcrumb, Dashboard, NavigationBadge, Page, RecordActionState, SubNavigationItem, TableWidgetData, Widget,
};

/// The props of a dashboard's page, `Halogen/Dashboard`. The panel's home page without a dashboard
/// sends no `dashboard`, and `guide` or `hidden_resources` where they apply.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// What each action in the page's header is for the user, by name: the header hides an action
    /// without a state, and shows a disabled one with its tooltip.
    pub action_states: Option<BTreeMap<String, RecordActionState>>,
    /// The badges of the header's actions whose `countBadge` is set, by name, which the page loads
    /// after it shows: an action with nothing to show has none. Absent when no action that the user
    /// sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The dashboard, with the widgets and header actions that the user may see.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub dashboard: Option<Option<Dashboard>>,
    /// The values of the dashboard's filters that the query string sets, by field.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub filters: Option<Option<Map<String, Value>>>,
    /// The errors of the filters' values that their rules refuse, by field.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub filter_errors: Option<Option<BTreeMap<String, String>>>,
    /// The labels of the records that the filters' relationship selects hold, by field.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub option_labels: Option<Option<OptionLabels>>,
    /// A dashboard's breadcrumbs in a cluster: the cluster and the dashboard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
    /// The sub-navigation of the cluster that the dashboard joins: the cluster's members that the
    /// user may open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows:
    /// none when no member of the cluster has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The first steps in a panel that registers no resource and no page, beside the profile and a
    /// tenant's own. Absent once it registers one, whoever reads the page, and on the page of a
    /// dashboard.
    pub guide: Option<HomeGuide>,
    /// The resources that the menu leaves out because the user may not list their records, only while the
    /// application runs in its framework's debug mode. Absent when it leaves out none, when the host
    /// builds the menu itself, and on the page of a dashboard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_resources: Vec<HiddenResource>,
    /// The data of each widget, under its prop; a prop of any other name is refused.
    #[serde(flatten)]
    pub widgets: WidgetData,
}

/// The first steps in an empty panel, in the words of the backend's language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HomeGuide {
    /// The command that writes a resource.
    pub resource_command: String,
    /// The command that writes a home dashboard.
    pub dashboard_command: String,
    /// The file that holds the rule of who may use the panel, from the application's root.
    pub access_file: String,
    /// Whether the application runs in its local environment. Absent anywhere else.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_local: bool,
    /// The page of the docs that starts from an empty panel.
    pub docs_url: String,
}

/// A resource whose records the user may not list.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HiddenResource {
    /// Its label in the menu, such as `Products`.
    pub label: String,
    /// The policy's method to check, as the language writes it, such as `ProductPolicy::view_any`. A rule of the panel
    /// may have refused before it. Absent when the policy has no such method, which lets nobody in.
    pub policy_method: Option<String>,
}

/// The props of the page of a visit that failed, `Halogen/Error`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// What a refused page of a resource asked, for the developer: only on a `403`, and only while the application
    /// runs in its framework's debug mode. Absent everywhere else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denial: Option<ErrorDenial>,
    /// What the page says in place of its status's words, which the panel writes for the user. Absent where those say
    /// enough.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The failure.
    #[serde(default)]
    pub error: PageError,
    /// The ID of the request, which each line that it wrote to the server's log has and its `X-Request-Id` header
    /// holds. Only where the server failed, with a status from `500` on.
    #[serde(default, rename = "requestId", skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

/// What a refused page of a resource asked of the policy.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ErrorDenial {
    /// What the user may not open, such as `Products`. Absent unless the page is the resource's list, and so all of it.
    pub label: Option<String>,
    /// The policy's method to check, as the language writes it, such as `ProductPolicy::view_any`. A rule of the panel
    /// may have refused before it. Absent when the policy has no such method, which lets nobody in.
    pub policy_method: Option<String>,
}

/// Why a visit failed, as the error page tells it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageError {
    /// The response's status, such as `404`.
    pub status: u16,
    /// The error's message, which a `402`, a `403` and a `410` show, since the policy or the panel writes it for
    /// the user.
    pub message: String,
}

/// The record that the actions of a record page's header run on, at its resource's own URLs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionRecord {
    /// The resource's slug, which a nested resource's starts with its parent record's path.
    pub resource: String,
    /// The record's route key.
    pub key: String,
    /// The record's title.
    pub title: String,
    /// What one record of the resource is called, which Delete's confirmation names.
    pub model_label: String,
}

/// The props of a schema page, `Halogen/Pages/Show`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PagesShowProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The page, with its form as the user may see it and the header actions they may run.
    #[serde(default)]
    pub page: Page,
    /// What each action in the page's header is for the user, by name: the header hides an action
    /// without a state, and shows a disabled one with its tooltip.
    pub action_states: Option<BTreeMap<String, RecordActionState>>,
    /// The badges of the header's actions whose `countBadge` is set, by name, which the page loads
    /// after it shows: an action with nothing to show has none. Absent when no action that the user
    /// sees has such a badge.
    pub action_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The record that the header's actions run on, when a record page shows any. Without it they run on
    /// no record, at the page's own URL.
    pub action_record: Option<ActionRecord>,
    /// The data that the page's `mount` gives its form, with only the form's fields and its entries'
    /// states, or none when it mounts nothing.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record: Option<Option<ResourceRecord>>,
    /// The URLs of the files that the mounted data's file fields hold.
    #[serde(default)]
    pub file_urls: FileUrls,
    /// The signed URLs that download the files of the mounted data's `downloadable` fields, under their
    /// original names where the field keeps them.
    #[serde(default)]
    pub download_urls: FileUrls,
    /// The files of the mounted data's `openable` fields that the user may open, for the renderer to show
    /// over the page. Absent where no field is `openable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_details: Option<FileDetailsByPath>,
    /// The URLs that the entries link to, by name.
    #[serde(default)]
    pub entry_urls: BTreeMap<String, String>,
    /// What each of the form's actions that run on the server is for the user, by name.
    #[serde(default)]
    pub form_actions: BTreeMap<String, RecordActionState>,
    /// Whether the page is the panel's profile, which the form that changes the user's password
    /// follows.
    #[serde(default)]
    pub is_profile: bool,
    /// The profile's section of the user's multi-factor authentication, when the panel has it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub multi_factor_authentication: Option<Option<super::MultiFactorAuthenticationState>>,
    /// The profile's section of the devices that the user is logged in on. Absent on another page, for a
    /// user who acts as another, and when the panel leaves it out.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub devices: Option<Option<super::DevicesState>>,
    /// The profile's switch of the discussions' emails, in a panel that sends them and keeps what a user
    /// muted.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub discussion_mail: Option<Option<crate::DiscussionMailState>>,
    /// The profile's section that deletes the user's account, when the panel has it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub account_deletion: Option<Option<super::AccountDeletionState>>,
    /// The user's AI access, which the form's `AiAccess` component shows, when it places one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub ai_access: Option<Option<super::AiAccessState>>,
    /// The labels of the records that the form's relationship selects hold, by field.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub option_labels: Option<Option<OptionLabels>>,
    /// The page's table, under its form, whose state lives under `table` in the query string: none
    /// when the page has no table.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub table: Option<Option<TableWidgetData>>,
    /// Whether the panel takes no password at its login, so the profile leaves out the form that changes
    /// the user's.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_password_login: bool,
    /// The widgets above the page's content that the user may see.
    #[serde(default)]
    pub header_widgets: Vec<Widget>,
    /// The widgets below the page's content that the user may see.
    #[serde(default)]
    pub footer_widgets: Vec<Widget>,
    /// A record page's breadcrumbs, its resource's list, its record and the page itself, or a cluster's
    /// page's, the cluster and the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
    /// A record page's sub-navigation, the pages of its record that the user may open, or a cluster's
    /// page's, the cluster's members that the user may open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_navigation: Vec<SubNavigationItem>,
    /// The badges of the sub-navigation, by item URL, which the page loads after it shows: a record
    /// page's are those of the resources nested under its record, and a cluster's page's those of the
    /// cluster's members. None when no item has a badge.
    pub sub_navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// The page's discussion, when it has one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub discussion: Option<Option<crate::Discussion>>,
    /// The data of each widget, under its prop; a prop of any other name is refused.
    #[serde(flatten)]
    pub widgets: WidgetData,
}
