package schema

import "encoding/json/jsontext"

// AssetModule is an ES module that registers the host's or a plugin's components and pages. One
// that lists none of them loads with every page of the panel's layout; one that lists them loads
// with a page that shows one of them, before the page renders.
type AssetModule struct {
	// Components is the components that it registers, which a page shows as a custom component or
	// in a render hook.
	Components []string `json:"components,omitzero"`
	// Pages is the custom pages that it registers.
	Pages []string `json:"pages,omitzero"`
	// Stylesheets is the URLs of the stylesheets that load with it, before what it registers renders.
	Stylesheets []string `json:"stylesheets,omitzero"`
	// URL is its URL, at its content hash.
	URL string `json:"url"`
}

// Auth is the logged-in user, as every page shares them.
type Auth struct {
	// Impersonation is the impersonation that the user is in, when another user acts as them.
	Impersonation *Impersonation `json:"impersonation,omitzero"`
	// User is the user, or none for a guest.
	User *PanelUser `json:"user"`
}

// Broadcasting is how the browser of a panel that broadcasts connects to its Reverb server, which
// speaks the Pusher protocol: the application's key, never its secret, the server's host and port,
// and the panel's route that authorizes the private channels.
type Broadcasting struct {
	// AuthEndpoint is the URL that authorizes a subscription to a private channel of the page shown,
	// the panel's `{panel}/broadcasting/auth`, or under a tenant the tenant's
	// `{panel}/{tenant}/broadcasting/auth`.
	AuthEndpoint string `json:"authEndpoint"`
	// ForceTLS is whether the connection is encrypted, `wss`.
	ForceTLS bool `json:"forceTls"`
	// Key is the application's key, `REVERB_APP_KEY`.
	Key string `json:"key"`
	// WsHost is the server's host, such as `localhost`.
	WsHost string `json:"wsHost"`
	// WsPort is the server's port, such as `8080`.
	WsPort int `json:"wsPort"`
}

// CreatableResource is a resource whose records the user may create, which the command palette offers
// Create for on every page.
type CreatableResource struct {
	// ModelLabel is the name of one of its records, such as `post`.
	ModelLabel string `json:"modelLabel"`
	// URL is where the user creates one: the resource's create page, or a simple resource's list with
	// its create modal open.
	URL string `json:"url"`
}

// DatabaseNotification is a notification that a user keeps in their notifications until they remove
// it.
type DatabaseNotification struct {
	// CreatedAt is when it was sent, as an RFC 3339 timestamp.
	CreatedAt string `json:"createdAt"`
	// ID is the notification's key.
	ID string `json:"id"`
	// Notification is what the notification says.
	Notification Notification `json:"notification"`
	// ReadAt is when the user read it, as an RFC 3339 timestamp, or none while it is unread.
	ReadAt *string `json:"readAt,omitzero"`
}

// DatabaseNotificationPage is a page of the user's notifications, an infinite scroll prop whose
// cursors travel apart from it.
type DatabaseNotificationPage struct {
	// Data is the page's notifications, newest first.
	Data []DatabaseNotification `json:"data"`
	// IconNodes is the drawings of the icons that the page's notifications name.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
}

// DatabaseNotifications is how the panel shows the users' notifications.
type DatabaseNotifications struct {
	// PollingInterval is how often the bell reloads the unread count, in milliseconds, or never
	// without one.
	PollingInterval *int64 `json:"pollingInterval,omitzero"`
	// Position is where the bell sits, in the header unless set.
	Position DatabaseNotificationsPosition `json:"position,omitzero"`
}

// DatabaseNotificationsPosition is where the bell that opens the users' notifications sits: in the
// header, or in the sidebar.
type DatabaseNotificationsPosition string

// The values of DatabaseNotificationsPosition.
const (
	// The header above the page's content.
	DatabaseNotificationsPositionTopbar DatabaseNotificationsPosition = "topbar"
	// The sidebar, above the user menu.
	DatabaseNotificationsPositionSidebar DatabaseNotificationsPosition = "sidebar"
)

// Density is how much room the panel's controls, rows and sections take, as one set of the design
// system's tokens. Whatever the density, a control on a touch screen keeps a hit area of at least
// 44px.
type Density string

// The values of Density.
const (
	// Controls, rows and gaps at their full size, the default.
	DensityComfortable Density = "comfortable"
	// Smaller controls, rows and gaps, which show more of a list or a form at once.
	DensityCompact Density = "compact"
)

// EnvironmentIndicator is the mark of the environment that the application runs in, which tells its
// pages from another's.
type EnvironmentIndicator struct {
	// Color is the color of the badge and of the line along the top of the window.
	Color Color `json:"color"`
	// Label is the environment's name, such as `Staging`.
	Label string `json:"label"`
}

// ErrorNotification is the wording of the toast of a failed request.
type ErrorNotification struct {
	// Body is the text under the heading.
	Body *string `json:"body,omitzero"`
	// Title is the toast's heading.
	Title string `json:"title"`
}

