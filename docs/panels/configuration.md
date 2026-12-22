---
title: Panel configuration
description: Register panel features, set request and file defaults and choose account and tenant options.
type: reference
related:
  - panels
  - panels/navigation
  - panels/branding
  - users-and-access/login
  - users-and-access/tenancy
filament: Panel
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

Choose an [admission policy](../users-and-access/index.md) and renderer.

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Identity | `Panel::new`, `id` | `NewPanel` | [Names the panel](index.md#multiple-panels). |
| Address | `path`, `domain` | `Path`, `Domain` | Selects prefix and host. |
| Browser | `renderer`, `without_ui` | `Renderer`, `WithoutUI` | Selects renderer or omits browser pages. |
| Policies | `authorize_with` | `AuthorizeFunc` | Intercepts ability checks. |
| Resources | `resource`, `configured_resource`, `resources_with` | `Resources`, `ResourcesFunc` | Registers and extends resources. |
| Home | `dashboard`, `widget`, `widget_with` | `Dashboards`, `Widgets` | Registers [dashboards](../widgets/dashboards.md) and widgets. |
| Redirect | `home_url`, `home_url_with` | `HomeURL`, `HomeURLFunc` | Replaces the home dashboard. |
| Boot | `on_boot` | `OnBoot` | Runs after plugin boot. |

## Requests and writes

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Writes | `database_transactions` | `DatabaseTransactions` | Includes hooks in transactions. |
| Destination | `resource_create_page_redirect`, `resource_edit_page_redirect` | `ResourceCreatePageRedirect`, `ResourceEditPageRedirect` | Changes post-save destination from Edit. |
| Forms | `form_defaults`, `unsaved_changes_alerts` | `FormDefaults`, `UnsavedChangesAlerts` | Sets defaults and exit warnings. |
| Session | `session_lock`, `session_lock_wait`, `without_session_lock` | `SessionLock`, `SessionLockWait`, `WithoutSessionLock` | Sets lifetime and wait (10s each) or disables locking. |
| History | `without_history_encryption` | `WithoutHistoryEncryption` | Stores unencrypted page data. |
| [CSP](../test-and-deploy/security.md#csp) | `content_security_policy`, `content_security_policy_report_only` | `ContentSecurityPolicy`, `ContentSecurityPolicyReportOnly` | Adds sources or monitors violations. |
| Reports | `content_security_policy_report_to`, `content_security_policy_report_to_panel` | `ContentSecurityPolicyReportTo`, `ContentSecurityPolicyReportToPanel` | Selects external or panel collection. |
| Hosting | `ssr`, `readiness_route` | `SSR`, `ReadinessRoute` | Enables server rendering or `GET {path}/ready`. |

## Files

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/files/panel.go#panels/configuration/3]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Disk | `files_disk`, `allow_public_files_disk` | `FilesDisk`, `AllowPublicFilesDisk` | Selects disk or allows public storage. |
| Limits | `max_pending_upload_bytes`, `exports_retention` | `MaxPendingUploadBytes`, `ExportsRetention` | Limits pending bytes per user and export/import retention. |

## Accounts

| Option | Rust | Go | Does |
|---|---|---|---|
| Login | `login`, `without_login`, `login_route_slug` | `Login`, `WithoutLogin`, `LoginRouteSlug`, `LoginField` | Customizes or removes login. |
| Attempts | `login_rate_limit`, `timebox` | `LoginRateLimit`, `Timebox` | Limits failures and sets minimum response time. |
| Recovery | `password_reset`, `password_reset_pages` | `PasswordReset`, `PasswordResetPages` | Enables standard or custom pages. |
| Paths | `request_password_reset_route_slug`, `reset_password_route_slug` | `RequestPasswordResetRouteSlug`, `ResetPasswordRouteSlug` | Names recovery routes. |
| Signup | `registration`, `registration_route_slug`, `profile` | `Registration`, `RegistrationRouteSlug`, `Profile` | Registers signup and profile pages. |
| Email | `email_verification`, `email_change_verification` | `EmailVerification`, `EmailChangeVerification` | Verifies initial and replacement addresses. |
| Passwords | `password_confirmation`, `without_revealable_passwords` | `PasswordConfirmation`, `WithoutRevealablePasswords` | Sets confirmation lifetime or hides reveal controls. |
| [Factors](../users-and-access/mfa.md) | `multi_factor_authentication`, `multi_factor_authentication_provider` | `MultiFactorAuthentication`, `MultiFactorAuthenticationProvider` | Registers factors and providers. |
| Access | `social_login`, `impersonation`, `guest_access` | `SocialLogin`, `Impersonation`, `GuestAccess` | Allows provider login, impersonation or guest reads. |

## Tenants

| Option | Rust | Go | Does |
|---|---|---|---|
| [Routing](../users-and-access/tenancy.md) | `tenant`, `tenant_slug_attribute`, `tenant_route_prefix`, `tenant_domain` | `Tenant`, `TenantSlugAttribute`, `TenantRoutePrefix`, `TenantDomain` | Chooses model, key, prefix and host. |
| Menu | `tenant_menu_items`, `without_tenant_switcher`, `without_tenant_menu` | `TenantMenuItems`, `WithoutTenantSwitcher`, `WithoutTenantMenu` | Adds items or hides controls. |
| Pages | `tenant_registration`, `tenant_profile` | `TenantRegistration`, `TenantProfile` | Creates and edits tenants. |
| [Billing](../users-and-access/tenant-pages.md) | `tenant_billing_provider`, `tenant_billing_route_slug`, `requires_tenant_subscription` | `TenantBillingProvider`, `TenantBillingRouteSlug`, `RequiresTenantSubscription` | Gates access by subscription. |

## Navigation and appearance

See [middleware](index.md#middleware), [pages](pages.md), [navigation](navigation.md), [search](command-palette.md), [branding](branding.md), [languages](languages.md), [notifications](notifications.md), [broadcasting](realtime.md) and [collaboration](collaboration.md).

## Extensions

| Option | Rust | Go | Does |
|---|---|---|---|
| History | `activity_log`, `activity_log_page`, `activity_log_retention` | `ActivityLog`, `ActivityLogPage`, `ActivityLogRetention` | Sets storage, access and retention. |
| Lists | `saved_views` | `SavedViews` | Keeps queries. |
| Clients | `access_tokens`, `oauth`, `dynamic_client_registration` | `AccessTokens`, `OAuth`, `DynamicClientRegistration` | Enables tokens and OAuth registration. |
| Interfaces | `mcp`, `api`, `action` | `MCP`, `API`, `Actions` | Exposes endpoints and panel actions. |
| Assistant | `assistant`, `conversations`, `screens` | `Assistant`, `Conversations`, `Screens` | Adds chat, history and screens. |
| Assets | `asset_module`, `stylesheet`, `theme`, `theme_preset` | `AssetModules`, `Stylesheet`, `Theme`, `ThemePreset` | Loads scripts and styles. |
| Extensions | `render_hook`, `render_hook_with`, `plugin`, `plugin_with` | `RenderHooks`, `Plugins` | Adds components and plugins. |

:::go
Call `DynamicClientRegistration` on the OAuth server. `WorkbookImports` installs a workbook reader.
:::
