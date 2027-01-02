---
title: Panel Methods
description: Look up every method of the panel and the page that explains it.
---

## Introduction

You configure a panel by calling methods on it. The smallest one names who may enter and the package that draws its pages:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Smallest/AdminPanelProvider.php#panels/configuration/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

This page lists every method you may add. The first column of each table leads to the page that explains the method, with an example.

:::rust
Most methods that add something, such as `page` or `widget`, take one item. Call them once for each. Those with a plural name, such as `navigation_groups` or `locales`, take several at once in an array, as in `locales(["en", "vi"])`.
:::

:::go
A method with a plural name, such as `Pages` or `Widgets`, takes as many items as you like, and you may call it more than once. A few set a whole list instead, such as `Locales`, so a second call replaces the first. A method with a singular name, such as `Stylesheet`, takes one item. Call it once for each.
:::

:::php
A method with a plural name, such as `pages` or `widgets`, takes a list. You may call it more than once. A few set a whole list instead, such as `locales`, so a second call replaces the first. An empty cell means that Halogen for Laravel PHP has no such method.
:::

## Creating the panel

These methods name the panel and choose where it answers:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Create](../panels/index.md#choosing-who-may-open-the-panel) | `Panel::new` | `NewPanel` | `Panel::make`, `accessFor` | Create a panel with the check that lets a user in. |
| [Name](../panels/index.md#multiple-panels) | `id` | `NewPanel` | `Panel::make` | Tell this panel from your others. |
| [Renderer](../customization/index.md#renderer-integration) | `renderer` | `Renderer` | `renderer` | Choose the package that draws the pages. |
| [Path](../panels/index.md#changing-the-address) | `path` | `Path` | `path` | Change the path. :rust[The default is `/admin`, whatever the panel's ID, so give each panel its own.]:go[By default, it is `/` and the panel's ID, such as `/wholesale`.]:php[By default, it is `/` and the panel's ID, such as `/wholesale`.] |
| [Domain](../production/deployment.md#giving-the-panel-its-own-domain) | `domain` | `Domain` | `domain` | Answer on one host only. |
| [No pages](../panels/index.md#serving-a-panel-without-pages) | `without_ui` | `WithoutUI` | `withoutUi` | Serve only the API, the MCP server and the ready check. |
| [At the start](../panels/index.md#running-code-when-the-panel-starts) | `on_boot` | `OnBoot` | `onBoot` | Run your code when the panel starts. |
| [At the cleanup](../plugins/build-a-plugin.md#deleting-old-rows) | `on_prune` | `OnPrune` | `onPrune` | Delete old rows of your own. |

## Adding resources and pages

These methods decide what your team finds in the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Resources](../resources/index.md#registering-the-resource) | `resource` | `Resources` | `resources` | Add the lists of your records. |
| [Every class of a directory](../panels/index.md#adding-pages-to-a-panel) | | | `discover` | Add the resources, pages and dashboards that a directory holds. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `configured_resource` | `Resources` | `resources` | Add a resource again with other settings. |
| [All resources](../resources/listing-records.md#extend-several-lists) | `resources_with` | `ResourcesFunc` | `resourcesUsing` | Add a column or an action to every list. |
| [Pages](../panels/index.md#adding-pages-to-a-panel) | `page` | `Pages` | `pages` | Add a page made of Halogen's components. |
| [Custom pages](../panels/custom-pages.md#custom-pages) | `custom_page` | `CustomPages` | `pages` | Add a page that your own component draws. |
| [Shared pages](../panels/index.md#sharing-a-page-between-panels) | `page_with`, `custom_page_with` | `Pages`, `CustomPages` | `pages` | Add a page with settings for this panel. |
| [Dashboards](../widgets/dashboards.md) | `dashboard` | `Dashboards` | `pages` | Add a page of figures and charts. |
| [Widgets](../widgets/dashboards.md#panel-widgets) | `widget`, `widget_with` | `Widgets` | `widgets` | Show a widget on the home dashboard. |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | `dashboard_layouts` | `DashboardLayouts` | `dashboardLayouts` | Let each user arrange the dashboards. |
| [First page](../panels/index.md#choosing-the-first-page) | `home_url`, `home_url_with` | `HomeURL`, `HomeURLFunc` | `homeUrl`, `homeUrlUsing` | Open another page than the dashboard. |
| [Plugins](../plugins/index.md#install) | `plugin` | `Plugins` | `plugins` | Add what a plugin brings. |
| [Plugin settings](../plugins/index.md#changing-the-settings-of-a-plugin) | `plugin_with` | `Plugins` | `plugins` | Add a plugin with settings of your own. |
| [Actions](../actions/index.md#adding-an-action-to-the-user-menu) | `action` | `Actions` | `userMenuItems` | Add an action that belongs to no page. |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` | `routes`, `authenticatedRoutes` | Add routes, for everyone or for users who are logged in. |

## Handling requests

These methods change how the panel handles a request:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Middleware](../panels/index.md#middleware) | `middleware` | `Middleware` | `middleware` | Run your code around the panel's requests, except the ready check. |
| [After login](../panels/index.md#running-after-login) | `auth_middleware` | `AuthMiddleware` | `authMiddleware` | Run your code once the user is known. |
| [Errors](../panels/index.md#errors) | `error_notification` | `ErrorNotification` | `errorNotification` | Change the message of a failed request. |
| [No error message](../panels/index.md#errors) | `without_error_notifications` | `WithoutErrorNotifications` | `withoutErrorNotifications` | Show the whole error page instead. |
| [Session lock](../production/deployment.md#waiting-for-another-request) | `session_lock`, `session_lock_wait` | `SessionLock`, `SessionLockWait` | `sessionLock`, `sessionLockWait` | Choose how long one request holds the session, and how long the next one waits. Both are 10 seconds by default. |
| [No session lock](../production/deployment.md#waiting-for-another-request) | `without_session_lock` | `WithoutSessionLock` | `withoutSessionLock` | Let requests of one session run at once. |
| [Server rendering](../production/performance.md#server-rendering) | `ssr` | `SSR` | `ssr` | Draw the first page on the server. |
| [Ready check](../production/health-checks.md#checking-a-server-before-it-gets-traffic) | `readiness_route` | `ReadinessRoute` | `readinessRoute` | Answer `GET /admin/ready`, which says whether the server is ready. |

## Saving

These methods change what happens when your team saves:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Reference/Snippets.php#panels/configuration/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Here, each save goes back to the list, and a save that fails halfway leaves nothing behind.:php[ Every save runs in a transaction, so that needs no method.]

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | `database_transactions` | `DatabaseTransactions` | Always on | Undo a save when one of its hooks fails. |
| [After creating](../resources/creating-records.md#choosing-where-to-go-after-creation) | `resource_create_page_redirect` | `ResourceCreatePageRedirect` | `resourceCreatePageRedirect` | Choose the page that opens next. |
| [After saving](../resources/editing-records.md#choosing-where-to-go-after-saving) | `resource_edit_page_redirect` | `ResourceEditPageRedirect` | `resourceEditPageRedirect` | Choose the page that opens next. |
| [Unsaved changes](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) | `without_unsaved_changes_alerts` | `WithoutUnsavedChangesAlerts` | `withoutUnsavedChangesAlerts` | Leave a changed form without a question. |
| [Form defaults](../forms/fields.md#setting-panel-defaults) | `form_defaults` | `FormDefaults` | `formDefaults` | Change how every form looks. |

## Files

These methods choose where uploads and exports go, and how much a user may upload:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/files/panel.go#panels/configuration/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Reference/Snippets.php#panels/configuration/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

In this panel, nobody can download an export or the file of an action after two days, where the default is a week. The [cleanup](commands.md#halogenprune) then deletes the file.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Disk](../production/queues-and-files.md#files) | `files_disk` | `FilesDisk` | `filesDisk` | Keep files on another disk. |
| [Public disk](../production/queues-and-files.md#files) | `allow_public_files_disk` | `AllowPublicFilesDisk` | `allowPublicFilesDisk` | Accept a disk whose files anyone can open. |
| [Upload limit](../production/queues-and-files.md#limiting-uploads) | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | `maxPendingUploadBytes` | Limit the files a user uploads before saving. |
| [Exports](../production/queues-and-files.md#keeping-exports-longer) | `exports_retention` | `ExportsRetention` | `exportsRetention` | Choose how long exports, import files and the files of actions stay. |
| [Excel imports](../resources/importing.md#reading-excel-workbooks) | On by default | `WorkbookImports` | On by default | Read Excel files as well as CSV. |

## Logging in

These methods change the login page and the pages around it:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Login form](../users/login.md#changing-the-login-form) | `login` | `Login` | `login` | Use a login page of your own. |
| [No login page](../users/login.md#using-your-applications-login-page) | `without_login` | `WithoutLogin` | `withoutLogin` | Send users to your application's login page. |
| [Guard](../users/index.md#using-another-guard) | `guard` | `Guard` | `guard` | Log users in with a guard of your application's. |
| [No password](../users/login.md#logging-in-without-a-password) | `without_password_login` | `WithoutPasswordLogin` | `withoutPasswordLogin` | Leave out the password form. |
| [Username](../users/login.md#logging-in-with-a-username) | The user model | `LoginField` | `loginField` | Log in with something else than an email address. |
| [Failed logins](../users/login.md#limit-failed-logins) | `login_rate_limit` | `LoginRateLimit` | `loginRateLimit` | Limit the attempts. |
| [Least time](../users/login.md#make-every-attempt-take-as-long) | `timebox` | `Timebox` | `timebox` | Set how long a password login or a request for a reset link takes at least. The default is 500 ms. |
| [Idle logout](../users/login.md#idle-timeout) | `idle_timeout` | `IdleTimeout` | `idleTimeout` | Log out a user who does nothing for this long. There is no limit by default. |
| [Login lifetime](../users/login.md#login-lifetime) | `login_lifetime` | `LoginLifetime` | `loginLifetime` | End a login after this long, however busy the user is. There is no limit by default. |
| [Show password](../users/login.md#hiding-what-is-typed) | `without_revealable_passwords` | `WithoutRevealablePasswords` | `withoutRevealablePasswords` | Remove the button that shows a password. |
| [Password reset](../users/password-reset.md) | `password_reset` | `PasswordReset` | `passwordReset` | Send a link to users who forgot theirs. A reset [ends their tokens and connected apps](../users/password-reset.md#access-tokens-and-connected-apps). |
| [Reset forms](../users/password-reset.md#changing-the-forms) | `password_reset_pages` | `PasswordResetPages` | `passwordResetPages` | Use forms of your own. |
| [Sign-up](../users/registration.md) | `registration` | `Registration` | `registration` | Let people create an account. |
| [Email check](../users/registration.md#email-verification) | `email_verification` | `EmailVerification` | `emailVerification` | Ask users to confirm their address. |
| [Social login](../users/social-login.md) | `social_login` | `SocialLogin` | `socialLogin` | Log in with Google, GitHub and others. |
| [Passkeys](../users/multi-factor-authentication.md#sign-in-with-a-passkey) | `passkey_login` | `PasskeyLogin` | `passkeyLogin` | Log in without a password. |

## Accounts and permissions

These methods cover a user's own account and what they may do:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Profile](../users/profile.md) | `profile` | `Profile` | `profile` | Let users change their name and password. |
| [Email change](../users/profile.md#email-change) | `email_change_verification` | `EmailChangeVerification` | `emailChangeVerification` | Confirm an address before it replaces the old one. |
| [Password check](../users/profile.md#changing-how-long-it-lasts) | `password_confirmation` | `PasswordConfirmation` | `passwordConfirmation` | Choose how long a confirmed password lasts. |
| [Delete account](../users/profile.md#delete-the-account) | `account_deletion`, `account_deletion_for` | `AccountDeletion`, `AccountDeletionFor` | `accountDeletion`, `accountDeletionFor` | Let users delete their account, or let a policy decide. |
| [Before deleting](../users/profile.md#cleaning-up-first) | The user model | `OnAccountDeletion` | `onAccountDeletion` | Run your code before the account goes. |
| [Second factor](../users/multi-factor-authentication.md) | `multi_factor_authentication` | `MultiFactorAuthentication` | `multiFactorAuthentication` | Ask for a code after the password. |
| [Your own factor](../users/multi-factor-authentication.md#adding-the-factor-to-your-panel) | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` | `multiFactorAuthentication` | Add another kind of second factor. |
| [Impersonation](../users/impersonation.md) | `impersonation` | `Impersonation` | `impersonation` | Let an admin act as a colleague. |
| [Guests](../users/authorization.md#guest-access) | `guest_access` | `GuestAccess` | `guestAccess` | Open pages to people who haven't logged in. |
| [Before the policies](../users/authorization.md#answering-before-the-policies) | `authorize_with` | `AuthorizeFunc` | `authorizeUsing` | Answer a permission check yourself. |

## Security

These methods control what the browser may load and keep:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Other addresses](../production/security.md#allowing-another-address) | `content_security_policy` | `ContentSecurityPolicy` | `contentSecurityPolicy` | Load images, scripts or styles from another host. |
| [Disks](../production/security.md#allowing-the-files-of-a-disk) | `content_security_policy_disk` | `ContentSecurityPolicyDisk` | `contentSecurityPolicyDisk` | Show the images, audio and video of a disk with an address of its own. |
| [Try it first](../production/security.md#trying-a-policy-first) | `content_security_policy_report_only` | `ContentSecurityPolicyReportOnly` | `contentSecurityPolicyReportOnly` | Report what would be refused without refusing it. |
| [Reports](../production/security.md#seeing-what-was-refused) | `content_security_policy_report_to`, `content_security_policy_report_to_panel` | `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | `contentSecurityPolicyReportTo`, `contentSecurityPolicyReportToPanel` | Send reports to a service, or to your own log. |
| [History](../production/security.md#protecting-the-browsers-history) | `without_history_encryption` | `WithoutHistoryEncryption` | `withoutHistoryEncryption` | Keep pages in the browser's history as plain text. |

## Tenants

These methods set up a panel where each user works in [one of several stores](../users/tenancy.md):

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Tenant](../users/tenancy.md#set-up) | `tenant` | `Tenant` | `tenant` | Choose the model that owns the records. |
| [Address](../users/tenancy.md#changing-the-address) | `tenant_slug_attribute`, `tenant_route_prefix` | `TenantSlugAttribute`, `TenantRoutePrefix` | `tenant`, `tenantRoutePrefix` | Choose what a store's address looks like. |
| [Domain](../users/tenant-domains-and-billing.md#domains) | `tenant_domain` | `TenantDomain` | `tenantDomain` | Give each store a host of its own. |
| [Middleware](../users/tenancy.md#running-code-on-each-request) | `tenant_middleware` | `TenantMiddleware` | `tenantMiddleware` | Run your code once the store is known. |
| [Menu](../users/tenant-domains-and-billing.md#the-tenant-menu) | `tenant_menu_items` | `TenantMenuItems` | `tenantMenuItems` | Add links to the store's menu. |
| [Hide the others](../users/tenant-domains-and-billing.md#hiding-the-other-stores) | `without_tenant_switcher`, `without_tenant_menu` | `WithoutTenantSwitcher`, `WithoutTenantMenu` | `withoutTenantSwitcher`, `withoutTenantMenu` | Remove the list of stores, or the whole menu. |
| [Store pages](../users/tenant-domains-and-billing.md#adding-both-pages-to-the-panel) | `tenant_registration`, `tenant_profile` | `TenantRegistration`, `TenantProfile` | `tenantRegistration`, `tenantProfile` | Let users open a store and edit it. |
| [Billing](../users/tenant-domains-and-billing.md#adding-a-billing-page) | `tenant_billing_provider`, `tenant_billing_route_slug` | `TenantBillingProvider`, `TenantBillingRouteSlug` | `tenantBillingProvider`, `tenantBillingRouteSlug` | Add a billing page and choose its address. |
| [Subscription](../users/tenant-domains-and-billing.md#closing-the-panel-until-a-store-pays) | `requires_tenant_subscription` | `RequiresTenantSubscription` | `requiresTenantSubscription` | Close the panel until a store pays. |

## Menu and layout

These methods arrange the menu and the parts around each page:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Groups](../panels/navigation.md#declare-navigation-groups) | `navigation_groups`, `navigation_group` | `NavigationGroups` | `navigationGroups` | Order the groups of the menu. |
| [Links](../panels/navigation.md#adding-your-own-links) | `navigation_item` | `NavigationItems` | `navigationItems` | Add a link of your own. |
| [Whole menu](../panels/navigation.md#building-the-menu-for-each-user) | `navigation_with` | `NavigationFunc` | `navigationUsing` | Build the menu for each user. |
| [Menu at the top](../panels/navigation.md#showing-the-menu-at-the-top) | `top_navigation` | `TopNavigation` | `topNavigation` | Move the menu above the page. |
| [No menu](../panels/navigation.md#hiding-the-menu) | `without_navigation` | `WithoutNavigation` | `withoutNavigation` | Hide the menu. |
| [No top bar](../panels/navigation.md#hiding-the-top-bar) | `without_topbar` | `WithoutTopbar` | `withoutTopbar` | Hide the bar above the page. |
| [No breadcrumbs](../panels/navigation.md#breadcrumbs) | `without_breadcrumbs` | `WithoutBreadcrumbs` | `withoutBreadcrumbs` | Hide the path above each title. |
| [Cluster menu](../panels/navigation.md#placing-the-clusters-menu) | `sub_navigation_position` | `SubNavigationPosition` | `subNavigationPosition` | Choose the side for the menu of a cluster. |
| [Sidebar](../panels/appearance.md#resizing-the-sidebar) | `sidebar` | `Sidebar` | `sidebar` | Change its width and how it folds. |
| [User menu](../panels/navigation.md#user-menu) | `user_menu_items` | `UserMenuItems` | `userMenuItems` | Add links under the user's name. |
| [Place of the user menu](../panels/navigation.md#moving-or-removing-the-menu) | `user_menu_position`, `without_user_menu` | `UserMenuPosition`, `WithoutUserMenu` | `userMenuPosition` | Move the user menu or remove it. |
| [Name and picture](../panels/navigation.md#changing-the-name-and-picture) | `user_name_with`, `user_avatar_with` | `UserNameFunc`, `UserAvatarFunc` | `userNameUsing`, `userAvatarUsing` | Choose what the user menu shows. |
| [Width](../panels/appearance.md#limiting-the-width-of-pages) | `max_content_width`, `simple_page_max_content_width` | `MaxContentWidth`, `SimplePageMaxContentWidth` | `maxContentWidth`, `simplePageMaxContentWidth` | Limit the width of pages, or of the login page. |

## Appearance

These methods give the panel your own look:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Name](../panels/appearance.md#setting-the-name-and-logo) | `brand_name` | `BrandName` | `brandName` | Change the name at the top. |
| [Logo](../panels/appearance.md#setting-the-name-and-logo) | `brand_logo`, `brand_logo_height` | `BrandLogo`, `BrandLogoHeight` | `brandLogo`, `brandLogoHeight` | Show your logo in place of the name. |
| [Other logos](../panels/appearance.md#setting-the-name-and-logo) | `dark_mode_brand_logo`, `brand_logo_collapsed` | `DarkModeBrandLogo`, `BrandLogoCollapsed` | `darkModeBrandLogo`, `brandLogoCollapsed` | Use another image in dark mode, or in a folded sidebar. |
| [Browser icons](../panels/appearance.md#setting-the-browser-and-home-screen-icons) | `favicon`, `touch_icon` | `Favicon`, `TouchIcon` | `favicon`, `touchIcon` | Choose the icon of the tab and the home screen. |
| [Installed app](../panels/appearance.md#installing-the-panel-as-an-app) | `manifest`, `theme_color` | `Manifest`, `ThemeColor` | `manifest`, `themeColor` | Let users install the panel. |
| [Colors](../panels/appearance.md#colors) | `colors` | `Colors` | `colors` | Change the main color and add others. |
| [Fonts](../panels/appearance.md#changing-the-fonts) | `font`, `mono_font`, `serif_font` | `Font`, `MonoFont`, `SerifFont` | `font`, `monoFont`, `serifFont` | Use other fonts. |
| [Spacing](../panels/appearance.md#changing-the-spacing) | `density` | `Density` | `density` | Fit more on the screen. |
| [First mode](../panels/appearance.md#light-and-dark-mode) | `default_theme_mode` | `DefaultThemeMode` | `defaultThemeMode` | Start in light or dark mode. |
| [No choice](../panels/appearance.md#light-and-dark-mode) | `without_theme_switcher` | `WithoutThemeSwitcher` | `withoutThemeSwitcher` | Take the choice of mode out of the user menu, for a panel in one mode. |
| [Environment](../panels/appearance.md#mark-the-environment) | `environment_indicator`, `environment_indicator_with` | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | `environmentIndicator`, `environmentIndicatorUsing` | Show that this isn't production. |
| [Icons](../panels/appearance.md#changing-icons) | `icons` | `Icons` | `icon` | Replace the panel's own icons. |
| [Icon sets](../panels/appearance.md#icon-sets) | `icon_set` | `IconSet` | `iconSet` | Add drawings of your own. |
| [Stylesheet](../customization/themes.md#compiling-your-own-stylesheet) | `theme` | `Theme` | `theme` | Load a stylesheet that you compile. |
| [Theme](../customization/themes.md#installing-a-theme) | `theme_preset` | `ThemePreset` | `themePreset` | Load a theme from a package. |

## Your own components

These methods load the code you write for the browser:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [JavaScript](../customization/custom-components.md#registering-the-component) | `asset_module` | `AssetModules` | `assetModules` | Load your components. |
| [CSS](../customization/custom-components.md#loading-a-stylesheet) | `stylesheet` | `Stylesheet` | `stylesheet` | Load a stylesheet after the panel's. |
| [Render hooks](../customization/render-hooks.md#adding-the-component-to-the-panel) | `render_hook` | `RenderHooks` | `renderHooks` | Show a component in a place of the panel. |
| [Render hooks with data](../customization/render-hooks.md#loading-data-for-each-user) | `render_hook_with` | `RenderHooks` | `renderHooks` | Give the component data for each user. |

## Search

These methods change the command palette and its [search](../resources/global-search.md):

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [No search](../panels/command-palette.md#turning-off-the-search) | `without_global_search` | `WithoutGlobalSearch` | `withoutGlobalSearch` | Turn the search off. |
| [Keys](../panels/command-palette.md#changing-the-keys) | `global_search_key_bindings` | `GlobalSearchKeyBindings` | `globalSearchKeyBindings` | Open the palette with other keys. |
| [Delay](../panels/command-palette.md#waiting-before-a-search) | `global_search_debounce` | `GlobalSearchDebounce` | `globalSearchDebounce` | Wait longer after the last key. |
| [Whole phrase](../panels/command-palette.md#choosing-what-is-found) | `without_split_global_search_terms` | `WithoutSplitGlobalSearchTerms` | `withoutSplitGlobalSearchTerms` | Look for the typed text as one phrase. |
| [Other sources](../panels/command-palette.md#searching-somewhere-else) | `global_search_provider` | `GlobalSearchProviders` | `globalSearchProviders` | Search something that isn't a resource. |

## Languages

These methods choose the words and the formats:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Language](../panels/languages.md) | `locale` | `Locale` | `locale` | Choose the language of the panel. |
| [For each user](../panels/languages.md#deciding-the-language-yourself) | `locale_with` | `LocaleFunc` | `localeUsing` | Decide the language in your code. |
| [Choice](../panels/languages.md#choosing) | `locales`, `on_locale_changed` | `Locales`, `OnLocaleChanged` | `locales`, `onLocaleChanged` | Let users choose, and remember what they chose. |
| [Translations](../panels/languages.md#translations) | `translations` | `Translations` | `translations` | Add a language or change single messages. |
| [Notifications and emails](../panels/languages.md#notifications) | `preferred_locale_with` | `PreferredLocaleFunc` | The user model | Write to each user in their language. |
| [Time zone](../panels/languages.md#time-zones) | `timezone`, `timezone_with` | `Timezone`, `TimezoneFunc` | `timezone`, `timezoneUsing` | Show times in another zone. |
| [Numbers](../panels/languages.md#write-numbers-in-the-readers-locale) | `formatting_locale`, `formatting_locale_with` | `FormattingLocale`, `FormattingLocaleFunc` | `formattingLocale`, `formattingLocaleUsing` | Write numbers the way another country does. |
| [Your content](../panels/languages.md#naming-the-languages-of-your-content) | `content_locale` | `ContentLocale` | `contentLocale` | Name the languages your records are translated into. |
| [How it is stored](../forms/translatable-fields.md#write-a-driver) | `translation_driver` | `TranslationDriver` | `translationDriver` | Keep translations in a way of your own. |

## Notifications and live updates

These methods tell your team what happens:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Toasts](../panels/notifications.md#moving-the-toasts) | `notifications_position` | `NotificationsPosition` | `notificationsPosition` | Show messages in another corner. |
| [Bell](../panels/notifications.md#database) | `database_notifications` | `DatabaseNotifications` | `databaseNotifications` | Keep notifications in an inbox, also after they are read. |
| [Count](../panels/notifications.md#refreshing-the-count) | `database_notifications_polling_interval`, `without_database_notifications_polling` | `DatabaseNotificationsPollingInterval`, `WithoutDatabaseNotificationsPolling` | `databaseNotificationsPollingInterval`, `withoutDatabaseNotificationsPolling` | Choose how often the count is refreshed. |
| [Place of the bell](../panels/notifications.md#moving-the-bell) | `database_notifications_position` | `DatabaseNotificationsPosition` | `databaseNotificationsPosition` | Move the bell. |
| [Live updates](../panels/realtime.md#set-up) | `broadcasting` | `Broadcasting` | `broadcasting` | Update open pages when a record changes. |

## Working together

These methods let your team share views, write together and see who did what:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Saved views](../tables/tabs-and-saved-views.md#setting-up-the-store) | `saved_views` | `SavedViews` | `savedViews` | Keep the filters and columns of a list. |
| [Activity log](../resources/activity-log.md#setting-up-the-log) | `activity_log` | `ActivityLog` | `activityLog` | Record each change. |
| [Activity page](../resources/activity-log.md#adding-the-activity-page) | `activity_log_page` | `ActivityLogPage` | `activityLogPageFor` | Show every change on one page. |
| [Activity export](../resources/activity-log.md#exporting-the-entries) | `activity_log_export` | `ActivityLogExport` | `activityLogExportFor` | Let people export that page. |
| [Old entries](../resources/activity-log.md#deleting-old-entries) | `activity_log_retention` | `ActivityLogRetention` | `activityLogRetention` | Delete entries after a time. |
| [Discussions](../panels/collaboration.md#set-up-discussions) | `discussions` | `Discussions` | `discussions` | Let your team comment on records. |
| [Emails](../panels/collaboration.md#sending-an-email-too) | `discussion_mail` | `DiscussionMail` | `discussionMail` | Email those who are mentioned. |
| [Mutes](../panels/collaboration.md#mute) | `discussion_mutes` | `DiscussionMutes` | `discussionMutes` | Let people mute a thread and turn the emails off. |
| [Shared drafts](../panels/collaboration.md#setting-it-up) | `collaboration_drafts` | `CollaborationDrafts` | `collaborationDrafts` | Let several people write in one field. |
| [Old drafts](../panels/collaboration.md#deleting-old-drafts) | `collaboration_draft_retention` | `CollaborationDraftRetention` | `collaborationDraftRetention` | Delete drafts after a time. |

## AI and API

These methods open the panel to [AI apps and scripts](../ai-and-api/index.md):

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| [Tokens](../ai-and-api/access-tokens.md#setting-up-the-table) | `access_tokens` | `AccessTokens` | `accessTokens` | Let users create access tokens. |
| [Connecting apps](../ai-and-api/oauth.md#setting-up-the-tables) | `oauth` | `OAuth` | `oauth` | Let users connect an app by logging in. |
| [Apps that register](../ai-and-api/oauth.md#accepting-apps-that-register-themselves) | `dynamic_client_registration` | `OAuth(server.DynamicClientRegistration())` | `dynamicClientRegistration` | Accept an app that registers itself. |
| [MCP server](../ai-and-api/mcp-server.md) | `mcp` | `MCP` | `mcp` | Let AI apps read and change records. |
| [HTTP API](../ai-and-api/http-api.md) | `api` | `API` | `api` | Let scripts read and change records. |
| [Assistant](../ai-and-api/assistant.md#setting-up-the-assistant) | `assistant` | `Assistant` | `assistant` | Add a chat inside the panel. |
| [Conversations](../ai-and-api/assistant.md#creating-the-tables) | `conversations` | `Conversations` | `assistant` | Keep the assistant's conversations. |
| [Saved screens](../ai-and-api/assistant-screens.md#saving-screens) | `screens` | `Screens` | `screens` | Keep the screens it builds. |

## Reading a panel in your code

Your own code may ask the panel for what it holds. For example, a command may need the orders that one colleague can see. :rust[The `records` method reads them with that user's permissions, as the panel's own list does:]:go[The `Records` method reads them with that user's permissions, as the panel's own list does:]:php[The `UserRecords` class reads them with that user's permissions, as the panel's own list does:]

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/records]{meta='title="src/reports.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/orders.go#reference/panel-methods/records]{meta='title="reports/orders.go"'}

::include[../../php/examples/shop/docs/app/Reference/PendingOrders.php#reference/panel-methods/records]{meta='title="app/Reports/PendingOrders.php"'}

:::rust
This returns the first page of the pending orders. To read the next one, send a query that holds only a `cursor`, with the page's `next`.

The result also has these methods. Every call asks the policy, follows the form's rules and runs your hooks:

| Option | Method | Does |
|---|---|---|
| List | `list` | Read a page of records, with a search, a sort and filters. |
| Read | `read` | Read one record by its key. |
| Save | `create`, `update` | Create or change a record. |
| Delete | `delete` | Delete a record. |
| Run | `run` | Run an action. |
| Try | `check_create`, `check_update`, `check_delete`, `check_run` | Tell whether the call would work, without changing anything. |
| Describe | `schema` | List the fields, filters and actions that this user has. |
:::

:::go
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
:::

:::php
This returns the first page of the pending orders. To read the next one, call `list` with only a `cursor`, the page's `next`.

Name the panel with `panel` in a command, a job or a webhook. Inside a panel you may leave it out. If the panel has tenants, make the call [inside the tenant](../users/tenancy.md#working-outside-a-request). For a [nested resource](../resources/nested-resources.md), give the parent record as `parent`.

`UserRecords` also has these methods. Every call asks the policy, follows the form's rules and runs your hooks:

| Option | Method | Does |
|---|---|---|
| List | `list` | Read a page of records, with a search, a sort and filters. |
| Read | `read` | Read one record by its key. |
| Save | `create`, `update` | Create or change a record. |
| Delete | `delete` | Delete a record. |
| Run | `run` | Run an action. |
| Try | `checkCreate`, `checkUpdate`, `checkDelete`, `checkRun` | Tell whether the call would work, without changing anything. |

A method takes the record or its key. `run` takes the class of an action and the records to run it on, as in `run(MarkAsShipped::class, [$order])`:

- The `outcomes` of its result say what happened to each record, with a `reason` for one that the action left out.
- A [queued action](../actions/queued-actions.md) gives you the ID of its `batch` instead, which you may follow with `Bus::findBatch`.

When a call can't go ahead, it throws the exception that Laravel would answer the page with:

| Exception | Thrown when |
|---|---|
| `ModelNotFoundException` | The user can't reach the record. |
| `AuthorizationException` | The policy refuses. |
| `HttpException` with the status 403 | The action is hidden or disabled on the record. |
| `ValidationException` | A value breaks a rule of the form, or the user can't change that field. |
| `ConflictHttpException` | The record changed after you read it. |

To check for a change, pass the `version` that `read` gave you to `update`, `delete` or `run`. Without it, the call goes ahead whatever another user saved in between.

`UserRecords` doesn't upload files, and doesn't run an action that asks for a password, shows a value once or downloads a file outside the queue.
:::

### Looking up what a panel has

:rust[Other methods tell you what the panel holds. This example lists its resources, and leaves out the stock report when the plugin isn't there:]:go[Other methods tell you what the panel holds. This example lists its resources, and leaves out the stock report when the plugin isn't there:]:php[`CurrentPanel` tells your code [which panel is open](../panels/index.md#knowing-which-panel-is-open). For the rest, the panel hands a `PanelInfo` to the function that you [give to `onBoot`](../panels/index.md#running-code-when-the-panel-starts). A plugin gets the same object.]

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/lookup]{meta='title="src/reports.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/reports.go#reference/panel-methods/lookup]{meta='title="reports/reports.go"'}

:::rust
To list what the panel checks and ask about one user, use `abilities` and `allows`. [Listing the names](../users/authorization.md#listing-the-names) shows both in use.
:::

:::go
To list what the panel checks and ask about one user, use `Abilities` and `Allows`. [Listing the names](../users/authorization.md#listing-the-names) shows both in use.
:::

:::php
To list what the panel checks and ask about one user, use the `PanelAbilities` class. [Listing the names](../users/authorization.md#listing-the-names) shows it in use.
:::

:::rust
The panel comes from `halogen::panel::<User>().await?`, as in [knowing which panel is open](../panels/index.md#knowing-which-panel-is-open). It has these methods:

| Option | Method | Does |
|---|---|---|
| Records | `records` | Read and write as one user. |
| [Scope](../users/authorization.md#reuse-the-scope-in-your-own-code) | `scoped_query` | Start a query from the records of a model that a user reaches. |
| Address | `id`, `path`, `domain` | Tell which panel this is and where it answers. |
| Languages | `locale`, `locales` | Read the languages of the panel. |
| [Content languages](../forms/translatable-fields.md) | `content_locales` | Read the languages that its records are written in. |
| Renderer | `renderer` | Read the ID of the package that draws the pages. |
| Resources | `resources`, `has_resource` | List the resources, or look for one by its type, as in `has_resource::<OrderResource>()`. |
| Plugins | `plugin_ids`, `has_plugin` | List the plugins, or look for one by its type, as in `has_plugin::<StockAlerts>()`. |
| Guard | `has_guard` | Tell whether your application's [own guard](../users/index.md#using-another-guard) logs the users in. |
| Tenants | `has_tenancy`, `tenant_model` | Tell whether the panel has tenants, and of which model. |
| [Permissions](../users/authorization.md#listing-the-names) | `abilities`, `allows` | List what the panel checks, and ask about one user. |

To check that a panel starts, use `assert_panel_boots` [in a test](../testing/index.md#starting-the-panel).
:::

:::go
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
:::

:::php
`PanelInfo` has these properties:

| Property | Holds |
|---|---|
| `id` | The ID of the panel. |
| `path` | Its path, without slashes around it. |
| `domain` | The host it answers on, or `null` if it answers on every host. |
| `guard` | The guard its users log in with. |
| `tenant` | The model of its tenants, or `null`. |
| `resources` | The classes of its resources, with those of its plugins. |
| `pages` | The classes of its pages. |
| `locale` | The language it starts in. |
| `locales` | The languages it has texts for. |
| `contentLocales` | The names of the [languages that its records are written in](../forms/translatable-fields.md), by their tags. |

To check that a panel starts, use `assertPanelBoots` [in a test](../testing/index.md#starting-the-panel).
:::