// GlobalSearch is how the command palette searches the panel's records.
type GlobalSearch struct {
	// Debounce is how long the palette waits for the user to stop typing before it searches, in
	// milliseconds.
	Debounce int64 `json:"debounce"`
	// KeyBindings is the keyboard shortcuts that open the palette, in one string, each apart by a
	// space, as UI SDK takes them: `mod+k`. The top bar's search field shows the first.
	KeyBindings string `json:"keyBindings"`
}

// Impersonation is another user's acting as the logged-in user, which every page's banner shows
// with a way to stop.
type Impersonation struct {
	// StopURL is where "Return to your account" sends its `DELETE`.
	StopURL string `json:"stopUrl"`
}

// MenuItem is an item of the user menu: a link, such as to the user's profile, or an action that
// runs for the user, such as clearing their drafts, which posts to
// `{panel}/user-menu/actions/{name}`.
type MenuItem struct {
	// Action is the action that the item runs, for an action, with its modal.
	Action *Action `json:"action,omitzero"`
	// Color is the item's color, such as `danger` for one that deletes.
	Color Color `json:"color,omitzero"`
	// Icon is the icon before the item's text.
	Icon Icon `json:"icon,omitzero"`
	// Label is the item's text.
	Label string `json:"label"`
	// OpenURLInNewTab is whether the link opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// URL is where the link leads, for a link.
	URL *string `json:"url,omitzero"`
}

// NavigationGroup is a group of the panel's sidebar. The items without a group form one group
// without a label.
type NavigationGroup struct {
	// Collapsed is whether the group starts collapsed, until the user opens it.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether the user can collapse the group.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Icon is the icon that stands for the group in a sidebar collapsed to its icons, as the one
	// menu of its items.
	Icon Icon `json:"icon,omitzero"`
	// IconNodes is the drawings of the group's icon and of its items'.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Items is the links in the group, in order.
	Items []NavigationItem `json:"items"`
	// Label is the group's heading, or none for the items without a group.
	Label *string `json:"label,omitzero"`
}

// NavigationItem is a link of the panel's sidebar, such as a resource's list.
type NavigationItem struct {
	// ActiveIcon is the icon in place of `icon` while the item is active.
	ActiveIcon Icon `json:"activeIcon,omitzero"`
	// ActivePattern matches the path of the pages that the item is active on, with `*` for any run of
	// characters, and one that ends the pattern after a segment's name keeps to that segment:
	// `/admin/posts*` covers the list and every page under it, never `/admin/posts-archive`. A pattern
	// with a query string, such as `/admin/posts?tab=draft`, matches the page's path and query string.
	ActivePattern string `json:"activePattern"`
	// Children is the items under this one, in order, which the navigation nests below it. A child has
	// none.
	Children []NavigationItem `json:"children,omitzero"`
	// Icon is the icon before the link's text.
	Icon Icon `json:"icon,omitzero"`
	// IsCluster is whether the link is a cluster's, which opens the first of its members that the user
	// may open.
	IsCluster *bool `json:"isCluster,omitzero"`
	// Label is the link's text.
	Label string `json:"label"`
	// Live refreshes the badge as records change.
	Live *Live `json:"live,omitzero"`
	// OpenURLInNewTab is whether the link opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// Sort is the item's place in its group, lowest first. Items without one follow, in the panel's
	// order.
	Sort *int64 `json:"sort,omitzero"`
	// URL is where the link leads.
	URL string `json:"url"`
}

// NotificationsPosition is where the toasts show: on the top or the bottom edge of the page, at its
// start, its center or its end, which follow the writing direction.
type NotificationsPosition string

// The values of NotificationsPosition.
const (
	// The top edge, at its start.
	NotificationsPositionTopStart NotificationsPosition = "top-start"
	// The top edge, in its center.
	NotificationsPositionTopCenter NotificationsPosition = "top-center"
	// The top edge, at its end.
	NotificationsPositionTopEnd NotificationsPosition = "top-end"
	// The bottom edge, at its start.
	NotificationsPositionBottomStart NotificationsPosition = "bottom-start"
	// The bottom edge, in its center.
	NotificationsPositionBottomCenter NotificationsPosition = "bottom-center"
	// The bottom edge, at its end.
	NotificationsPositionBottomEnd NotificationsPosition = "bottom-end"
)

