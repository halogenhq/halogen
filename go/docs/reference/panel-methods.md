# Panel Methods

Look up every method of the panel and the page that explains it.

## Introduction

You configure a panel by calling methods on it. The smallest one names who may enter and the package that draws its pages:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team in, and React draws its pages.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

```

This page lists every method you may add. The first column of each table leads to the page that explains the method, with an example.

A method with a plural name, such as `Pages` or `Widgets`, takes as many items as you like, and you may call it more than once. A few set a whole list instead, such as `Locales`, so a second call replaces the first. A method with a singular name, such as `Stylesheet`, takes one item. Call it once for each.

## Creating the panel

These methods name the panel and choose where it answers:

| Option | Method | Does |
|---|---|---|
| [Create](../panels/index.md#choosing-who-may-open-the-panel) | `NewPanel` | Create a panel with the check that lets a user in. |
| [Name](../panels/index.md#multiple-panels) | `NewPanel` | Tell this panel from your others. |
| [Renderer](../customization/index.md#renderer-integration) | `Renderer` | Choose the package that draws the pages. |
| [Path](../panels/index.md#changing-the-address) | `Path` | Change the path. By default, it is `/` and the panel's ID, such as `/wholesale`. |
| [Domain](../production/deployment.md#giving-the-panel-its-own-domain) | `Domain` | Answer on one host only. |
| [No pages](../panels/index.md#serving-a-panel-without-pages) | `WithoutUI` | Serve only the API, the MCP server and the ready check. |
| [At the start](../panels/index.md#running-code-when-the-panel-starts) | `OnBoot` | Run your code when the panel starts. |
| [At the cleanup](../plugins/build-a-plugin.md#deleting-old-rows) | `OnPrune` | Delete old rows of your own. |

## Adding resources and pages

These methods decide what your team finds in the panel:

| Option | Method | Does |
|---|---|---|
| [Resources](../resources/index.md#registering-the-resource) | `Resources` | Add the lists of your records. |

| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `Resources` | Add a resource again with other settings. |
| [All resources](../resources/listing-records.md#extend-several-lists) | `ResourcesFunc` | Add a column or an action to every list. |
| [Pages](../panels/index.md#adding-pages-to-a-panel) | `Pages` | Add a page made of Halogen's components. |
| [Custom pages](../panels/custom-pages.md#custom-pages) | `CustomPages` | Add a page that your own component draws. |
| [Shared pages](../panels/index.md#sharing-a-page-between-panels) | `Pages`, `CustomPages` | Add a page with settings for this panel. |
| [Dashboards](../widgets/dashboards.md) | `Dashboards` | Add a page of figures and charts. |
| [Widgets](../widgets/dashboards.md#panel-widgets) | `Widgets` | Show a widget on the home dashboard. |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | `DashboardLayouts` | Let each user arrange the dashboards. |
| [First page](../panels/index.md#choosing-the-first-page) | `HomeURL`, `HomeURLFunc` | Open another page than the dashboard. |
| [Plugins](../plugins/index.md#install) | `Plugins` | Add what a plugin brings. |
| [Plugin settings](../plugins/index.md#changing-the-settings-of-a-plugin) | `Plugins` | Add a plugin with settings of your own. |
| [Actions](../actions/index.md#adding-an-action-to-the-user-menu) | `Actions` | Add an action that belongs to no page. |
| [Routes](../panels/index.md#adding-your-own-routes) | `Routes`, `AuthenticatedRoutes` | Add routes, for everyone or for users who are logged in. |

## Handling requests

These methods change how the panel handles a request:

| Option | Method | Does |
|---|---|---|
| [Middleware](../panels/index.md#middleware) | `Middleware` | Run your code around the panel's requests, except the ready check. |
| [After login](../panels/index.md#running-after-login) | `AuthMiddleware` | Run your code once the user is known. |
| [Errors](../panels/index.md#errors) | `ErrorNotification` | Change the message of a failed request. |
| [No error message](../panels/index.md#errors) | `WithoutErrorNotifications` | Show the whole error page instead. |
| [Session lock](../production/deployment.md#waiting-for-another-request) | `SessionLock`, `SessionLockWait` | Choose how long one request holds the session, and how long the next one waits. Both are 10 seconds by default. |
| [No session lock](../production/deployment.md#waiting-for-another-request) | `WithoutSessionLock` | Let requests of one session run at once. |
| [Server rendering](../production/performance.md#server-rendering) | `SSR` | Draw the first page on the server. |
| [Ready check](../production/health-checks.md#checking-a-server-before-it-gets-traffic) | `ReadinessRoute` | Answer `GET /admin/ready`, which says whether the server is ready. |

## Saving

These methods change what happens when your team saves:

```go title="admin/panel.go"
DatabaseTransactions().
ResourceCreatePageRedirect(halogen.RedirectPageIndex).
ResourceEditPageRedirect(halogen.RedirectPageIndex)
```

Here, each save goes back to the list, and a save that fails halfway leaves nothing behind.

| Option | Method | Does |
|---|---|---|
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | `DatabaseTransactions` | Undo a save when one of its hooks fails. |
| [After creating](../resources/creating-records.md#choosing-where-to-go-after-creation) | `ResourceCreatePageRedirect` | Choose the page that opens next. |
| [After saving](../resources/editing-records.md#choosing-where-to-go-after-saving) | `ResourceEditPageRedirect` | Choose the page that opens next. |
| [Unsaved changes](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) | `WithoutUnsavedChangesAlerts` | Leave a changed form without a question. |
| [Form defaults](../forms/fields.md#setting-panel-defaults) | `FormDefaults` | Change how every form looks. |

## Files

These methods choose where uploads and exports go, and how much a user may upload:

```go title="admin/panel.go"
MaxPendingUploadBytes(64 << 20).
FilesDisk("local").
ExportsRetention(48 * time.Hour)
```

In this panel, nobody can download an export or the file of an action after two days, where the default is a week. The [cleanup](commands.md#halogenprune) then deletes the file.

| Option | Method | Does |
|---|---|---|
| [Disk](../production/queues-and-files.md#files) | `FilesDisk` | Keep files on another disk. |
| [Public disk](../production/queues-and-files.md#files) | `AllowPublicFilesDisk` | Accept a disk whose files anyone can open. |
| [Upload limit](../production/queues-and-files.md#limiting-uploads) | `MaxPendingUploadBytes` | Limit the files a user uploads before saving. |
| [Exports](../production/queues-and-files.md#keeping-exports-longer) | `ExportsRetention` | Choose how long exports, import files and the files of actions stay. |
| [Excel imports](../resources/importing.md#reading-excel-workbooks) | `WorkbookImports` | Read Excel files as well as CSV. |

## Logging in

These methods change the login page and the pages around it:

| Option | Method | Does |
|---|---|---|
| [Login form](../users/login.md#changing-the-login-form) | `Login` | Use a login page of your own. |
| [No login page](../users/login.md#using-your-applications-login-page) | `WithoutLogin` | Send users to your application's login page. |
| [No password](../users/login.md#logging-in-without-a-password) | `WithoutPasswordLogin` | Leave out the password form. |
| [Username](../users/login.md#logging-in-with-a-username) | `LoginField` | Log in with something else than an email address. |
| [Failed logins](../users/login.md#limit-failed-logins) | `LoginRateLimit` | Limit the attempts. |
| [Least time](../users/login.md#make-every-attempt-take-as-long) | `Timebox` | Set how long a password login or a request for a reset link takes at least. The default is 500 ms. |
| [Idle logout](../users/login.md#idle-timeout) | `IdleTimeout` | Log out a user who does nothing for this long. There is no limit by default. |
| [Login lifetime](../users/login.md#login-lifetime) | `LoginLifetime` | End a login after this long, however busy the user is. There is no limit by default. |
| [Show password](../users/login.md#hiding-what-is-typed) | `WithoutRevealablePasswords` | Remove the button that shows a password. |
| [Password reset](../users/password-reset.md) | `PasswordReset` | Send a link to users who forgot theirs. A reset [ends their tokens and connected apps](../users/password-reset.md#access-tokens-and-connected-apps). |
| [Reset forms](../users/password-reset.md#changing-the-forms) | `PasswordResetPages` | Use forms of your own. |
| [Sign-up](../users/registration.md) | `Registration` | Let people create an account. |
| [Email check](../users/registration.md#email-verification) | `EmailVerification` | Ask users to confirm their address. |
| [Social login](../users/social-login.md) | `SocialLogin` | Log in with Google, GitHub and others. |
| [Passkeys](../users/multi-factor-authentication.md#sign-in-with-a-passkey) | `PasskeyLogin` | Log in without a password. |

## Accounts and permissions

These methods cover a user's own account and what they may do:

| Option | Method | Does |
|---|---|---|
| [Profile](../users/profile.md) | `Profile` | Let users change their name and password. |
| [Email change](../users/profile.md#email-change) | `EmailChangeVerification` | Confirm an address before it replaces the old one. |
| [Password check](../users/profile.md#changing-how-long-it-lasts) | `PasswordConfirmation` | Choose how long a confirmed password lasts. |
| [Delete account](../users/profile.md#delete-the-account) | `AccountDeletion`, `AccountDeletionFor` | Let users delete their account, or let a policy decide. |
| [Before deleting](../users/profile.md#cleaning-up-first) | `OnAccountDeletion` | Run your code before the account goes. |
| [Second factor](../users/multi-factor-authentication.md) | `MultiFactorAuthentication` | Ask for a code after the password. |
| [Your own factor](../users/multi-factor-authentication.md#adding-the-factor-to-your-panel) | `MultiFactorAuthenticationProvider` | Add another kind of second factor. |
| [Impersonation](../users/impersonation.md) | `Impersonation` | Let an admin act as a colleague. |
| [Guests](../users/authorization.md#guest-access) | `GuestAccess` | Open pages to people who haven't logged in. |
| [Before the policies](../users/authorization.md#answering-before-the-policies) | `AuthorizeFunc` | Answer a permission check yourself. |

## Security

These methods control what the browser may load and keep:

| Option | Method | Does |
|---|---|---|
| [Other addresses](../production/security.md#allowing-another-address) | `ContentSecurityPolicy` | Load images, scripts or styles from another host. |
| [Disks](../production/security.md#allowing-the-files-of-a-disk) | `ContentSecurityPolicyDisk` | Show the images, audio and video of a disk with an address of its own. |
| [Try it first](../production/security.md#trying-a-policy-first) | `ContentSecurityPolicyReportOnly` | Report what would be refused without refusing it. |
| [Reports](../production/security.md#seeing-what-was-refused) | `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | Send reports to a service, or to your own log. |
| [History](../production/security.md#protecting-the-browsers-history) | `WithoutHistoryEncryption` | Keep pages in the browser's history as plain text. |

## Tenants

These methods set up a panel where each user works in [one of several stores](../users/tenancy.md):

| Option | Method | Does |
|---|---|---|
| [Tenant](../users/tenancy.md#set-up) | `Tenant` | Choose the model that owns the records. |
| [Address](../users/tenancy.md#changing-the-address) | `TenantSlugAttribute`, `TenantRoutePrefix` | Choose what a store's address looks like. |
| [Domain](../users/tenant-domains-and-billing.md#domains) | `TenantDomain` | Give each store a host of its own. |
| [Middleware](../users/tenancy.md#running-code-on-each-request) | `TenantMiddleware` | Run your code once the store is known. |
| [Menu](../users/tenant-domains-and-billing.md#the-tenant-menu) | `TenantMenuItems` | Add links to the store's menu. |
| [Hide the others](../users/tenant-domains-and-billing.md#hiding-the-other-stores) | `WithoutTenantSwitcher`, `WithoutTenantMenu` | Remove the list of stores, or the whole menu. |
| [Store pages](../users/tenant-domains-and-billing.md#adding-both-pages-to-the-panel) | `TenantRegistration`, `TenantProfile` | Let users open a store and edit it. |
| [Billing](../users/tenant-domains-and-billing.md#adding-a-billing-page) | `TenantBillingProvider`, `TenantBillingRouteSlug` | Add a billing page and choose its address. |
| [Subscription](../users/tenant-domains-and-billing.md#closing-the-panel-until-a-store-pays) | `RequiresTenantSubscription` | Close the panel until a store pays. |

## Menu and layout

These methods arrange the menu and the parts around each page:

| Option | Method | Does |
|---|---|---|
| [Groups](../panels/navigation.md#declare-navigation-groups) | `NavigationGroups` | Order the groups of the menu. |
| [Links](../panels/navigation.md#adding-your-own-links) | `NavigationItems` | Add a link of your own. |
| [Whole menu](../panels/navigation.md#building-the-menu-for-each-user) | `NavigationFunc` | Build the menu for each user. |
| [Menu at the top](../panels/navigation.md#showing-the-menu-at-the-top) | `TopNavigation` | Move the menu above the page. |
| [No menu](../panels/navigation.md#hiding-the-menu) | `WithoutNavigation` | Hide the menu. |
| [No top bar](../panels/navigation.md#hiding-the-top-bar) | `WithoutTopbar` | Hide the bar above the page. |
| [No breadcrumbs](../panels/navigation.md#breadcrumbs) | `WithoutBreadcrumbs` | Hide the path above each title. |
| [Cluster menu](../panels/navigation.md#placing-the-clusters-menu) | `SubNavigationPosition` | Choose the side for the menu of a cluster. |
| [Sidebar](../panels/appearance.md#resizing-the-sidebar) | `Sidebar` | Change its width and how it folds. |
| [User menu](../panels/navigation.md#user-menu) | `UserMenuItems` | Add links under the user's name. |
| [Place of the user menu](../panels/navigation.md#moving-or-removing-the-menu) | `UserMenuPosition`, `WithoutUserMenu` | Move the user menu or remove it. |
| [Name and picture](../panels/navigation.md#changing-the-name-and-picture) | `UserNameFunc`, `UserAvatarFunc` | Choose what the user menu shows. |
| [Width](../panels/appearance.md#limiting-the-width-of-pages) | `MaxContentWidth`, `SimplePageMaxContentWidth` | Limit the width of pages, or of the login page. |

## Appearance

These methods give the panel your own look:

| Option | Method | Does |
|---|---|---|
| [Name](../panels/appearance.md#setting-the-name-and-logo) | `BrandName` | Change the name at the top. |
| [Logo](../panels/appearance.md#setting-the-name-and-logo) | `BrandLogo`, `BrandLogoHeight` | Show your logo in place of the name. |
| [Other logos](../panels/appearance.md#setting-the-name-and-logo) | `DarkModeBrandLogo`, `BrandLogoCollapsed` | Use another image in dark mode, or in a folded sidebar. |
| [Browser icons](../panels/appearance.md#setting-the-browser-and-home-screen-icons) | `Favicon`, `TouchIcon` | Choose the icon of the tab and the home screen. |
| [Installed app](../panels/appearance.md#installing-the-panel-as-an-app) | `Manifest`, `ThemeColor` | Let users install the panel. |
| [Colors](../panels/appearance.md#colors) | `Colors` | Change the main color and add others. |
| [Fonts](../panels/appearance.md#changing-the-fonts) | `Font`, `MonoFont`, `SerifFont` | Use other fonts. |
| [Spacing](../panels/appearance.md#changing-the-spacing) | `Density` | Fit more on the screen. |
| [First mode](../panels/appearance.md#light-and-dark-mode) | `DefaultThemeMode` | Start in light or dark mode. |
| [No choice](../panels/appearance.md#light-and-dark-mode) | `WithoutThemeSwitcher` | Take the choice of mode out of the user menu, for a panel in one mode. |
| [Environment](../panels/appearance.md#mark-the-environment) | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Show that this isn't production. |
| [Icons](../panels/appearance.md#changing-icons) | `Icons` | Replace the panel's own icons. |
| [Icon sets](../panels/appearance.md#icon-sets) | `IconSet` | Add drawings of your own. |
| [Stylesheet](../customization/themes.md#compiling-your-own-stylesheet) | `Theme` | Load a stylesheet that you compile. |
| [Theme](../customization/themes.md#installing-a-theme) | `ThemePreset` | Load a theme from a package. |

## Your own components

These methods load the code you write for the browser:

| Option | Method | Does |
|---|---|---|
| [JavaScript](../customization/custom-components.md#registering-the-component) | `AssetModules` | Load your components. |
| [CSS](../customization/custom-components.md#loading-a-stylesheet) | `Stylesheet` | Load a stylesheet after the panel's. |
| [Render hooks](../customization/render-hooks.md#adding-the-component-to-the-panel) | `RenderHooks` | Show a component in a place of the panel. |
| [Render hooks with data](../customization/render-hooks.md#loading-data-for-each-user) | `RenderHooks` | Give the component data for each user. |

## Search

These methods change the command palette and its [search](../resources/global-search.md):

| Option | Method | Does |
|---|---|---|
| [No search](../panels/command-palette.md#turning-off-the-search) | `WithoutGlobalSearch` | Turn the search off. |
| [Keys](../panels/command-palette.md#changing-the-keys) | `GlobalSearchKeyBindings` | Open the palette with other keys. |
| [Delay](../panels/command-palette.md#waiting-before-a-search) | `GlobalSearchDebounce` | Wait longer after the last key. |
| [Whole phrase](../panels/command-palette.md#choosing-what-is-found) | `WithoutSplitGlobalSearchTerms` | Look for the typed text as one phrase. |
| [Other sources](../panels/command-palette.md#searching-somewhere-else) | `GlobalSearchProviders` | Search something that isn't a resource. |

## Languages

These methods choose the words and the formats:

| Option | Method | Does |
|---|---|---|
| [Language](../panels/languages.md) | `Locale` | Choose the language of the panel. |
| [For each user](../panels/languages.md#deciding-the-language-yourself) | `LocaleFunc` | Decide the language in your code. |
| [Choice](../panels/languages.md#choosing) | `Locales`, `OnLocaleChanged` | Let users choose, and remember what they chose. |
| [Translations](../panels/languages.md#translations) | `Translations` | Add a language or change single messages. |
| [Notifications and emails](../panels/languages.md#notifications) | `PreferredLocaleFunc` | Write to each user in their language. |
| [Time zone](../panels/languages.md#time-zones) | `Timezone`, `TimezoneFunc` | Show times in another zone. |
| [Numbers](../panels/languages.md#write-numbers-in-the-readers-locale) | `FormattingLocale`, `FormattingLocaleFunc` | Write numbers the way another country does. |
| [Your content](../panels/languages.md#naming-the-languages-of-your-content) | `ContentLocale` | Name the languages your records are translated into. |
| [How it is stored](../forms/translatable-fields.md#write-a-driver) | `TranslationDriver` | Keep translations in a way of your own. |

## Notifications and live updates

These methods tell your team what happens:

| Option | Method | Does |
|---|---|---|
| [Toasts](../panels/notifications.md#moving-the-toasts) | `NotificationsPosition` | Show messages in another corner. |
| [Bell](../panels/notifications.md#database) | `DatabaseNotifications` | Keep notifications in an inbox, also after they are read. |
| [Count](../panels/notifications.md#refreshing-the-count) | `DatabaseNotificationsPollingInterval`, `WithoutDatabaseNotificationsPolling` | Choose how often the count is refreshed. |
| [Place of the bell](../panels/notifications.md#moving-the-bell) | `DatabaseNotificationsPosition` | Move the bell. |
| [Live updates](../panels/realtime.md#set-up) | `Broadcasting` | Update open pages when a record changes. |

## Working together

These methods let your team share views, write together and see who did what:

| Option | Method | Does |
|---|---|---|
| [Saved views](../tables/tabs-and-saved-views.md#setting-up-the-store) | `SavedViews` | Keep the filters and columns of a list. |
| [Activity log](../resources/activity-log.md#setting-up-the-log) | `ActivityLog` | Record each change. |
| [Activity page](../resources/activity-log.md#adding-the-activity-page) | `ActivityLogPage` | Show every change on one page. |
| [Activity export](../resources/activity-log.md#exporting-the-entries) | `ActivityLogExport` | Let people export that page. |
| [Old entries](../resources/activity-log.md#deleting-old-entries) | `ActivityLogRetention` | Delete entries after a time. |
| [Discussions](../panels/collaboration.md#set-up-discussions) | `Discussions` | Let your team comment on records. |
| [Emails](../panels/collaboration.md#sending-an-email-too) | `DiscussionMail` | Email those who are mentioned. |
| [Mutes](../panels/collaboration.md#mute) | `DiscussionMutes` | Let people mute a thread and turn the emails off. |
| [Shared drafts](../panels/collaboration.md#setting-it-up) | `CollaborationDrafts` | Let several people write in one field. |
| [Old drafts](../panels/collaboration.md#deleting-old-drafts) | `CollaborationDraftRetention` | Delete drafts after a time. |

## AI and API

These methods open the panel to [AI apps and scripts](../ai-and-api/index.md):

| Option | Method | Does |
|---|---|---|
| [Tokens](../ai-and-api/access-tokens.md#setting-up-the-table) | `AccessTokens` | Let users create access tokens. |
| [Connecting apps](../ai-and-api/oauth.md#setting-up-the-tables) | `OAuth` | Let users connect an app by logging in. |
| [Apps that register](../ai-and-api/oauth.md#accepting-apps-that-register-themselves) | `OAuth(server.DynamicClientRegistration())` | Accept an app that registers itself. |
| [MCP server](../ai-and-api/mcp-server.md) | `MCP` | Let AI apps read and change records. |
| [HTTP API](../ai-and-api/http-api.md) | `API` | Let scripts read and change records. |
| [Assistant](../ai-and-api/assistant.md#setting-up-the-assistant) | `Assistant` | Add a chat inside the panel. |
| [Conversations](../ai-and-api/assistant.md#creating-the-tables) | `Conversations` | Keep the assistant's conversations. |
| [Saved screens](../ai-and-api/assistant-screens.md#saving-screens) | `Screens` | Keep the screens it builds. |

## Reading a panel in your code

Your own code may ask the panel for what it holds. For example, a command may need the orders that one colleague can see. The `Records` method reads them with that user's permissions, as the panel's own list does:

```go title="reports/orders.go"
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// PendingOrders returns the keys of the pending orders that user may see.
func PendingOrders(ctx context.Context, panel *halogen.Panel[models.User], user *models.User) ([]string, error) {
	orders, err := panel.Records(ctx, user, "orders")
	if err != nil {
		return nil, err
	}
	page, err := orders.List(ctx, halogen.ListQuery{Tab: "pending"})
	if err != nil {
		return nil, err
	}
	keys := make([]string, len(page.Records))
	for i, order := range page.Records {
		keys[i] = order.Key
	}

	return keys, nil
}

```

This returns the first page of the pending orders. To read the next one, send a query that holds only a `Cursor`, with the page's `Next`.

The result also has these methods. Every call asks the policy, follows the form's rules and runs your hooks:

| Option | Method | Does |
|---|---|---|
| List | `List` | Read a page of records, with a search, a sort and filters. |
| Read | `Read` | Read one record by its key. |
| Save | `Create`, `Update` | Create or change a record. |
| Delete | `Delete` | Delete a record. |
| Run | `Run` | Run an action. |
| Try | `CheckCreate`, `CheckUpdate`, `CheckDelete`, `CheckRun` | Tell whether the call would work, without changing anything. |
| Describe | `Schema` | List the fields, filters and actions that this user has. |

### Looking up what a panel has

Other methods tell you what the panel holds. This example lists its resources, and leaves out the stock report when the plugin isn't there:

```go title="reports/reports.go"
import (
	"halogenhq.dev/halogen"

	"shop/admin/plugins"
	"shop/models"
)

// Reports names the reports that the shop can write: one for each resource,
// and the stock report.
func Reports(panel *halogen.Panel[models.User]) []string {
	var reports []string
	for _, resource := range panel.Info().Resources {
		reports = append(reports, resource.Slug)
	}
	if panel.HasPlugin[*plugins.StockAlerts]() {
		reports = append(reports, "low-stock")
	}

	return reports
}

```

To list what the panel checks and ask about one user, use `Abilities` and `Allows`. [Listing the names](../users/authorization.md#listing-the-names) shows both in use.

You may call these methods on the panel you created:

| Option | Method | Does |
|---|---|---|
| Records | `Records` | Read and write as one user. |
| Name | `ID` | Read the ID of the panel. |
| Description | `Info` | Read its address, languages, renderer, resources, plugins and tenant model. |
| Plugins | `PluginIDs`, `HasPlugin` | List the IDs of its plugins, or look for one by its type, as in `HasPlugin[*plugins.StockAlerts]()`. |
| [Tenants](../users/tenancy.md#working-outside-a-request) | `InTenant` | Work in one store outside a request. |
| [Permissions](../users/authorization.md#listing-the-names) | `Abilities`, `Allows` | List what the panel checks, and ask about one user. |
| [Check](../testing/index.md#starting-the-panel) | `Check` | Return the errors that would stop the panel from starting. |
| [Cleanup](../production/queues-and-files.md#schedule-halogenprune) | `Prune` | Delete old files and rows of this panel. |

The value that `Info` returns also has `HasTenancy`, and finds a resource by its slug with `HasResource` and a plugin by its ID with `HasPlugin`. To compare the panel with your database, run [`halogen:doctor`](commands.md#halogendoctor). Laravel calls the panel's `Register` method itself when your application starts.
