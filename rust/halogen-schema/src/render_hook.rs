use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::PageComponent;

/// A place in the panel's layout where a component of an asset module renders, as Filament's
/// `PanelsRenderHook` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderHook {
    /// In the document's `<head>`, which takes the `<meta>`, `<link>` and `<title>` that the
    /// component renders, on every page.
    HeadEnd,
    /// The end of the document's body, on every page, such as a support chat.
    BodyEnd,
    /// Above the login form.
    LoginFormBefore,
    /// Below the login form, such as a link to single sign-on.
    LoginFormAfter,
    /// Above the form that asks for the email address whose password to reset.
    RequestPasswordResetFormBefore,
    /// Below the form that asks for the email address whose password to reset.
    RequestPasswordResetFormAfter,
    /// Above the form that sets a new password.
    ResetPasswordFormBefore,
    /// Below the form that sets a new password.
    ResetPasswordFormAfter,
    /// The start of the sidebar's navigation.
    SidebarNavStart,
    /// The end of the sidebar's navigation.
    SidebarNavEnd,
    /// Above the user menu, at the foot of the sidebar.
    UserMenuBefore,
    /// Below the user menu.
    UserMenuAfter,
    /// The start of the bar above each page, before its breadcrumbs.
    TopbarStart,
    /// The end of the bar above each page, after its search and its bell.
    TopbarEnd,
    /// Before the tenant menu, at the top of the sidebar of a panel with tenants.
    TenantMenuBefore,
    /// After the tenant menu.
    TenantMenuAfter,
    /// Before the global search.
    GlobalSearchBefore,
    /// After the global search.
    GlobalSearchAfter,
    /// Above each page's heading.
    ContentBefore,
    /// Below each page's content.
    ContentAfter,
    /// Above the page's heading, inside its header, after the breadcrumbs.
    PageHeaderHeadingBefore,
    /// Below the page's heading and its description, such as a banner about the record.
    PageHeaderHeadingAfter,
    /// Before the actions of the page's header.
    PageHeaderActionsBefore,
    /// After the actions of the page's header.
    PageHeaderActionsAfter,
    /// Above the widgets at the top of a page.
    PageHeaderWidgetsBefore,
    /// Below the widgets at the top of a page.
    PageHeaderWidgetsAfter,
    /// Above the widgets at the foot of a page.
    PageFooterWidgetsBefore,
    /// Below the widgets at the foot of a page.
    PageFooterWidgetsAfter,
    /// Before the sub-navigation of a record's or a cluster's pages.
    SubNavigationBefore,
    /// After the sub-navigation.
    SubNavigationAfter,
    /// The start of a list's tabs.
    ListRecordsTabsStart,
    /// The end of a list's tabs.
    ListRecordsTabsEnd,
    /// Above a list's table.
    ListRecordsTableBefore,
    /// Below a list's table.
    ListRecordsTableAfter,
    /// Above the relation managers of a record's page.
    RelationManagerBefore,
    /// Below the relation managers.
    RelationManagerAfter,
    /// The start of a table's toolbar, before its search.
    TableToolbarStart,
    /// The end of a table's toolbar, after its Filters and View buttons.
    TableToolbarEnd,
    /// The end of a table's empty state, below its heading, its description and its actions, such as a
    /// link to import records.
    TableEmptyStateEnd,
    /// Before each row's actions, once per row: the component receives the row's record's route key as
    /// `recordKey` beside its props.
    TableRecordActionsBefore,
    /// After each row's actions, once per row, with the row's record's route key as `recordKey`.
    TableRecordActionsAfter,
    /// The start of the form of a resource's create or edit page or of a schema page, above its fields.
    FormStart,
    /// The end of the form, below its fields and above its buttons.
    FormEnd,
    /// Above an action modal's content and form, below its heading.
    ActionModalContentBefore,
    /// Below an action modal's form, above its buttons.
    ActionModalContentAfter,
    /// The start of a table widget, above its heading and its table.
    TableWidgetStart,
    /// The end of a table widget, below its table.
    TableWidgetEnd,
    /// Inside the user menu, above its items, as a group of the menu of its own.
    UserMenuItemsBefore,
    /// Inside the user menu, below its items and above its appearance and language choices, as a group
    /// of the menu of its own.
    UserMenuItemsAfter,
    /// Inside the tenant menu, above its tenants.
    TenantMenuItemsBefore,
    /// Inside the tenant menu, below its items and above the registration of a tenant.
    TenantMenuItemsAfter,
}

impl RenderHook {
    /// Whether every page that has the place shows it above its content, so that the props which each
    /// visit computes for it come with the page.
    #[must_use]
    pub const fn is_above_content(self) -> bool {
        matches!(
            self,
            Self::ContentBefore | Self::PageHeaderHeadingBefore | Self::PageHeaderHeadingAfter | Self::FormStart
        )
    }
}

/// A component that a [`RenderHook`] renders, by the name its asset module registers it under, and
/// the pages it renders on.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderHookComponent {
    /// Where it renders.
    pub hook: RenderHook,
    /// The name that the asset module registers the component under.
    pub component: String,
    /// What the component receives as `props`: `null` for a component whose props each visit
    /// computes, which `propsKey` names.
    pub props: Value,
    /// The key of the component's props when each visit computes them for the user on the page: in the
    /// shared prop `pageHookProps` for a hook [above the page's content](RenderHook::is_above_content),
    /// and in the optional shared prop `renderHookProps` for any other, which the page asks for once
    /// the component shows.
    pub props_key: Option<String>,
    /// The slugs of the resources on whose pages it renders, or every page's when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<String>,
    /// The pages it renders on, or every page when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<PageComponent>,
}