// Panel is the panel shared with every page.
type Panel struct {
	// AssetModules is the host's and the plugins' ES modules, which the renderer loads with the pages
	// that need them.
	AssetModules []AssetModule `json:"assetModules,omitzero"`
	// Assistant is the panel's assistant, for a user who may open it while a provider serves it.
	Assistant *AssistantPanel `json:"assistant,omitzero"`
	// BrandLogo is the logo shown instead of the brand name, whose text alternative is the brand name.
	BrandLogo *string `json:"brandLogo,omitzero"`
	// BrandLogoCollapsed is the logo that the sidebar shows collapsed to its icons, such as a square
	// mark.
	BrandLogoCollapsed *string `json:"brandLogoCollapsed,omitzero"`
	// BrandLogoHeight is the logo's height, a CSS length such as `2rem`.
	BrandLogoHeight *string `json:"brandLogoHeight,omitzero"`
	// BrandName is the panel's name, which the sidebar and the page titles show.
	BrandName string `json:"brandName"`
	// Broadcasting is how the browser connects to the panel's broadcasts, when the panel broadcasts
	// its writes over Reverb: the lists then refresh as their records change, and the user's
	// notifications reach each panel they have open.
	Broadcasting *Broadcasting `json:"broadcasting,omitzero"`
	// CatalogURL is the URL of the ES module whose default export is the `Catalog` of the page's
	// `locale`, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`: Halogen's `en` messages under the
	// host's translations. The renderer loads it before it renders the page. The URL changes with the
	// messages, and the module never does.
	CatalogURL string `json:"catalogUrl"`
	// CreatableResources is the resources whose records the user may create, in the panel's order,
	// which the command palette offers Create for. The browser keeps them from page to page as it keeps
	// the sidebar.
	CreatableResources []CreatableResource `json:"creatableResources,omitzero"`
	// DarkModeBrandLogo is the logo shown in dark mode instead of `brandLogo`.
	DarkModeBrandLogo *string `json:"darkModeBrandLogo,omitzero"`
	// DatabaseNotifications is the users' notifications, when the panel keeps them: the bell in the
	// header shows the prop `unreadDatabaseNotificationsCount` and opens the drawer, which asks for
	// the optional infinite scroll prop `databaseNotifications`.
	DatabaseNotifications *DatabaseNotifications `json:"databaseNotifications,omitzero"`
	// Density is how much room the controls, rows and sections take: `comfortable` unless the panel
	// sets `compact`.
	Density Density `json:"density"`
	// Environment is the environment that the application runs in, when the panel marks it: the
	// renderer draws its label as a badge and its color along the top of the window, on every page.
	Environment *EnvironmentIndicator `json:"environment,omitzero"`
	// ErrorNotifications is the panel's own wording of the toast of a request that failed outside a
	// page, by status, such as a save that the server refused with a `413` before the panel saw it.
	// The renderer words the statuses this leaves out.
	ErrorNotifications map[string]ErrorNotification `json:"errorNotifications,omitzero"`
	// FormattingLocale is the BCP 47 tag of the locale that the page writes its numbers, amounts of
	// money and dates in, and its number inputs read typed numbers in, such as `vi` or `en-GB`: the
	// page's `locale` unless the panel sets another, whatever the browser's.
	FormattingLocale string `json:"formattingLocale"`
	// GlobalSearch is the global search, when the panel searches its resources' records: the command
	// palette then searches them as the user types, from the top bar's search field or a key binding.
	GlobalSearch *GlobalSearch `json:"globalSearch,omitzero"`
	// HasNavigationBadges is whether an item has a badge, which the page then asks for as the optional
	// prop `navigationBadges`.
	HasNavigationBadges *bool `json:"hasNavigationBadges,omitzero"`
	// HasSavedViews is whether the panel keeps views of its lists, which the command palette then asks
	// `GET {panel}/saved-views` for as it opens. Absent for a guest.
	HasSavedViews *bool `json:"hasSavedViews,omitzero"`
	// HomeLabel is what the sidebar, the command palette and a link back to the home dashboard call
	// it, when it has a `title` or a `navigation_label` of its own. Absent for a guest, and for a
	// dashboard named by the catalog's `pages.dashboard.title`.
	HomeLabel *string `json:"homeLabel,omitzero"`
	// HomeURL is where the logo leads, and the panel's own path then sends the user, when it isn't the
	// panel's path: a panel without a home dashboard has no Dashboard item then. `null`, in a panel
	// that sets one, when the user has none.
	HomeURL Nullable[string] `json:"homeUrl,omitzero"`
	// IconNodes is the drawings of the icons in `icons`.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Icons is the icons that replace the panel's own, by the place they show in.
	Icons map[IconAlias]Icon `json:"icons,omitzero"`
	// IdleTimeout is after how many seconds without an activity the panel logs a member out. The
	// renderer warns them a minute before. Absent on a panel without a limit.
	IdleTimeout *int64 `json:"idleTimeout,omitzero"`
	// Locale is the BCP 47 tag of the locale whose messages the page shows, such as `en` or `pt-BR`.
	Locale string `json:"locale"`
	// Locales is the BCP 47 tags of the locales that the user menu's language switcher offers, in the
	// panel's order, each named in its own language. A panel with one locale offers none.
	Locales []string `json:"locales,omitzero"`
	// LoginField is the user attribute that the login form asks for, such as `email`.
	LoginField string `json:"loginField"`
	// LoginSecondsLeft is the seconds until the panel ends the member's login, whatever they do. The
	// renderer warns them a minute before. Absent on a panel without such a limit.
	LoginSecondsLeft *int64 `json:"loginSecondsLeft,omitzero"`
	// LoginURL is where a guest logs in, which the error page links to. Only a guest receives it.
	LoginURL *string `json:"loginUrl,omitzero"`
	// MaxContentWidth is how wide the pages' content is at most, unless a resource or a page sets its
	// own, or the renderer's width, `7xl`.
	MaxContentWidth Width `json:"maxContentWidth,omitzero"`
	// Navigation is the sidebar: the links to the resources the current user can view, in groups. The
	// browser keeps it from page to page, so a visit from a page that has it leaves it out. A visit
	// from a page of the panel, which keeps it, leaves it out.
	Navigation []NavigationGroup `json:"navigation,omitzero"`
	// NotificationsPosition is where the toasts show, the bottom end of the page unless set.
	NotificationsPosition NotificationsPosition `json:"notificationsPosition,omitzero"`
	// PasswordConfirmationURL is where a member confirms it's them, which the dialog over an action
	// that requires it asks. The panel's own URL, since Path may be the current tenant's. Left out on
	// a page of a host that doesn't answer it, whose runs lead to the confirm page.
	PasswordConfirmationURL *string `json:"passwordConfirmationUrl,omitzero"`
	// Path is the URL path that the page's panel routes answer under, which the renderer builds the
	// URLs of the resources, the uploads and the user's menu on: the panel's, such as `/admin`, or in
	// a panel with tenants, the current tenant's, such as `/admin/forge`.
	Path string `json:"path"`
	// RenderHooks is the components of the asset modules that render in the layout's [RenderHook]s, in
	// order.
	RenderHooks []RenderHookComponent `json:"renderHooks,omitzero"`
	// ReportsActivity is whether the renderer tells the server that the member is active, with
	// `POST {path}/idle` at most once a minute: a panel of the application has an `idleTimeout`, this
	// one or another that the same login opens.
	ReportsActivity *bool `json:"reportsActivity,omitzero"`
	// Sidebar is how the sidebar collapses, and whether it is collapsed.
	Sidebar Sidebar `json:"sidebar"`
	// SimplePageMaxContentWidth is how wide the login pages' content is at most, or the renderer's
	// width, `sm`.
	SimplePageMaxContentWidth Width `json:"simplePageMaxContentWidth,omitzero"`
	// SubNavigationPosition is where a record's or a cluster's sub-navigation shows, at the start of
	// the page's content unless set.
	SubNavigationPosition SubNavigationPosition `json:"subNavigationPosition,omitzero"`
	// Tenant is the tenant whose records the page shows, in a panel with tenants, which keys what the
	// browser keeps per user and heads the sidebar's tenant menu. `null`, in a panel with tenants, on
	// a page that shows a guest or a user of none.
	Tenant Nullable[PanelTenant] `json:"tenant,omitzero"`
	// Timezone is the IANA name of the time zone that the page shows dates in and its pickers read
	// them in, such as `Asia/Ho_Chi_Minh`, whatever the browser's.
	Timezone string `json:"timezone"`
	// TopNavigation is whether the navigation shows in the topbar, each group as a menu of its items,
	// rather than in the sidebar, which then opens over the page only below its breakpoint.
	TopNavigation *bool `json:"topNavigation,omitzero"`
	// UserMenu is the user menu of a logged-in member, or none when the panel has none.
	UserMenu *UserMenu `json:"userMenu,omitzero"`
	// WithoutBreadcrumbs is whether the pages leave out their breadcrumbs.
	WithoutBreadcrumbs *bool `json:"withoutBreadcrumbs,omitzero"`
	// WithoutErrorNotifications is whether a request that failed outside a page shows Inertia's error
	// dialog rather than a toast.
	WithoutErrorNotifications *bool `json:"withoutErrorNotifications,omitzero"`
	// WithoutNavigation is whether the panel shows no navigation, in neither the sidebar nor the
	// topbar, so that its pages take the whole width under the topbar.
	WithoutNavigation *bool `json:"withoutNavigation,omitzero"`
	// WithoutRevealablePasswords is whether the password inputs of the panel's own forms leave out the
	// button that shows what the user typed.
	WithoutRevealablePasswords *bool `json:"withoutRevealablePasswords,omitzero"`
	// WithoutThemeSwitcher is whether the user menu leaves out the theme choice, so that every page
	// has the default theme.
	WithoutThemeSwitcher *bool `json:"withoutThemeSwitcher,omitzero"`
	// WithoutTopbar is whether the pages leave out the topbar, whose breadcrumbs then head the page's
	// content.
	WithoutTopbar *bool `json:"withoutTopbar,omitzero"`
	// WithoutUnsavedChangesAlerts is whether leaving a form with unsaved changes asks nothing first.
	WithoutUnsavedChangesAlerts *bool `json:"withoutUnsavedChangesAlerts,omitzero"`
}

