---
title: "Panel configuration"
description: Look up panel registration, request, account, appearance and feature options with their defaults and task guides.
type: reference
related:
  - panels/middleware
  - panels/multiple-panels
  - users-and-access
  - testing/smoke-tests
prerequisites:
  - panels
filament: Panel configuration
---

Each [panel](index.md) registers one application area as a Laravel Go package. Its ID names the area and `*halogen.Panel[U]` identifies the user model `U`.

## Registration

Shop's minimum `Panel()` returns a `*halogen.Panel[models.User]`. It takes the admission ability from `policies.ViewPanel` and the renderer from `halogenhq.dev/halogen/react`.

::include[../../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

List the panel in `laravel.Options.Packages` in `bootstrap/app.go`. The tables give each setter's default before your builder changes it. A setter adds registrations unless its description says it replaces a value, and a setter of a length of time takes a `time.Duration`. See the [Panel API](https://pkg.go.dev/halogenhq.dev/halogen#Panel) for signatures.

## Identity and destinations

| Setter | Default | What you set |
|---|---|---|
| `NewPanel(id, access)` | Required | The ID, which names the path, the routes and the root view, and the [admission ability](../../users-and-access/index.md#panel-access). See [several panels](multiple-panels.md). |
| `Path`, `Domain` | `/<id>`, every host | Mount path and optional host |
| `Renderer` | None | Renderer required for browser pages |
| `AuthorizeFunc` | No hooks | [Answers to policy checks](../../users-and-access/policies.md) ahead of the policies |
| `Resources` | Empty | [Resources](../resources/index.md), in the navigation's order |
| `ResourcesFunc` | No functions | [Actions, columns and filters](../resources/list-page.md#add-actions-and-columns-to-every-resource) on every resource, at boot |
| `Pages` | Empty | [Schema pages](../pages/schema-pages.md), each a value configured for this panel |
| `CustomPages` | Empty | [Custom pages](../pages/custom-pages.md) |
| `Dashboards` | None | The [home dashboard](../../widgets/dashboards.md), at the empty slug, and the others |
| `Widgets` | None | Home dashboard widgets, after its own |
| `HomeURL`, `HomeURLFunc` | No override | Fixed or per-user home destination |
| `Profile` | None | [Account page](../../users-and-access/profile.md) |

Choose one owner for the panel root: a home dashboard conflicts with a home URL. The boot also rejects duplicate and reserved slugs. IDs and derived labels follow the contract's naming rule, and a resource's slug is pluralized from its model's name.

## Requests and writes

| Setter | Default | What you set |
|---|---|---|
| `Middleware`, `AuthMiddleware` | No additions | [Base and authenticated layers](middleware.md) |
| `Routes`, `AuthenticatedRoutes` | No additions | Guest and protected endpoints at the root |
| `OnBoot` | No functions | Work after the boot check and the plugins' boots; an error stops the start |
| `DatabaseTransactions` | Off | [Transactions for writes](../concepts/writes.md): each create, save and delete with its hooks and write events |
| `ResourceCreatePageRedirect`, `ResourceEditPageRedirect` | `halogen.RedirectPageEdit` for both | Destinations after creation and editing |
| `UnsavedChangesAlerts` | Off | Warn before leaving a changed form |
| `FormDefaults` | `halogen.NewFormDefaults()` | [Field defaults](../forms/field-basics.md) |
| `WithoutHistoryEncryption` | History encrypted | Allow plain browser history |
| `ContentSecurityPolicy` | The panel's own sources | [Sources to allow](../deployment/csp.md) in a directive, beside the calls before |
| `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | No reports | [Where browsers report violations](../deployment/csp.md#collect-violation-reports) |
| `ContentSecurityPolicyReportOnly` | Policy enforced | [Report violations without blocking them](../deployment/csp.md#roll-out-a-stricter-policy) |
| `SessionLock`, `SessionLockWait` | 10 seconds each | Hold and wait for the lock that runs [one write of a session at a time](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) |
| `WithoutSessionLock` | Lock on | Let a session's writes overlap |
| `SSR` | Off | [Render the pages on the server](../deployment/server-rendering.md), with a Node process beside the binary |
| `ReadinessRoute` | Off | `{path}/ready` with the doctor's checks, six requests a minute |
| `ErrorNotification` | Catalog wording | [Status-specific feedback](errors.md) |
| `WithoutErrorNotifications` | Error toasts on | Leave failures to your own code |

Set transactions and the destinations after a save together:

::include[../../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

A save that sends its record's version runs in a transaction whatever the panel sets, and so does a create or save that links records through a belongs-to-many field or writes file fields. An error or a rejected write rolls back when a transaction surrounds it. A side effect outside the database doesn't.

## Files

| Setter | Default | What you set |
|---|---|---|
| `FilesDisk` | Application default | Private disk for pending uploads and generated files |
| `AllowPublicFilesDisk` | Public disks refused | Externally downloadable storage |
| `MaxPendingUploadBytes` | No total cap | One user's unclaimed uploads within their day |
| `ExportsRetention` | Seven days | Positive retention for export and import files |

::include[../../../go/examples/shop/docs/panels/configuration/files/panel.go#panels/configuration/3]{meta='title="admin/panel.go"'}

Each file field enforces its own size limit too. The panel prunes its files every hour on the application's schedule, and `halogen:prune` prunes them at once. [Store uploads and generated files](../deployment/files.md) covers storage visibility and expired downloads.

## Account flows

| Setter | Default | What you set |
|---|---|---|
| `Login` | Built-in login | A [login page](../../users-and-access/login.md#customize-auth-pages) whose form lays out the login, the password and **Remember me** with your components |
| `WithoutLogin` | Login on | The application's login, the route named `login` |
| `LoginField` | `email` | The user's attribute that they log in with |
| `LoginRouteSlug` | `login` | Login path segment |
| `LoginRateLimit` | Five failures a minute per network, an IPv4 address or an IPv6 `/64` | [Credential throttling](../../users-and-access/login.md#limit-failed-logins) |
| `Timebox` | 500 milliseconds | [Every login attempt and reset request takes as long](../../users-and-access/login.md#make-every-attempt-take-as-long) |
| `PasswordReset` | Off | [Recovery links](../../users-and-access/registration.md#password-reset) |
| `PasswordResetPages` | Built-in pages | Your own request and reset pages |
| `RequestPasswordResetRouteSlug` | `forgot-password` | Request form segment |
| `ResetPasswordRouteSlug` | `reset-password` | Reset form segment |
| `Registration` | Off | [Guest sign-up](../../users-and-access/registration.md) |
| `RegistrationRouteSlug` | `register` | Sign-up segment |
| `EmailVerification` | Off | [Verified-address gate](../../users-and-access/registration.md#email-verification) |
| `EmailChangeVerification` | Off | [Verify replacement addresses](../../users-and-access/profile.md#email-change) |
| `SocialLogin` | Off | [Provider buttons](../../users-and-access/social-login.md) |
| `MultiFactorAuthentication`, `MultiFactorAuthenticationProvider` | Off | [Second factors](../../users-and-access/mfa.md), set up on the profile |
| `PasswordConfirmation` | Three hours | [Recent identity confirmation](../../users-and-access/profile.md#password-confirmation) |
| `Impersonation` | Off | [Act as another user](../../users-and-access/impersonation.md) |
| `GuestAccess` | Off | [Public read policies](../../users-and-access/authorization.md#guest-access) |
| `WithoutRevealablePasswords` | Reveal controls on | Hide the account forms' password reveals |

Each feature checks what it needs of the user type at boot, such as `auth.MustVerifyEmail` and `mail.Recipient` for email verification. Multi-factor authentication requires a profile. Panels with tenants refuse guest access. Account slugs must be valid segments, distinct from the panel's destinations.

## Navigation and appearance

| Setter | Default | What you set |
|---|---|---|
| `NavigationGroups`, `NavigationItems` | Automatic resource and page items | [Groups and links](navigation.md) |
| `NavigationFunc` | Automatic navigation | Each user's navigation |
| `TopNavigation` | Sidebar | Links in the top bar |
| `WithoutNavigation`, `WithoutTopbar` | Both shown | Remove one shell region |
| `Sidebar` | 16rem; 3rem collapsed; `schema.ScreenSizeLG` threshold | [Dimensions and collapse](layout.md) |
| `SubNavigationPosition` | `schema.SubNavigationPositionStart` | Cluster and record-page links |
| `WithoutBreadcrumbs` | Trails on | [Breadcrumbs](breadcrumbs.md) |
| `UserMenuItems` | No application items | [Account menu groups](user-menu.md) |
| `UserNameFunc`, `UserAvatarFunc` | The `name` and `avatar_url` attributes | The user's shown name and avatar |
| `UserMenuPosition`, `WithoutUserMenu` | Top bar; shown | Place or omit the menu |
| `MaxContentWidth` | `schema.Width7XL`, 80rem | Normal page limit |
| `SimplePageMaxContentWidth` | `schema.WidthSM`, 24rem | Account-card limit |
| `BrandName` | `APP_NAME` | [Brand identity](branding.md) |
| `BrandLogo`, `DarkModeBrandLogo` | The name; the regular logo in dark | Brand images |
| `BrandLogoHeight` | `1.5rem` | Logo height |
| `BrandLogoCollapsed` | Monogram | Rail mark |
| `Favicon`, `TouchIcon`, `ThemeColor` | None | Browser metadata |
| `Manifest` | Off | Web manifest |
| `Colors` | Theme palette | [Semantic colors](colors.md) |
| `Icons` | Built-in aliases | [Interface icons](icons.md) |
| `IconSet` | No sets | A module's [icon set](icons.md#icon-sets), under the panel's own `Icons` |
| `Font`, `MonoFont`, `SerifFont` | Inter, JetBrains Mono, system serif | Font families |
| `Density` | `schema.DensityComfortable` | Control spacing |
| `DefaultThemeMode` | `schema.ThemeModeSystem` | Initial appearance |
| `WithoutThemeSwitcher` | Choice on | Fix the default mode |
| `WithoutDarkMode`, `ForceDarkMode` | Both modes available | Fix light or dark |
| `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Off | [Badge and line](branding.md#mark-the-environment) that name the environment |

## Language and formatting

| Setter | Default | What you set |
|---|---|---|
| `Locale` | `en` | [Interface language](languages.md) |
| `LocaleFunc` | Fixed locale | Language from the request and the user |
| `Locales`, `OnLocaleChanged` | No choice | Languages in the user menu, and where a member's choice is saved |
| `PreferredLocaleFunc` | The request's or the job's locale | A user's locale for the [notifications](../notifications/database.md#send-a-notification-to-a-user) sent to them |
| `Translations` | English and Vietnamese interface messages | Override messages or add a language |
| `Catalog` | No application catalogs | Application labels, checked at boot |
| `CatalogTranslations` | The catalog's own messages | A catalog's messages in another locale, such as a [plugin's](languages.md#register-every-used-catalog) |
| `ContentLocale` | None | A [content locale](../forms/translatable-fields.md#name-the-panels-content-locales) of translatable fields, with its label |
| `TranslationDriver` | None | The [driver](../forms/translatable-fields.md#write-a-driver) that reads and writes translatable values |
| `Timezone` | UTC | [IANA zone](time-zones.md) |
| `TimezoneFunc` | Fixed zone | The user's preference |
| `FormattingLocale` | Request language | Number and date conventions |
| `FormattingLocaleFunc` | Fixed locale, then language | Formatting per request |

## Tenants

| Setter | Default | What you set |
|---|---|---|
| `Tenant[T]` | No tenants | [Model and membership](../../users-and-access/tenancy.md#set-up) |
| `TenantSlugAttribute` | Model route key | Path binding column |
| `TenantRoutePrefix` | None | Segment before the tenant key |
| `TenantDomain` | Path routing | [Host pattern](../../users-and-access/tenant-pages.md#domains) |
| `TenantMiddleware` | None | Middleware after identification |
| `TenantMenuItems` | No application items | [Tenant commands](../../users-and-access/tenant-pages.md) |
| `WithoutTenantSwitcher`, `WithoutTenantMenu` | Both shown | Omit the list or the whole menu |
| `TenantRegistration`, `TenantProfile` | None | Tenant lifecycle pages |
| `TenantBillingProvider` | None | [Billing adapter](../../users-and-access/tenant-pages.md#billing) |
| `TenantBillingRouteSlug` | `billing` | Billing endpoint segment |
| `RequiresTenantSubscription` | Off | Gate tenant requests |

Every model-backed resource in a tenant panel declares [ownership](../../users-and-access/tenancy.md#ownership) or sharing. Host routing can't combine with `TenantSlugAttribute` or `TenantRoutePrefix`.

## Registered features and extensions

| Setter | Default | What you set |
|---|---|---|
| `DatabaseNotifications` | Off | [Notification store](../notifications/database.md) |
| `DatabaseNotificationsPollingInterval` | 30 seconds | Bell refresh |
| `WithoutDatabaseNotificationsPolling` | Polling on | Turn off bell polling |
| `DatabaseNotificationsPosition` | `schema.DatabaseNotificationsPositionTopbar` | Bell placement |
| `NotificationsPosition` | Bottom end | Toast placement |
| `ActivityLog`, `ActivityLogPage` | Off | [Activity storage](../resources/activity-log.md) and the Activity page's ability |
| `ActivityLogRetention` | Forever | Age beyond which `halogen:prune` removes entries |
| `Discussions`, `DiscussionMail` | Off | [Discussion storage](../realtime/discussions.md) and its mail |
| `SavedViews` | Off | [Remembered list views](../tables/saved-views.md) |
| `CollaborationDrafts` | Off | [Collaborative state](../realtime/collaborative-editing.md) |
| `CollaborationDraftRetention` | 30 days | Draft retention |
| `Broadcasting` | Off | [Write broadcasts](../realtime/set-up.md) |
| `GlobalSearchDebounce` | 500 milliseconds | [Search delay](command-palette.md) |
| `GlobalSearchKeyBindings` | `mod+k` | Palette bindings |
| `WithoutGlobalSearch`, `GlobalSearchProviders` | Record search on; no providers | Remove record search, or add [searches of your own](../resources/global-search.md#search-your-own-sources) |
| `WithoutSplitGlobalSearchTerms` | Each word matches | Match the whole phrase in every resource |
| `WorkbookImports` | CSV only | [Excel workbooks](../resources/imports.md#bound-file-parsing) in every import of the panel |
| `AccessTokens`, `OAuth` | Off | [Client grants](../integrations/access.md) and the [authorization server](../integrations/oauth.md) |
| `MCP`, `API`, `WithoutUI` | Browser pages only | Serve an [MCP server](../integrations/mcp-server.md) or an [HTTP API](../integrations/http-api.md), with or without pages |
| `Assistant`, `Conversations` | Off | The [in-panel assistant](../integrations/assistant.md) and the store of its conversations, which it requires |
| `Screens` | Off | The assistant's [saved screens](../integrations/screens.md) |
| `AssetModules`, `Stylesheet`, `Theme`, `ThemePreset` | No application assets | [Assets](../extending/asset-modules.md) and [themes](../extending/themes.md) |
| `RenderHooks` | No application hooks | [Render hooks](../extending/render-hooks.md) |
| `Plugins` | No plugins | [Packaged extensions](../plugins/build.md) |

## Boot failures

The boot reports conflicting routes, incomplete registrations, invalid locale and appearance settings, and feature combinations that don't fit, before the panel accepts requests. It reports every problem at once, joined in the error that `laravel.New` returns. [Diagnose a failed boot](../reference/boot-errors.md) organizes the messages. Use `halogentest.AssertPanelBoots` in an application test, and keep browser checks for visible behavior.

## See also

- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Add panel middleware](middleware.md)
- Testing: [Smoke tests](../testing/smoke-tests.md)
