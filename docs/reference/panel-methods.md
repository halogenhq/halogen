---
title: Panel Methods
description: Look up every method of the panel and the page that explains it.
type: reference
related:
  - panels/index
  - reference/resource-methods
  - reference/configuration
  - reference/method-names
filament: Panel
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

## Introduction

You configure a panel by calling methods on it. The smallest one names who may enter and the package that draws its pages:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

This page lists every method you may add. The first column of each table leads to the page that explains the method, with an example.

:::rust
Most methods that add something, such as `page` or `widget`, take one item. Call them once for each. Those with a plural name, such as `navigation_groups` or `locales`, take several at once in an array, as in `locales(["en", "vi"])`.
:::

:::go
A method with a plural name, such as `Pages` or `Widgets`, takes as many items as you like, and you may call it more than once. A few set a whole list instead, such as `Locales`, so a second call replaces the first. A method with a singular name, such as `Stylesheet`, takes one item. Call it once for each.
:::

## Creating the panel

These methods name the panel and choose where it answers:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Create](../panels/index.md#choosing-who-may-open-the-panel) | `Panel::new` | `NewPanel` | Create a panel with the check that lets a user in. |
| [Name](../panels/index.md#multiple-panels) | `id` | `NewPanel` | Tell this panel from your others. |
| [Renderer](../customization/index.md#renderer-integration) | `renderer` | `Renderer` | Choose the package that draws the pages. |
| [Path](../panels/index.md#changing-the-address) | `path` | `Path` | Change the path. :rust[The default is `/admin`, whatever the panel's ID, so give each panel its own.]:go[By default, it is `/` and the panel's ID, such as `/wholesale`.] |
| [Domain](../production/deployment.md#giving-the-panel-its-own-domain) | `domain` | `Domain` | Answer on one host only. |
| [No pages](../panels/index.md#serving-a-panel-without-pages) | `without_ui` | `WithoutUI` | Serve only the API, the MCP server and the ready check. |
| [At the start](../panels/index.md#running-code-when-the-panel-starts) | `on_boot` | `OnBoot` | Run your code when the panel starts. |

## Adding resources and pages

These methods decide what your team finds in the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Resources](../resources/index.md#registering-the-resource) | `resource` | `Resources` | Add the lists of your records. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `configured_resource` | `Resources` | Add a resource again with other settings. |
| [All resources](../resources/listing-records.md#extend-several-lists) | `resources_with` | `ResourcesFunc` | Add a column or an action to every list. |
| [Pages](../panels/index.md#adding-pages-to-a-panel) | `page` | `Pages` | Add a page made of Halogen's components. |
| [Custom pages](../panels/custom-pages.md#custom-pages) | `custom_page` | `CustomPages` | Add a page that your own component draws. |
| [Shared pages](../panels/index.md#sharing-a-page-between-panels) | `page_with`, `custom_page_with` | `Pages`, `CustomPages` | Add a page with settings for this panel. |
| [Dashboards](../widgets/dashboards.md) | `dashboard` | `Dashboards` | Add a page of figures and charts. |
| [Widgets](../widgets/dashboards.md#panel-widgets) | `widget`, `widget_with` | `Widgets` | Show a widget on the home dashboard. |
| [First page](../panels/index.md#choosing-the-first-page) | `home_url`, `home_url_with` | `HomeURL`, `HomeURLFunc` | Open another page than the dashboard. |
| [Plugins](../plugins/index.md#install) | `plugin` | `Plugins` | Add what a plugin brings. |
| [Plugin settings](../plugins/index.md#changing-the-settings-of-a-plugin) | `plugin_with` | `Plugins` | Add a plugin with settings of your own. |
| [Actions](../actions/index.md#adding-an-action-to-the-user-menu) | `action` | `Actions` | Add an action that belongs to no page. |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` | Add routes, for everyone or for users who are logged in. |

## Handling requests

These methods change how the panel handles a request:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Middleware](../panels/index.md#middleware) | `middleware` | `Middleware` | Run your code around the panel's requests, except the ready check. |
| [After login](../panels/index.md#running-after-login) | `auth_middleware` | `AuthMiddleware` | Run your code once the user is known. |
| [Errors](../panels/index.md#errors) | `error_notification` | `ErrorNotification` | Change the message of a failed request. |
| [No error message](../panels/index.md#errors) | `without_error_notifications` | `WithoutErrorNotifications` | Show the whole error page instead. |
| [Session lock](../production/deployment.md#waiting-for-another-request) | `session_lock`, `session_lock_wait` | `SessionLock`, `SessionLockWait` | Choose how long one request holds the session, and how long the next one waits. Both are 10 seconds by default. |
| [No session lock](../production/deployment.md#waiting-for-another-request) | `without_session_lock` | `WithoutSessionLock` | Let requests of one session run at once. |
| [Server rendering](../production/performance.md#server-rendering) | `ssr` | `SSR` | Draw the first page on the server. |
| [Ready check](../production/health-checks.md#checking-a-server-before-it-gets-traffic) | `readiness_route` | `ReadinessRoute` | Answer `GET /admin/ready`, which says whether the server is ready. |

## Saving

These methods change what happens when your team saves:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

Here, each save goes back to the list, and a save that fails halfway leaves nothing behind.

| Option | Rust | Go | Does |
|---|---|---|---|
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | `database_transactions` | `DatabaseTransactions` | Undo a save when one of its hooks fails. |
| [After creating](../resources/creating-records.md#choosing-where-to-go-after-creation) | `resource_create_page_redirect` | `ResourceCreatePageRedirect` | Choose the page that opens next. |
| [After saving](../resources/editing-records.md#choosing-where-to-go-after-saving) | `resource_edit_page_redirect` | `ResourceEditPageRedirect` | Choose the page that opens next. |
| [Unsaved changes](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) | `without_unsaved_changes_alerts` | `WithoutUnsavedChangesAlerts` | Leave a changed form without a question. |
| [Form defaults](../forms/fields.md#setting-panel-defaults) | `form_defaults` | `FormDefaults` | Change how every form looks. |

## Files

These methods choose where uploads and exports go, and how much a user may upload:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/files/panel.go#panels/configuration/3]{meta='title="admin/panel.go"'}

In this panel, nobody can download an export after two days, where the default is a week. The [cleanup](commands.md#halogenprune) then deletes the file.

| Option | Rust | Go | Does |
|---|---|---|---|
| [Disk](../production/queues-and-files.md#files) | `files_disk` | `FilesDisk` | Keep files on another disk. |
| [Public disk](../production/queues-and-files.md#files) | `allow_public_files_disk` | `AllowPublicFilesDisk` | Accept a disk whose files anyone can open. |
| [Upload limit](../production/queues-and-files.md#limiting-uploads) | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | Limit the files a user uploads before saving. |
| [Exports](../production/queues-and-files.md#keeping-exports-longer) | `exports_retention` | `ExportsRetention` | Choose how long exports and import files stay. |
| [Excel imports](../resources/importing.md#reading-excel-workbooks) | On by default | `WorkbookImports` | Read Excel files as well as CSV. |

## Logging in

These methods change the login page and the pages around it:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Login form](../users/login.md#changing-the-login-form) | `login` | `Login` | Use a login page of your own. |
| [No login page](../users/login.md#using-your-applications-login-page) | `without_login` | `WithoutLogin` | Send users to your application's login page. |
| [Login address](../users/login.md#changing-the-address) | `login_route_slug` | `LoginRouteSlug` | Rename `/login`. |
| [Username](../users/login.md#logging-in-with-a-username) | The user model | `LoginField` | Log in with something else than an email address. |
| [Failed logins](../users/login.md#limit-failed-logins) | `login_rate_limit` | `LoginRateLimit` | Limit the attempts. |
| [Least time](../users/login.md#make-every-attempt-take-as-long) | `timebox` | `Timebox` | Set how long a password login or a request for a reset link takes at least. The default is 500 ms. |
| [Show password](../users/login.md#hiding-what-is-typed) | `without_revealable_passwords` | `WithoutRevealablePasswords` | Remove the button that shows a password. |
| [Password reset](../users/password-reset.md) | `password_reset` | `PasswordReset` | Send a link to users who forgot theirs. |
| [Reset forms](../users/password-reset.md#changing-the-forms) | `password_reset_pages` | `PasswordResetPages` | Use forms of your own. |
| [Reset addresses](../users/password-reset.md#changing-the-addresses) | `request_password_reset_route_slug`, `reset_password_route_slug` | `RequestPasswordResetRouteSlug`, `ResetPasswordRouteSlug` | Rename both pages. |
| [Sign-up](../users/registration.md) | `registration` | `Registration` | Let people create an account. |
| [Sign-up address](../users/registration.md#changing-the-address) | `registration_route_slug` | `RegistrationRouteSlug` | Rename `/register`. |
| [Email check](../users/registration.md#email-verification) | `email_verification` | `EmailVerification` | Ask users to confirm their address. |
| [Social login](../users/social-login.md) | `social_login` | `SocialLogin` | Log in with Google, GitHub and others. |
| [Passkeys](../users/multi-factor-authentication.md#sign-in-with-a-passkey) | `passkey_login` | `PasskeyLogin` | Log in without a password. |

## Accounts and permissions

These methods cover a user's own account and what they may do:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Profile](../users/profile.md) | `profile` | `Profile` | Let users change their name and password. |
| [Email change](../users/profile.md#email-change) | `email_change_verification` | `EmailChangeVerification` | Confirm an address before it replaces the old one. |
| [Password check](../users/profile.md#changing-how-long-it-lasts) | `password_confirmation` | `PasswordConfirmation` | Choose how long a confirmed password lasts. |
| [Delete account](../users/profile.md#delete-the-account) | `account_deletion`, `account_deletion_for` | `AccountDeletion`, `AccountDeletionFor` | Let users delete their account, or let a policy decide. |
| [Before deleting](../users/profile.md#cleaning-up-first) | The user model | `OnAccountDeletion` | Run your code before the account goes. |
| [Second factor](../users/multi-factor-authentication.md) | `multi_factor_authentication` | `MultiFactorAuthentication` | Ask for a code after the password. |
| [Your own factor](../users/multi-factor-authentication.md#adding-the-factor-to-your-panel) | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` | Add another kind of second factor. |
| [Impersonation](../users/impersonation.md) | `impersonation` | `Impersonation` | Let an admin act as a colleague. |
| [Guests](../users/authorization.md#guest-access) | `guest_access` | `GuestAccess` | Open pages to people who haven't logged in. |
| [Before the policies](../users/authorization.md#answering-before-the-policies) | `authorize_with` | `AuthorizeFunc` | Answer a permission check yourself. |

## Security

These methods control what the browser may load and keep:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Other addresses](../production/security.md#allowing-another-address) | `content_security_policy` | `ContentSecurityPolicy` | Load images, scripts or styles from another host. |
| [Try it first](../production/security.md#trying-a-policy-first) | `content_security_policy_report_only` | `ContentSecurityPolicyReportOnly` | Report what would be refused without refusing it. |
| [Reports](../production/security.md#seeing-what-was-refused) | `content_security_policy_report_to`, `content_security_policy_report_to_panel` | `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | Send reports to a service, or to your own log. |
| [History](../production/security.md#protecting-the-browsers-history) | `without_history_encryption` | `WithoutHistoryEncryption` | Keep pages in the browser's history as plain text. |

## Tenants

These methods set up a panel where each user works in [one of several stores](../users/tenancy.md):

| Option | Rust | Go | Does |
|---|---|---|---|
| [Tenant](../users/tenancy.md#set-up) | `tenant` | `Tenant` | Choose the model that owns the records. |
| [Address](../users/tenancy.md#changing-the-address) | `tenant_slug_attribute`, `tenant_route_prefix` | `TenantSlugAttribute`, `TenantRoutePrefix` | Choose what a store's address looks like. |
| [Domain](../users/tenant-domains-and-billing.md#domains) | `tenant_domain` | `TenantDomain` | Give each store a host of its own. |
| [Middleware](../users/tenancy.md#running-code-on-each-request) | `tenant_middleware` | `TenantMiddleware` | Run your code once the store is known. |
| [Menu](../users/tenant-domains-and-billing.md#the-tenant-menu) | `tenant_menu_items` | `TenantMenuItems` | Add links to the store's menu. |
| [Hide the others](../users/tenant-domains-and-billing.md#hiding-the-other-stores) | `without_tenant_switcher`, `without_tenant_menu` | `WithoutTenantSwitcher`, `WithoutTenantMenu` | Remove the list of stores, or the whole menu. |
| [Store pages](../users/tenant-domains-and-billing.md#adding-both-pages-to-the-panel) | `tenant_registration`, `tenant_profile` | `TenantRegistration`, `TenantProfile` | Let users open a store and edit it. |
| [Billing](../users/tenant-domains-and-billing.md#adding-a-billing-page) | `tenant_billing_provider`, `tenant_billing_route_slug` | `TenantBillingProvider`, `TenantBillingRouteSlug` | Add a billing page and choose its address. |
| [Subscription](../users/tenant-domains-and-billing.md#closing-the-panel-until-a-store-pays) | `requires_tenant_subscription` | `RequiresTenantSubscription` | Close the panel until a store pays. |

## Menu and layout

These methods arrange the menu and the parts around each page:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Groups](../panels/navigation.md#declare-navigation-groups) | `navigation_groups`, `navigation_group` | `NavigationGroups` | Order the groups of the menu. |
| [Links](../panels/navigation.md#adding-your-own-links) | `navigation_item` | `NavigationItems` | Add a link of your own. |
| [Whole menu](../panels/navigation.md#building-the-menu-for-each-user) | `navigation_with` | `NavigationFunc` | Build the menu for each user. |
| [Menu at the top](../panels/navigation.md#showing-the-menu-at-the-top) | `top_navigation` | `TopNavigation` | Move the menu above the page. |
| [No menu](../panels/navigation.md#hiding-the-menu) | `without_navigation` | `WithoutNavigation` | Hide the menu. |
| [No top bar](../panels/navigation.md#hiding-the-top-bar) | `without_topbar` | `WithoutTopbar` | Hide the bar above the page. |
| [No breadcrumbs](../panels/navigation.md#breadcrumbs) | `without_breadcrumbs` | `WithoutBreadcrumbs` | Hide the path above each title. |
| [Cluster menu](../panels/navigation.md#placing-the-clusters-menu) | `sub_navigation_position` | `SubNavigationPosition` | Choose the side for the menu of a cluster. |
| [Sidebar](../panels/appearance.md#resizing-the-sidebar) | `sidebar` | `Sidebar` | Change its width and how it folds. |
| [User menu](../panels/navigation.md#user-menu) | `user_menu_items` | `UserMenuItems` | Add links under the user's name. |
| [Place of the user menu](../panels/navigation.md#moving-or-removing-the-menu) | `user_menu_position`, `without_user_menu` | `UserMenuPosition`, `WithoutUserMenu` | Move the user menu or remove it. |
| [Name and picture](../panels/navigation.md#changing-the-name-and-picture) | `user_name_with`, `user_avatar_with` | `UserNameFunc`, `UserAvatarFunc` | Choose what the user menu shows. |
| [Width](../panels/appearance.md#limiting-the-width-of-pages) | `max_content_width`, `simple_page_max_content_width` | `MaxContentWidth`, `SimplePageMaxContentWidth` | Limit the width of pages, or of the login page. |

## Appearance

These methods give the panel your own look:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Name](../panels/appearance.md#setting-the-name-and-logo) | `brand_name` | `BrandName` | Change the name at the top. |
| [Logo](../panels/appearance.md#setting-the-name-and-logo) | `brand_logo`, `brand_logo_height` | `BrandLogo`, `BrandLogoHeight` | Show your logo in place of the name. |
| [Other logos](../panels/appearance.md#setting-the-name-and-logo) | `dark_mode_brand_logo`, `brand_logo_collapsed` | `DarkModeBrandLogo`, `BrandLogoCollapsed` | Use another image in dark mode, or in a folded sidebar. |
| [Browser icons](../panels/appearance.md#setting-the-browser-and-home-screen-icons) | `favicon`, `touch_icon` | `Favicon`, `TouchIcon` | Choose the icon of the tab and the home screen. |
| [Installed app](../panels/appearance.md#installing-the-panel-as-an-app) | `manifest`, `theme_color` | `Manifest`, `ThemeColor` | Let users install the panel. |
| [Colors](../panels/appearance.md#colors) | `colors` | `Colors` | Change the main color and add others. |
| [Fonts](../panels/appearance.md#changing-the-fonts) | `font`, `mono_font`, `serif_font` | `Font`, `MonoFont`, `SerifFont` | Use other fonts. |
| [Spacing](../panels/appearance.md#changing-the-spacing) | `density` | `Density` | Fit more on the screen. |
| [First mode](../panels/appearance.md#light-and-dark-mode) | `default_theme_mode` | `DefaultThemeMode` | Start in light or dark mode. |
| [One mode](../panels/appearance.md#light-and-dark-mode) | `without_dark_mode`, `force_dark_mode` | `WithoutDarkMode`, `ForceDarkMode` | Keep the panel light, or dark. |
| [No choice](../panels/appearance.md#light-and-dark-mode) | `without_theme_switcher` | `WithoutThemeSwitcher` | Hide the choice of mode from the user menu. |
| [Environment](../panels/appearance.md#mark-the-environment) | `environment_indicator`, `environment_indicator_with` | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Show that this isn't production. |
| [Icons](../panels/appearance.md#changing-icons) | `icons` | `Icons` | Replace the panel's own icons. |
| [Icon sets](../panels/appearance.md#icon-sets) | `icon_set` | `IconSet` | Add drawings of your own. |
| [Stylesheet](../customization/themes.md#compiling-your-own-stylesheet) | `theme` | `Theme` | Load a stylesheet that you compile. |
| [Theme](../customization/themes.md#installing-a-theme) | `theme_preset` | `ThemePreset` | Load a theme from a package. |

## Your own components

These methods load the code you write for the browser:

| Option | Rust | Go | Does |
|---|---|---|---|
| [JavaScript](../customization/custom-components.md#registering-the-component) | `asset_module` | `AssetModules` | Load your components. |
| [CSS](../customization/custom-components.md#loading-a-stylesheet) | `stylesheet` | `Stylesheet` | Load a stylesheet after the panel's. |
| [Render hooks](../customization/render-hooks.md#adding-the-component-to-the-panel) | `render_hook` | `RenderHooks` | Show a component in a place of the panel. |
| [Render hooks with data](../customization/render-hooks.md#loading-data-for-each-user) | `render_hook_with` | `RenderHooks` | Give the component data for each user. |

## Search

These methods change the command palette and its [search](../resources/global-search.md):

| Option | Rust | Go | Does |
|---|---|---|---|
| [No search](../panels/command-palette.md#turning-off-the-search) | `without_global_search` | `WithoutGlobalSearch` | Turn the search off. |
| [Keys](../panels/command-palette.md#changing-the-keys) | `global_search_key_bindings` | `GlobalSearchKeyBindings` | Open the palette with other keys. |
| [Delay](../panels/command-palette.md#waiting-before-a-search) | `global_search_debounce` | `GlobalSearchDebounce` | Wait longer after the last key. |
| [Whole phrase](../panels/command-palette.md#choosing-what-is-found) | `without_split_global_search_terms` | `WithoutSplitGlobalSearchTerms` | Look for the typed text as one phrase. |
| [Other sources](../panels/command-palette.md#searching-somewhere-else) | `global_search_provider` | `GlobalSearchProviders` | Search something that isn't a resource. |

## Languages

These methods choose the words and the formats:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Language](../panels/languages.md) | `locale` | `Locale` | Choose the language of the panel. |
| [For each user](../panels/languages.md#deciding-the-language-yourself) | `locale_with` | `LocaleFunc` | Decide the language in your code. |
| [Choice](../panels/languages.md#choosing) | `locales`, `on_locale_changed` | `Locales`, `OnLocaleChanged` | Let users choose, and remember what they chose. |
| [Translations](../panels/languages.md#translations) | `translations` | `Translations` | Add a language or change single messages. |
| [Your own texts](../panels/languages.md#label-your-own-fields-from-a-catalog) | `catalog` | `Catalog` | Translate your labels. |
| [Texts of a plugin](../panels/languages.md#translate-a-plugins-catalog) | `catalog_translations` | `CatalogTranslations` | Change what a plugin says. |
| [Notifications](../panels/languages.md#notifications) | `preferred_locale_with` | `PreferredLocaleFunc` | Write to each user in their language. |
| [Time zone](../panels/languages.md#time-zones) | `timezone`, `timezone_with` | `Timezone`, `TimezoneFunc` | Show times in another zone. |
| [Numbers](../panels/languages.md#write-numbers-in-the-readers-locale) | `formatting_locale`, `formatting_locale_with` | `FormattingLocale`, `FormattingLocaleFunc` | Write numbers the way another country does. |
| [Your content](../panels/languages.md#naming-the-languages-of-your-content) | `content_locale` | `ContentLocale` | Name the languages your records are translated into. |
| [How it is stored](../forms/translatable-fields.md#write-a-driver) | `translation_driver` | `TranslationDriver` | Keep translations in a way of your own. |

## Notifications and live updates

These methods tell your team what happens:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Toasts](../panels/notifications.md#moving-the-toasts) | `notifications_position` | `NotificationsPosition` | Show messages in another corner. |
| [Bell](../panels/notifications.md#database) | `database_notifications` | `DatabaseNotifications` | Keep notifications in an inbox, also after they are read. |
| [Count](../panels/notifications.md#refreshing-the-count) | `database_notifications_polling_interval`, `without_database_notifications_polling` | `DatabaseNotificationsPollingInterval`, `WithoutDatabaseNotificationsPolling` | Choose how often the count is refreshed. |
| [Place of the bell](../panels/notifications.md#moving-the-bell) | `database_notifications_position` | `DatabaseNotificationsPosition` | Move the bell. |
| [Live updates](../panels/realtime.md#set-up) | `broadcasting` | `Broadcasting` | Update open pages when a record changes. |

## Working together

These methods let your team share views, write together and see who did what:

| Option | Rust | Go | Does |
|---|---|---|---|
| [Saved views](../tables/tabs-and-saved-views.md#setting-up-the-store) | `saved_views` | `SavedViews` | Keep the filters and columns of a list. |
| [Activity log](../resources/activity-log.md#setting-up-the-log) | `activity_log` | `ActivityLog` | Record each change. |
| [Activity page](../resources/activity-log.md#adding-the-activity-page) | `activity_log_page` | `ActivityLogPage` | Show every change on one page. |
| [Old entries](../resources/activity-log.md#deleting-old-entries) | `activity_log_retention` | `ActivityLogRetention` | Delete entries after a time. |
| [Discussions](../panels/collaboration.md#set-up-discussions) | `discussions` | `Discussions` | Let your team comment on records. |
| [Emails](../panels/collaboration.md#sending-an-email-too) | `discussion_mail` | `DiscussionMail` | Email those who are mentioned. |
| [Shared drafts](../panels/collaboration.md#setting-it-up) | `collaboration_drafts` | `CollaborationDrafts` | Let several people write in one field. |
| [Old drafts](../panels/collaboration.md#deleting-old-drafts) | `collaboration_draft_retention` | `CollaborationDraftRetention` | Delete drafts after a time. |

## AI and API

These methods open the panel to [AI apps and scripts](../ai-and-api/index.md):

| Option | Rust | Go | Does |
|---|---|---|---|
| [Tokens](../ai-and-api/access-tokens.md#setting-up-the-table) | `access_tokens` | `AccessTokens` | Let users create access tokens. |
| [Connecting apps](../ai-and-api/oauth.md#setting-up-the-tables) | `oauth` | `OAuth` | Let users connect an app by logging in. |
| [Apps that register](../ai-and-api/oauth.md#accepting-apps-that-register-themselves) | `dynamic_client_registration` | `OAuth(server.DynamicClientRegistration())` | Accept an app that registers itself. |
| [MCP server](../ai-and-api/mcp-server.md) | `mcp` | `MCP` | Let AI apps read and change records. |
| [HTTP API](../ai-and-api/http-api.md) | `api` | `API` | Let scripts read and change records. |
| [Assistant](../ai-and-api/assistant.md#setting-up-the-assistant) | `assistant` | `Assistant` | Add a chat inside the panel. |
| [Conversations](../ai-and-api/assistant.md#creating-the-tables) | `conversations` | `Conversations` | Keep the assistant's conversations. |
| [Saved screens](../ai-and-api/assistant-screens.md#saving-screens) | `screens` | `Screens` | Keep the screens it builds. |

## Reading a panel in your code

Your own code may ask the panel for what it holds. For example, a command may need the orders that one colleague can see. The :rust[`records`]:go[`Records`] method reads them with that user's permissions, as the panel's own list does:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/records]{meta='title="src/reports.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/orders.go#reference/panel-methods/records]{meta='title="reports/orders.go"'}

This returns the first page of the pending orders. To read the next one, send a query that holds only a :rust[`cursor`, with the page's `next`]:go[`Cursor`, with the page's `Next`].

The result also has these methods. Every call asks the policy, follows the form's rules and runs your hooks:

| Option | Rust | Go | Does |
|---|---|---|---|
| List | `list` | `List` | Read a page of records, with a search, a sort and filters. |
| Read | `read` | `Read` | Read one record by its key. |
| Save | `create`, `update` | `Create`, `Update` | Create or change a record. |
| Delete | `delete` | `Delete` | Delete a record. |
| Run | `run` | `Run` | Run an action. |
| Try | `check_create`, `check_update`, `check_delete`, `check_run` | `CheckCreate`, `CheckUpdate`, `CheckDelete`, `CheckRun` | Tell whether the call would work, without changing anything. |
| Describe | `schema` | `Schema` | List the fields, filters and actions that this user has. |

### Looking up what a panel has

Other methods tell you what the panel holds. This example lists its resources, and leaves out the stock report when the plugin isn't there:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/lookup]{meta='title="src/reports.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/reports.go#reference/panel-methods/lookup]{meta='title="reports/reports.go"'}

To list what the panel checks and ask about one user, use :rust[`abilities` and `allows`]:go[`Abilities` and `Allows`]. [Listing the names](../users/authorization.md#listing-the-names) shows both in use.

:::rust
The panel comes from `halogen::panel::<User>().await?`, as in [knowing which panel is open](../panels/index.md#knowing-which-panel-is-open). It has these methods:

| Option | Rust | Go | Does |
|---|---|---|---|
| Records | `records` | `Records` | Read and write as one user. |
| Address | `id`, `path`, `domain` | `Info` | Tell which panel this is and where it answers. |
| Languages | `locale`, `locales` | `Info` | Read the languages of the panel. |
| Renderer | `renderer` | `Info` | Read the ID of the package that draws the pages. |
| Resources | `resources`, `has_resource` | `Info` | List the resources, or look for one by its type, as in `has_resource::<OrderResource>()`. |
| Plugins | `plugin_ids`, `has_plugin` | `PluginIDs`, `Info` | List the plugins, or look for one by its type, as in `has_plugin::<StockAlerts>()`. |
| Tenants | `has_tenancy`, `tenant_model` | `Info` | Tell whether the panel has tenants, and of which model. |
| [Permissions](../users/authorization.md#listing-the-names) | `abilities`, `allows` | `Abilities`, `Allows` | List what the panel checks, and ask about one user. |

To check that a panel starts, use `assert_panel_boots` [in a test](../testing/index.md#starting-the-panel).
:::

:::go
You may call these methods on the panel you created:

| Option | Rust | Go | Does |
|---|---|---|---|
| Records | `records` | `Records` | Read and write as one user. |
| Name | `id` | `ID` | Read the ID of the panel. |
| Description | `path`, `domain` and others | `Info` | Read its address, languages, renderer, resources, plugins and tenant model. |
| Plugins | `plugin_ids`, `has_plugin` | `PluginIDs`, `HasPlugin` | List the IDs of its plugins, or look for one by its type, as in `HasPlugin[*plugins.StockAlerts]()`. |
| [Tenants](../users/tenancy.md#working-outside-a-request) | A filter of your own | `InTenant` | Work in one store outside a request. |
| [Permissions](../users/authorization.md#listing-the-names) | `abilities`, `allows` | `Abilities`, `Allows` | List what the panel checks, and ask about one user. |
| [Check](../testing/index.md#starting-the-panel) | `assert_panel_boots` | `Check` | Return the errors that would stop the panel from starting. |
| [Cleanup](../production/queues-and-files.md#schedule-halogenprune) | `halogen:prune` | `Prune` | Delete old files and rows of this panel. |

The value that `Info` returns also has `HasTenancy`, and finds a resource by its slug with `HasResource` and a plugin by its ID with `HasPlugin`. To compare the panel with your database, run [`halogen:doctor`](commands.md#halogendoctor). Laravel calls the panel's `Register` method itself when your application starts.
:::