// PanelTenant is the current tenant of a panel with tenants, such as the publication whose posts
// the page lists.
type PanelTenant struct {
	// AvatarURL is the tenant's avatar, or none for its initials.
	AvatarURL *string `json:"avatarUrl,omitzero"`
	// Label is the line above the name, such as "Current publication".
	Label *string `json:"label,omitzero"`
	// Menu is the tenant menu, at the top of the sidebar, or none in a panel without one.
	Menu *TenantMenu `json:"menu,omitzero"`
	// Name is the tenant's name, such as "The Forge".
	Name string `json:"name"`
	// URL is the tenant's home in the panel, which tells it apart from the user's other tenants.
	URL string `json:"url"`
}

// PanelUser is the signed-in user that every page shares as `auth.user`. It carries only what the
// panel shows, never the whole model, since page props live on in the browser's history.
type PanelUser struct {
	// AvatarURL is the URL of the user's avatar, when they have one.
	AvatarURL *string `json:"avatarUrl"`
	// Email is the user's email address, when they have one.
	Email *string `json:"email"`
	// ID is the ID that the session stores.
	ID RecordKey `json:"id"`
	// Name is the user's name.
	Name string `json:"name"`
}

// QueuedRun is a queued action, an import or an export that the user started, as every page follows
// it until it ends.
type QueuedRun struct {
	// CancelURL is the URL that cancels it, with a `DELETE`. Absent once it ended or was cancelled, and
	// for an export.
	CancelURL *string `json:"cancelUrl,omitzero"`
	// ID is the run's ID, the same from its start to its end.
	ID string `json:"id"`
	// IsCancelled is whether the user cancelled it. The job that runs still finishes before the run
	// ends.
	IsCancelled bool `json:"isCancelled"`
	// IsWaiting is whether the queue has started none of its jobs yet.
	IsWaiting bool `json:"isWaiting"`
	// Label is the action's label, such as "Unsubscribe", or the transfer's, such as "Import
	// Subscribers".
	Label string `json:"label"`
	// Notification is how it went, as the user's database notification says it. Absent while the run
	// goes on.
	Notification *Notification `json:"notification,omitzero"`
	// Progress is how much of it has run, from 0 to 100. Absent while it waits, and where it has no
	// parts to count, such as an action on no record.
	Progress *int `json:"progress,omitzero"`
	// Records is how many records or rows it runs on: 0 for an action on no
	// record, whose title is its label alone.
	Records int64 `json:"records"`
	// WorkerCommand is the command of a worker that takes it. In debug mode alone, while it waits.
	WorkerCommand string `json:"workerCommand,omitzero"`
}

