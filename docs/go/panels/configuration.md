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

`*halogen.Panel[U]` registers one application area, typed by its user model and named by its ID.

## Registration

The minimum declaration chooses an admission rule and a renderer:

::include[../../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

List the panel in `laravel.Options.Packages` in `bootstrap/app.go`. The tables below give each setter's default before your application changes it. Setters add registrations unless their description says they replace a value, and a setter of a length of time takes a `time.Duration`. Full signatures are in [the Panel API](https://pkg.go.dev/halogenhq.dev/halogen#Panel).

## Identity and destinations

| Setter | Default | Purpose and guide |
|---|---|---|
| `NewPanel(id, access)` | Required ID and ability | [Panel admission](../users-and-access/panel-access.md); the ID names the path, the routes and the root view, [several panels](multiple-panels.md) |
| `Path` | `/<id>` | Mount path |
| `Domain` | Every host | Restrict the host |
| `Renderer` | None | Select the renderer; required to serve its pages |
| `Resources` | Empty | Register resources, in the navigation's order |
| `Pages` | Empty | Register schema pages, each a value configured for this panel |
| `CustomPages` | Empty | Register [custom pages](../pages/custom-pages.md) |
| `Dashboards` | None | Set the [home dashboard](../widgets/dashboards.md), at the empty slug, and the others |
| `HomeURL`, `HomeURLFunc` | No override | Literal or per-user home destination |
| `Profile` | None | Add the [account page](../users-and-access/profile.md) |

A dashboard and a home URL cannot both own the panel home. Duplicate and reserved slugs fail boot. IDs and derived labels follow the contract's naming rule; a resource's slug is pluralized from its model's name.

## Requests and writes

| Setter | Default | Purpose and guide |
|---|---|---|
| `Middleware`, `AuthMiddleware` | No application middleware | [Request boundaries](middleware.md) |
| `Routes`, `AuthenticatedRoutes` | No application routes | Guest or authenticated endpoints at the panel root |
| `OnBoot` | No functions | Run after the boot check and the plugins' boots; an error stops the start |
| `DatabaseTransactions` | Off | Wrap the resources' creates, saves and deletes in transactions |
| `ResourceCreatePageRedirect` | `halogen.RedirectPageEdit` | Destination after creating |
| `ResourceEditPageRedirect` | `halogen.RedirectPageEdit` | Destination after saving |
| `UnsavedChangesAlerts` | Off | Ask before leaving a dirty form |
| `FormDefaults` | `halogen.NewFormDefaults()` | [Common field settings](../forms/field-basics.md) |
| `WithoutHistoryEncryption` | History encrypted | Permit unencrypted browser history |
| `ContentSecurityPolicy` | The panel's own sources | [Sources to allow](../deployment/csp.md) in a directive, beside the calls before |
| `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | No reports | [Where browsers report violations](../deployment/csp.md#collect-violation-reports) |
| `ContentSecurityPolicyReportOnly` | Policy enforced | [Report violations without blocking them](../deployment/csp.md#roll-out-a-stricter-policy) |
| `SessionLock`, `SessionLockWait` | 10 seconds each | Hold and wait for the lock that runs [one write of a session at a time](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) |
| `WithoutSessionLock` | Lock on | Let a session's writes overlap |
| `SSR` | Off | [Render the pages on the server](../deployment/server-rendering.md), with a Node process beside the binary |
| `ReadinessRoute` | Off | Doctor-backed `{path}/ready`, limited to six requests a minute |
| `ErrorNotification` | Catalog wording | [Status-specific feedback](errors.md) |
| `WithoutErrorNotifications` | Error toasts on | Delegate failure presentation |

Set transactions and post-save destinations together when applying write defaults:

::include[../../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

A save that sends its record's version, a write that links records through a belongs-to-many field, and a create or save with file fields run in a transaction whatever the panel sets. An error or a rejected write rolls back when a transaction surrounds it; external side effects are not database writes.

## Files

| Setter | Default | Purpose and guide |
|---|---|---|
| `FilesDisk` | Application default | Private disk for pending uploads and generated files |
| `AllowPublicFilesDisk` | Public disks refused | Opt into externally downloadable storage |
| `MaxPendingUploadBytes` | No aggregate byte cap | Limit one user's unclaimed uploads |
| `ExportsRetention` | Seven days | Positive retention for export and import files |

::include[../../../go/examples/shop/docs/panels/configuration/files/panel.go#panels/configuration/3]{meta='title="admin/panel.go"'}

Each file field also enforces its own size limit. The panel prunes its files every hour on the application's schedule, and `halogen:prune` at once. [Store uploads and generated files](../deployment/files.md) covers storage visibility and expired downloads.

## Account flows

| Setter | Default | Purpose and guide |
|---|---|---|
| `Login` | Built-in login | A page whose components show above the login fields |
| `WithoutLogin` | Login on | Use the application's login, the route named `login` |
| `LoginField` | `email` | The user's attribute that they log in with |
| `LoginRouteSlug` | `login` | Login path segment |
| `LoginRateLimit` | Five failures a minute per IP | [Credential throttling](../users-and-access/login.md) |
| `Timebox` | 500 milliseconds | [Make every login attempt and reset request take as long](../users-and-access/login.md#make-every-attempt-take-as-long) |
| `PasswordReset`, `PasswordResetPages` | Off | [Recovery links](../users-and-access/password-reset.md) |
| `RequestPasswordResetRouteSlug` | `forgot-password` | Request form segment |
| `ResetPasswordRouteSlug` | `reset-password` | Reset form segment |
| `Registration` | Off | [Guest sign-up](../users-and-access/registration.md) |
| `RegistrationRouteSlug` | `register` | Sign-up segment |
| `EmailVerification` | Off | [Verified-address gate](../users-and-access/email-verification.md) |
| `EmailChangeVerification` | Off | [Verify replacement addresses](../users-and-access/email-change.md) |
| `SocialLogin` | Off | [Provider buttons](../users-and-access/social-login.md) |
| `MultiFactorAuthentication`, `MultiFactorAuthenticationProvider` | Off | [Second factors](../users-and-access/mfa.md), set up on the profile |
| `PasswordConfirmation` | Three hours | [Recent identity confirmation](../users-and-access/password-confirmation.md) |
| `Impersonation` | Off | [Act as another user](../users-and-access/impersonation.md) |
| `GuestAccess` | Off | [Public read policies](../users-and-access/guest-access.md) |
| `WithoutRevealablePasswords` | Reveal controls on | Hide account-form password reveals |

Each feature checks what it needs of the user type at boot, such as `auth.MustVerifyEmail` and `mail.Recipient` for email verification. Multi-factor authentication requires a profile. Panels with tenants refuse guest access. Account slugs must be valid segments distinct from panel destinations.

## Navigation and appearance

| Setter | Default | Purpose and guide |
|---|---|---|
| `NavigationGroups`, `NavigationItems` | Automatic resource and page items | [Groups and links](navigation.md) |
| `NavigationFunc` | Automatic navigation | Build a member's navigation |
| `TopNavigation` | Sidebar | Place links in the top bar |
| `WithoutNavigation`, `WithoutTopbar` | Both shown | Remove one shell region |
| `Sidebar` | 16rem; 3rem collapsed; `schema.ScreenSizeLG` threshold | [Dimensions and collapse](layout.md) |
| `SubNavigationPosition` | `schema.SubNavigationPositionStart` | Cluster and record-page items |
| `WithoutBreadcrumbs` | Trails on | [Breadcrumbs](breadcrumbs.md) |
| `UserMenuItems` | No application items | [Account menu groups](user-menu.md) |
| `UserNameFunc`, `UserAvatarFunc` | The `name` and `avatar_url` attributes | Resolve displayed identity |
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
| `Font`, `MonoFont`, `SerifFont` | Inter, JetBrains Mono, system serif | Font families |
| `Density` | `schema.DensityComfortable` | Control spacing |
| `DefaultThemeMode` | `schema.ThemeModeSystem` | Initial appearance |
| `WithoutThemeSwitcher` | Choice on | Fix the default mode |
| `WithoutDarkMode`, `ForceDarkMode` | Both modes available | Fix light or dark |

## Language and formatting

| Setter | Default | Purpose and guide |
|---|---|---|
| `Locale` | `en` | [Interface language](languages.md) |
| `LocaleFunc` | Fixed locale | Resolve language from the request and the user |
| `Locales`, `OnLocaleChanged` | No choice | Offer languages in the user menu and save a member's choice |
| `Translations` | English catalog | Register interface overrides |
| `Catalog` | No application catalogs | Check application labels |
| `Timezone` | UTC | [IANA zone](time-zones.md) |
| `TimezoneFunc` | Fixed zone | Resolve the user's preference |
| `FormattingLocale` | Request language | Number and date conventions |
| `FormattingLocaleFunc` | Fixed locale, then language | Resolve formatting per request |

## Tenants

| Setter | Default | Purpose and guide |
|---|---|---|
| `Tenant[T]` | No tenants | [Model and membership](../tenancy/set-up.md) |
| `TenantSlugAttribute` | Model route key | Path binding column |
| `TenantRoutePrefix` | None | Segment before the tenant key |
| `TenantDomain` | Path routing | [Host pattern](../tenancy/domains.md) |
| `TenantMiddleware` | None | Run after identification |
| `TenantMenuItems` | No application items | [Tenant commands](../tenancy/tenant-pages.md) |
| `WithoutTenantSwitcher`, `WithoutTenantMenu` | Both shown | Omit the list or the whole menu |
| `TenantRegistration`, `TenantProfile` | None | Tenant lifecycle pages |
| `TenantBillingProvider` | None | [Billing adapter](../tenancy/billing.md) |
| `TenantBillingRouteSlug` | `billing` | Billing endpoint segment |
| `RequiresTenantSubscription` | Off | Gate tenant requests |

Every model-backed resource in a tenant panel declares [ownership](../tenancy/ownership.md) or sharing. Host routing cannot combine with `TenantSlugAttribute` or `TenantRoutePrefix`.

## Registered features and extensions

| Setter | Default | Purpose and guide |
|---|---|---|
| `DatabaseNotifications` | Off | [Notification store](../notifications/database.md) |
| `DatabaseNotificationsPollingInterval` | 30 seconds | Bell refresh |
| `WithoutDatabaseNotificationsPolling` | Polling on | Turn off bell polling |
| `DatabaseNotificationsPosition` | `schema.DatabaseNotificationsPositionTopbar` | Bell placement |
| `NotificationsPosition` | Bottom end | Toast placement |
| `ActivityLog`, `ActivityLogPage` | Off | Activity storage and access |
| `ActivityLogRetention` | Forever | Age beyond which `halogen:prune` removes entries |
| `Discussions`, `DiscussionMail` | Off | [Discussion storage](../realtime/discussions.md) and its mail |
| `SavedViews` | Off | [Remembered list views](../tables/saved-views.md) |
| `CollaborationDrafts` | Off | [Collaborative state](../realtime/collaborative-editing.md) |
| `CollaborationDraftRetention` | 30 days | Draft retention |
| `Broadcasting` | Off | [Write broadcasts](../realtime/set-up.md) |
| `GlobalSearchDebounce` | 500 milliseconds | [Search delay](command-palette.md) |
| `GlobalSearchKeyBindings` | `mod+k` | Palette bindings |
| `WithoutGlobalSearch`, `GlobalSearchProviders` | Record search on; no providers | Remove record search, or add searches of your own |
| `AccessTokens`, `OAuth` | Off | [Client grants](../integrations/access.md) and the [authorization server](../integrations/oauth.md) |
| `MCP`, `API`, `WithoutUI` | Browser pages only | Serve the MCP server or an [HTTP API](../integrations/http-api.md), with or without pages |
| `AssetModules`, `Stylesheet`, `Theme`, `ThemePreset` | No application assets | [Assets](../extending/asset-modules.md) and [themes](../extending/themes.md) |
| `RenderHooks` | No application hooks | [Render hooks](../extending/render-hooks.md) |
| `Widgets` | No panel widgets | Widgets of the home dashboard, after its own |
| `Plugins` | No plugins | [Packaged extensions](../plugins/build.md) |
| `ResourcesFunc`, `AuthorizeFunc` | None | Add actions and columns to every resource, and answer policy checks ahead of the policies |

## Boot failures

Boot checks report conflicting routes, incomplete registrations, invalid locale and appearance settings, and incompatible feature combinations before the panel accepts requests, every problem at once, joined in the error that `laravel.New` returns. [Diagnose a failed boot](../reference/boot-errors.md) organizes their diagnostics. Use `halogentest.AssertPanelBoots` in an application test and keep browser checks for visible behavior.

## See also

- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Add panel middleware](middleware.md)
- Explanation: [Testing a panel](../testing/index.md)