// RenderHook is a place in the panel's layout where a component of an asset module renders, as
// Filament's `PanelsRenderHook` names them.
type RenderHook string

// The values of RenderHook.
const (
	// In the document's `<head>`, which takes the `<meta>`, `<link>` and `<title>` that the component
	// renders, on every page.
	RenderHookHeadEnd RenderHook = "headEnd"
	// The end of the document's body, on every page, such as a support chat.
	RenderHookBodyEnd RenderHook = "bodyEnd"
	// Above the login form.
	RenderHookLoginFormBefore RenderHook = "loginFormBefore"
	// Below the login form, such as a link to single sign-on.
	RenderHookLoginFormAfter RenderHook = "loginFormAfter"
	// Above the form that asks for the email address whose password to reset.
	RenderHookRequestPasswordResetFormBefore RenderHook = "requestPasswordResetFormBefore"
	// Below the form that asks for the email address whose password to reset.
	RenderHookRequestPasswordResetFormAfter RenderHook = "requestPasswordResetFormAfter"
	// Above the form that sets a new password.
	RenderHookResetPasswordFormBefore RenderHook = "resetPasswordFormBefore"
	// Below the form that sets a new password.
	RenderHookResetPasswordFormAfter RenderHook = "resetPasswordFormAfter"
	// The start of the sidebar's navigation.
	RenderHookSidebarNavStart RenderHook = "sidebarNavStart"
	// The end of the sidebar's navigation.
	RenderHookSidebarNavEnd RenderHook = "sidebarNavEnd"
	// Above the user menu, at the foot of the sidebar.
	RenderHookUserMenuBefore RenderHook = "userMenuBefore"
	// Below the user menu.
	RenderHookUserMenuAfter RenderHook = "userMenuAfter"
	// The start of the bar above each page, before its breadcrumbs.
	RenderHookTopbarStart RenderHook = "topbarStart"
	// The end of the bar above each page, after its search and its bell.
	RenderHookTopbarEnd RenderHook = "topbarEnd"
	// Before the tenant menu, at the top of the sidebar of a panel with tenants.
	RenderHookTenantMenuBefore RenderHook = "tenantMenuBefore"
	// After the tenant menu.
	RenderHookTenantMenuAfter RenderHook = "tenantMenuAfter"
	// Before the global search.
	RenderHookGlobalSearchBefore RenderHook = "globalSearchBefore"
	// After the global search.
	RenderHookGlobalSearchAfter RenderHook = "globalSearchAfter"
	// Above each page's heading.
	RenderHookContentBefore RenderHook = "contentBefore"
	// Below each page's content.
	RenderHookContentAfter RenderHook = "contentAfter"
	// Above the page's heading, inside its header, after the breadcrumbs.
	RenderHookPageHeaderHeadingBefore RenderHook = "pageHeaderHeadingBefore"
	// Below the page's heading and its description, such as a banner about the record.
	RenderHookPageHeaderHeadingAfter RenderHook = "pageHeaderHeadingAfter"
	// Before the actions of the page's header.
	RenderHookPageHeaderActionsBefore RenderHook = "pageHeaderActionsBefore"
	// After the actions of the page's header.
	RenderHookPageHeaderActionsAfter RenderHook = "pageHeaderActionsAfter"
	// Above the widgets at the top of a page.
	RenderHookPageHeaderWidgetsBefore RenderHook = "pageHeaderWidgetsBefore"
	// Below the widgets at the top of a page.
	RenderHookPageHeaderWidgetsAfter RenderHook = "pageHeaderWidgetsAfter"
	// Above the widgets at the foot of a page.
	RenderHookPageFooterWidgetsBefore RenderHook = "pageFooterWidgetsBefore"
	// Below the widgets at the foot of a page.
	RenderHookPageFooterWidgetsAfter RenderHook = "pageFooterWidgetsAfter"
	// Before the sub-navigation of a record's or a cluster's pages.
	RenderHookSubNavigationBefore RenderHook = "subNavigationBefore"
	// After the sub-navigation.
	RenderHookSubNavigationAfter RenderHook = "subNavigationAfter"
	// The start of a list's tabs.
	RenderHookListRecordsTabsStart RenderHook = "listRecordsTabsStart"
	// The end of a list's tabs.
	RenderHookListRecordsTabsEnd RenderHook = "listRecordsTabsEnd"
	// Above a list's table.
	RenderHookListRecordsTableBefore RenderHook = "listRecordsTableBefore"
	// Below a list's table.
	RenderHookListRecordsTableAfter RenderHook = "listRecordsTableAfter"
	// Above the relation managers of a record's page.
	RenderHookRelationManagerBefore RenderHook = "relationManagerBefore"
	// Below the relation managers.
	RenderHookRelationManagerAfter RenderHook = "relationManagerAfter"
	// The start of a table's toolbar, before its search.
	RenderHookTableToolbarStart RenderHook = "tableToolbarStart"
	// The end of a table's toolbar, after its Filters and View buttons.
	RenderHookTableToolbarEnd RenderHook = "tableToolbarEnd"
	// The end of a table's empty state, below its heading, its description and its actions, such as a
	// link to import records.
	RenderHookTableEmptyStateEnd RenderHook = "tableEmptyStateEnd"
	// Before each row's actions, once per row: the component receives the row's record's route key as
	// `recordKey` beside its props.
	RenderHookTableRecordActionsBefore RenderHook = "tableRecordActionsBefore"
	// After each row's actions, once per row, with the row's record's route key as `recordKey`.
	RenderHookTableRecordActionsAfter RenderHook = "tableRecordActionsAfter"
	// The start of the form of a resource's create or edit page or of a schema page, above its fields.
	RenderHookFormStart RenderHook = "formStart"
	// The end of the form, below its fields and above its buttons.
	RenderHookFormEnd RenderHook = "formEnd"
	// Above an action modal's content and form, below its heading.
	RenderHookActionModalContentBefore RenderHook = "actionModalContentBefore"
	// Below an action modal's form, above its buttons.
	RenderHookActionModalContentAfter RenderHook = "actionModalContentAfter"
	// The start of a table widget, above its heading and its table.
	RenderHookTableWidgetStart RenderHook = "tableWidgetStart"
	// The end of a table widget, below its table.
	RenderHookTableWidgetEnd RenderHook = "tableWidgetEnd"
	// Inside the user menu, above its items, as a group of the menu of its own.
	RenderHookUserMenuItemsBefore RenderHook = "userMenuItemsBefore"
	// Inside the user menu, below its items and above its appearance and language choices, as a group
	// of the menu of its own.
	RenderHookUserMenuItemsAfter RenderHook = "userMenuItemsAfter"
	// Inside the tenant menu, above its tenants.
	RenderHookTenantMenuItemsBefore RenderHook = "tenantMenuItemsBefore"
	// Inside the tenant menu, below its items and above the registration of a tenant.
	RenderHookTenantMenuItemsAfter RenderHook = "tenantMenuItemsAfter"
)

// IsAboveContent reports whether every page that has the place shows it above
// its content, so that the props which each visit computes for it come with
// the page.
func (h RenderHook) IsAboveContent() bool {
	switch h {
	case RenderHookContentBefore, RenderHookPageHeaderHeadingBefore, RenderHookPageHeaderHeadingAfter, RenderHookFormStart:
		return true
	}

	return false
}

// RenderHookComponent is a component that a [RenderHook] renders, by the name its asset module
// registers it under, and the pages it renders on.
type RenderHookComponent struct {
	// Component is the name that the asset module registers the component under.
	Component string `json:"component"`
	// Hook is where it renders.
	Hook RenderHook `json:"hook"`
	// Pages is the pages it renders on, or every page when empty.
	Pages []PageComponent `json:"pages,omitzero"`
	// Props is what the component receives as `props`: `null` for a component whose props each visit
	// computes, which `propsKey` names.
	Props jsontext.Value `json:"props"`
	// PropsKey is the key of the component's props when each visit computes them for the user on the
	// page: in the shared prop `pageHookProps` for a hook above the page's content, which are
	// `contentBefore`, `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`, and in
	// the optional shared prop `renderHookProps` for any other, which the page asks for once the
	// component shows.
	PropsKey *string `json:"propsKey,omitzero"`
	// Resources is the slugs of the resources on whose pages it renders, or every page's when empty.
	Resources []string `json:"resources,omitzero"`
}

// ScreenSize is one of Tailwind's breakpoints, a width of the window: the shell alone lays out by
// it, while what the pages hold follows the width of its own container (see `ContainerSize`).
type ScreenSize string

// The values of ScreenSize.
const (
	// `sm`, 40rem.
	ScreenSizeSM ScreenSize = "sm"
	// `md`, 48rem.
	ScreenSizeMD ScreenSize = "md"
	// `lg`, 64rem.
	ScreenSizeLG ScreenSize = "lg"
	// `xl`, 80rem.
	ScreenSizeXL ScreenSize = "xl"
)

// SharedProps is the props that every page of the panel shares.
type SharedProps struct {
	// Auth is the logged-in user.
	Auth Auth `json:"auth"`
	// DatabaseNotifications is the user's notifications, newest first, once the drawer asks for them:
	// the pages it has scrolled through.
	DatabaseNotifications Nullable[DatabaseNotificationPage] `json:"databaseNotifications,omitzero"`
	// IconNodes is the drawings of the icons that the page's own props name, such as a header action's.
	// What loads or is kept apart from the page carries its own: `resource`, the sidebar, the user menu,
	// the records, the widgets and the notifications.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// NavigationBadges is the badges of the sidebar's items, by URL, once they load after the page:
	// only a panel with badges has them.
	NavigationBadges Nullable[map[string]NavigationBadge] `json:"navigationBadges,omitzero"`
	// PageHookProps is the props of the render hooks' components above the page's content that each
	// visit computes for the user on the page, with its resource and its record, by their `propsKey`.
	// A component scoped to resources or pages has props on those alone.
	PageHookProps map[string]jsontext.Value `json:"pageHookProps,omitzero"`
	// Panel is the panel, with the sidebar and the user menu of a member.
	Panel Panel `json:"panel"`
	// QueuedRuns is the queued actions, imports and exports that the user started in this panel and
	// tenant and that go on, and those that ended within the last minute.
	QueuedRuns Nullable[[]QueuedRun] `json:"queuedRuns,omitzero"`
	// RenderHookProps is the props of the other render hooks' components that each visit computes for
	// the user on the page, by their `propsKey`, once a page that shows one of them asks for them. A
	// component scoped to resources has props on those resources' pages alone.
	RenderHookProps Nullable[map[string]jsontext.Value] `json:"renderHookProps,omitzero"`
	// Tenants is the user's other tenants, once the tenant menu asks for them as it opens, so that a
	// visit never reads the user's memberships: only a panel with a tenant switcher has them.
	Tenants Nullable[[]TenantItem] `json:"tenants,omitzero"`
	// UnreadDatabaseNotificationsCount is how many of the user's notifications are unread, which every
	// page of a panel that keeps them carries: `null` when the store failed to count them, which the
	// server reported, and which hides the bell.
	UnreadDatabaseNotificationsCount Nullable[int64] `json:"unreadDatabaseNotificationsCount,omitzero"`
}

// Sidebar is the panel's sidebar: how it collapses, its widths and breakpoint, and whether it is
// collapsed for this user.
type Sidebar struct {
	// Breakpoint is the breakpoint below which it opens over the page, or the renderer's, `lg`.
	Breakpoint ScreenSize `json:"breakpoint,omitzero"`
	// CollapsedWidth is its width collapsed to its icons, a CSS length, or the renderer's.
	CollapsedWidth *string `json:"collapsedWidth,omitzero"`
	// Collapsible is how it collapses, to its icons unless set.
	Collapsible SidebarCollapsible `json:"collapsible,omitzero"`
	// IsCollapsed is whether the user collapsed it, as the `sidebar_state` cookie keeps it across
	// their visits.
	IsCollapsed *bool `json:"isCollapsed,omitzero"`
	// Width is its width, a CSS length such as `18rem`, or the renderer's.
	Width *string `json:"width,omitzero"`
}

// SidebarCollapsible is how the sidebar collapses on a wide screen. On a narrow one, below its
// breakpoint, it opens over the page.
type SidebarCollapsible string

// The values of SidebarCollapsible.
const (
	// To a strip of its icons, with a menu for each group that has an icon.
	SidebarCollapsibleIcon SidebarCollapsible = "icon"
	// Out of the page entirely.
	SidebarCollapsibleOffcanvas SidebarCollapsible = "offcanvas"
	// Never.
	SidebarCollapsibleNone SidebarCollapsible = "none"
)

// SubNavigationItem is an item of a sub-navigation: one of a record's pages that the user may open,
// such as its View page, its edit page, a page of its own or a page of its related records, or one
// of a cluster's members that the user may open, a resource's list or a page.
type SubNavigationItem struct {
	// Icon is the icon before the item's text.
	Icon Icon `json:"icon,omitzero"`
	// IsActive is whether the page is the one that shows.
	IsActive *bool `json:"isActive,omitzero"`
	// Label is the item's text.
	Label string `json:"label"`
	// URL is the page's URL.
	URL string `json:"url"`
}

// SubNavigationPosition is where a sub-navigation shows beside its pages: a record's View and Edit
// pages, its relation pages and its custom pages, and the pages of a cluster's members.
type SubNavigationPosition string

// The values of SubNavigationPosition.
const (
	// At the start of the page's content, beside it.
	SubNavigationPositionStart SubNavigationPosition = "start"
	// At the end of the page's content, beside it.
	SubNavigationPositionEnd SubNavigationPosition = "end"
	// Above the page's content, as tabs.
	SubNavigationPositionTop SubNavigationPosition = "top"
)

// TenantItem is one of the user's tenants in the tenant menu, which leads to the page that the user
// is on, under that tenant.
type TenantItem struct {
	// AvatarURL is the tenant's avatar, or none for its initials.
	AvatarURL *string `json:"avatarUrl,omitzero"`
	// Name is the tenant's name.
	Name string `json:"name"`
	// URL is the page that the user is on, under this tenant, or the tenant's home where that page has
	// no counterpart, as for a record of the current tenant.
	URL string `json:"url"`
}

// TenantMenu is the tenant menu: the user's other tenants, which the optional shared prop `tenants`
// holds once the menu opens, then the host's items and the links to the tenant's profile, its
// billing and the registration of a new tenant, each when the panel has it.
type TenantMenu struct {
	// Billing is the link to the tenant's billing, in a panel with a billing provider.
	Billing *MenuItem `json:"billing,omitzero"`
	// IconNodes is the drawings of the items' icons.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Items is the host's items that the user may see: links, and actions that post to
	// `{tenant}/tenant-menu/actions/{name}`.
	Items []MenuItem `json:"items,omitzero"`
	// Profile is the link to the tenant's profile page, for a user who may edit the tenant.
	Profile *MenuItem `json:"profile,omitzero"`
	// Registration is the link to the page that registers a new tenant, for a user who may create one.
	Registration *MenuItem `json:"registration,omitzero"`
	// WithoutSwitcher is whether the menu leaves out the list of the user's tenants, so that it never
	// asks for `tenants`.
	WithoutSwitcher *bool `json:"withoutSwitcher,omitzero"`
}

// ThemeMode is the theme of the panel's pages, which the user menu's theme choice picks among.
type ThemeMode string

// The values of ThemeMode.
const (
	// Light.
	ThemeModeLight ThemeMode = "light"
	// Dark.
	ThemeModeDark ThemeMode = "dark"
	// The system's color scheme.
	ThemeModeSystem ThemeMode = "system"
)

// UserMenu is the user menu of the logged-in user: where it shows, and its items in groups, which
// its theme choice and logout follow.
type UserMenu struct {
	// Groups is the items that the user may see, in groups that dividers part.
	Groups [][]MenuItem `json:"groups,omitzero"`
	// IconNodes is the drawings of the items' icons.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Position is where the menu shows, at the end of the bar above the page unless set.
	Position UserMenuPosition `json:"position,omitzero"`
}

// UserMenuPosition is where the user menu shows.
type UserMenuPosition string

// The values of UserMenuPosition.
const (
	// At the foot of the sidebar.
	UserMenuPositionSidebar UserMenuPosition = "sidebar"
	// At the end of the bar above the page, as the user's avatar.
	UserMenuPositionTopbar UserMenuPosition = "topbar"
)
