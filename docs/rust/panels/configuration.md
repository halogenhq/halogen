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

A [panel](index.md) registers a Laravel for Rust service provider. Its type `Panel<U, P>` names the user model `U` and panel identity `P`.

## Registration

Shop's minimum `panel()` returns a `Panel<User>`. It takes the admission rule from `crate::policies::AdminPolicy` and the renderer from `halogen_react`.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

Call `providers.add(admin::panel())` in `src/app.rs`. The tables give the defaults before your builder changes them. See the [Panel API](https://docs.rs/halogen/latest/halogen/struct.Panel.html) for signatures and bounds.

Every method that takes a length of time takes `impl Into<laravel::time::ZonedDateTimeArithmetic>`, so pass a `Span` such as `2.days()`, with `laravel::time::ToSpan` in scope, or a `std::time::Duration`.

## Identity and destinations

| Method | Default | What you set |
|---|---|---|
| `new` | Required | [Admission ability](../users-and-access/panel-access.md) |
| `id` | `Admin` | [Panel identity](multiple-panels.md) before pages, plugins and callbacks |
| `path`, `domain` | `/admin`, no host restriction | Mount path and optional host |
| `renderer` | None | Renderer required for browser pages |
| `authorize_with` | No hooks | [Policy checks](../users-and-access/policies.md) |
| `resource`, `configured_resource` | None | [Resource](../resources/index.md) with default or explicit configuration |
| `resources_with` | No callbacks | [Actions, columns and filters](../resources/list-page.md#add-actions-and-columns-to-every-resource) on every resource, at boot |
| `page`, `page_with` | None | [Schema pages](../pages/schema-pages.md) and registration options |
| `custom_page`, `custom_page_with` | None | [Custom pages](../pages/custom-pages.md) and registration options |
| `dashboard` | None | [Dashboard](../widgets/dashboards.md) |
| `widget`, `widget_with` | None | Home dashboard widgets and their options |
| `home_url`, `home_url_with` | No override | Fixed or per-user home destination |
| `profile` | None | [Account page](../users-and-access/profile.md) |

Choose one owner for the panel root. A home dashboard conflicts with a home URL. The boot check also rejects duplicate and reserved slugs.

## Requests and writes

| Method | Default | What you set |
|---|---|---|
| `middleware`, `auth_middleware` | No additions | [Base and authenticated layers](middleware.md) |
| `routes`, `authenticated_routes` | No additions | Guest and protected endpoints at the root |
| `on_boot` | No callbacks | Work after checks and plugin boot |
| `database_transactions` | Off | [Transactions for writes](../concepts/writes.md) |
| `resource_create_page_redirect`, `resource_edit_page_redirect` | `RedirectPage::Edit` for both | Destinations after creation and editing |
| `unsaved_changes_alerts` | Off | Warn before leaving a changed form |
| `form_defaults` | `FormDefaults::new()` | [Field defaults](../forms/field-basics.md) |
| `without_history_encryption` | History encrypted | Allow plain browser history and drafts |
| `content_security_policy` | The panel's own sources | [Sources to allow](../deployment/csp.md) in a directive, beside the calls before |
| `content_security_policy_report_to`, `content_security_policy_report_to_panel` | No reports | [Where browsers report violations](../deployment/csp.md#collect-violation-reports) |
| `content_security_policy_report_only` | Policy enforced | [Report violations without blocking them](../deployment/csp.md#roll-out-a-stricter-policy) |
| `session_lock`, `session_lock_wait` | 10 seconds each | [Lock duration and wait](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) of a request that writes the session |
| `without_session_lock` | Lock on | Allow concurrent writes in a session |
| `ssr` | Off | [Render the pages on the server](../deployment/server-rendering.md), with a Node process beside the application |
| `readiness_route` | Off | Expose `/ready` with six requests per minute and `503` during [maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) |
| `error_notification` | Catalog text | [Toast for a status](errors.md) |
| `without_error_notifications` | Toasts on | Delegate failed requests |

This `panel()` enables transactions and unsaved-change alerts. It imports `RedirectPage` to send users to the list after both creation and editing.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

A resource can override the redirects. The transactions cover the pages' writes too: a schema page's submit, each page's header actions and a custom page's handlers. Versioned updates use a transaction to hold their row lock, and a save with file fields uses one to end its files as the record does, whatever the panel sets. Rolling back a write leaves external side effects in place.

## Files

| Method | Default | What you set |
|---|---|---|
| `files_disk` | Application default | Disk for pending uploads and generated files |
| `allow_public_files_disk` | Public disks rejected | Permit public storage |
| `max_pending_upload_bytes` | No aggregate cap | Unclaimed bytes per user |
| `exports_retention` | Seven days | Retention for export and import files, of at least a second |

Shop caps pending uploads at 64 MiB per user, selects the local disk and keeps generated files for two days.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

Field size limits still apply. A retention of a month or a year counts from the moment the panel builds. Schedule pruning to delete the expired files: [Files and retention](../deployment/files.md) covers it, with disk visibility and expired downloads.

## Account flows

| Method | Default | What you set |
|---|---|---|
| `login`, `without_login` | Built-in login | [Replace the form or use application login](../users-and-access/customize-auth-pages.md) |
| `login_route_slug` | `login` | Login segment |
| `login_rate_limit` | Five failures per minute per IP | [Login throttle](../users-and-access/login.md) |
| `timebox` | 500 milliseconds | [Login and reset request budget](../users-and-access/login.md#make-every-attempt-take-as-long) |
| `password_reset`, `password_reset_pages` | Off | [Recovery pages](../users-and-access/password-reset.md) |
| `request_password_reset_route_slug`, `reset_password_route_slug` | `forgot-password`, `reset-password` | Request and reset segments |
| `registration`, `registration_route_slug` | Off, `register` | [Sign-up page](../users-and-access/registration.md) and segment |
| `email_verification` | Off | [Require verified addresses](../users-and-access/email-verification.md) |
| `email_change_verification` | Off | [Verify address changes](../users-and-access/email-change.md) |
| `social_login` | Off | [Provider buttons](../users-and-access/social-login.md) |
| `multi_factor_authentication`, `multi_factor_authentication_provider` | Off | [Second factors](../users-and-access/mfa.md) and additional providers |
| `password_confirmation` | Three hours | [Confirmation window](../users-and-access/password-confirmation.md) |
| `impersonation` | Off | [Act as another user](../users-and-access/impersonation.md) |
| `guest_access` | Off | [Guest reads](../users-and-access/guest-access.md) |
| `without_revealable_passwords` | Reveal controls on | Hide password reveal buttons |

Rust checks user model bounds for each feature. Multi-factor authentication requires a profile. Tenant panels reject guest access. Choose distinct account route segments.

## Navigation and appearance

| Method | Default | What you set |
|---|---|---|
| `navigation_groups`, `navigation_group`, `navigation_item` | Automatic links | [Groups and items](navigation.md) |
| `navigation_with` | Automatic navigation | Build links per user |
| `top_navigation` | Sidebar | Put links in the top bar |
| `without_navigation`, `without_topbar` | Both visible | Remove one region |
| `sidebar` | 16rem open, 3rem collapsed, `Lg` breakpoint | [Width and collapse](layout.md) |
| `sub_navigation_position` | `Start` | [Cluster](clusters.md) and record links |
| `without_breadcrumbs` | Trails on | Hide [breadcrumbs](breadcrumbs.md) |
| `user_menu_items` | No additions | [User menu groups](user-menu.md) |
| `user_name_with`, `user_avatar_with` | User attributes with fallbacks | Name and avatar callbacks |
| `user_menu_position`, `without_user_menu` | Visible in top bar | Move or hide the menu |
| `max_content_width` | `SevenExtraLarge` (80rem) | Page limit |
| `simple_page_max_content_width` | `Small` (24rem) | Account card limit |
| `brand_name` | Application name | [Panel identity](branding.md) |
| `brand_logo`, `dark_mode_brand_logo` | Name and initials, regular logo in dark mode | Logo images |
| `brand_logo_height`, `brand_logo_collapsed` | `1.5rem`, monogram | Height and rail image |
| `favicon`, `touch_icon`, `theme_color` | None | Browser metadata |
| `manifest` | Off | Serve a web manifest |
| `colors`, `icons` | Theme palette and built-in icons | [Colors](colors.md) and [aliases](icons.md) |
| `icon_set` | No sets | A crate's [icon set](icons.md#icon-sets), under the panel's own `icons` |
| `font`, `mono_font`, `serif_font` | Inter, JetBrains Mono, system serif | Font families |
| `density` | `Comfortable` | Control spacing |
| `default_theme_mode` | `System` | Starting appearance |
| `without_theme_switcher` | Switcher visible | Hide the choice |
| `without_dark_mode`, `force_dark_mode` | Both modes available | Require light or dark mode |

## Language and formatting

| Method | Default | What you set |
|---|---|---|
| `locale`, `locale_with` | `en`, browser choice when available | [Interface language](languages.md) and request resolver |
| `locales`, `on_locale_changed` | No menu choice or callback | Offer languages and save preferences |
| `preferred_locale_with` | The request's or the job's locale | A user's locale for the [notifications](../notifications/database.md#send-a-notification-to-a-user) sent to them |
| `translations`, `catalog` | English and Vietnamese interface messages, no application catalogs | Override messages and register typed labels |
| `content_locale` | None | A [content locale](../forms/translatable-fields.md#name-the-panels-content-locales) of translatable fields, with its label |
| `translation_driver` | None | The [driver](../forms/translatable-fields.md#write-a-driver) that reads and writes translatable values |
| `timezone`, `timezone_with` | UTC, no user override | [IANA zone](time-zones.md) and user resolver |
| `formatting_locale`, `formatting_locale_with` | Request language | Fixed or per-request number and date conventions |

## Tenants

| Method | Default | What you set |
|---|---|---|
| `tenant` | Off | [Tenant model and membership](../tenancy/set-up.md) |
| `tenant_slug_attribute`, `tenant_route_prefix` | Model route key, no prefix | Path column and leading segment |
| `tenant_domain` | Path routing | [Host pattern](../tenancy/domains.md) |
| `tenant_middleware` | None | Checks after membership |
| `tenant_menu_items` | No additions | [Tenant links](../tenancy/tenant-pages.md) |
| `without_tenant_switcher`, `without_tenant_menu` | Both on | Hide switching or the entire menu |
| `tenant_registration`, `tenant_profile` | None | Registration and management pages |
| `tenant_billing_provider`, `tenant_billing_route_slug` | None, `billing` | [Billing provider](../tenancy/billing.md) and segment |
| `requires_tenant_subscription` | Off | Require a subscription for tenant requests |

Declare [ownership or sharing](../tenancy/ownership.md) on each model-backed resource. Domain routing excludes tenant path overrides.

## Registered features and extensions

| Method | Default | What you set |
|---|---|---|
| `database_notifications` | Off | [Notification store](../notifications/database.md) |
| `database_notifications_polling_interval`, `without_database_notifications_polling` | Poll every 30 seconds | Change or stop polling |
| `database_notifications_position`, `notifications_position` | `Topbar`, `BottomEnd` | Bell and toast positions |
| `activity_log`, `activity_log_page` | Off | [Log storage and access](../resources/activity-log.md) |
| `activity_log_retention` | Forever | Calendar retention, counted back from each prune |
| `discussions`, `discussion_mail` | Off | [Discussion storage and email](../realtime/discussions.md) |
| `saved_views` | Off | [Saved lists](../tables/saved-views.md) |
| `collaboration_drafts`, `collaboration_draft_retention` | Off, 30 days | [Shared drafts](../realtime/collaborative-editing.md) and retention |
| `broadcasting` | Off | [Broadcast writes](../realtime/set-up.md) |
| `global_search_debounce`, `global_search_key_bindings` | 500 milliseconds, `Cmd+K` / `Ctrl+K` | [Palette delay and shortcuts](command-palette.md) |
| `global_search_provider`, `without_global_search` | No providers, search on | Add [sources](../resources/global-search.md) or disable record search |
| `access_tokens`, `oauth` | Off | [Client grants](../integrations/access.md) and [OAuth storage](../integrations/oauth.md) |
| `dynamic_client_registration` | Off | [Clients that register themselves](../integrations/oauth.md#identify-the-client), with `oauth` |
| `mcp`, `api`, `without_ui` | Browser pages only | Serve [MCP](../integrations/mcp-server.md) or an [HTTP API](../integrations/http-api.md), optionally without pages |
| `assistant`, `conversations` | Off | The [in-panel assistant](../integrations/assistant.md) and the store of its conversations, which it requires |
| `screens` | Off | The assistant's [saved screens](../integrations/screens.md) |
| `asset_module`, `stylesheet` | No additions | [Application assets](../extending/asset-modules.md) |
| `theme`, `theme_preset` | Renderer defaults | [Theme files or preset](../extending/themes.md) |
| `render_hook`, `render_hook_with` | None | [Render hooks](../extending/render-hooks.md) |
| `plugin`, `plugin_with` | None | [Plugins](../plugins/build.md) with default or explicit settings |

## Boot failures

Check the assembled provider with `halogen::testing::assert_panel_boots`. Conflicting routes, missing registrations and incompatible settings stop boot. Use [Boot errors](../reference/boot-errors.md) to locate the failing declaration. Test the visible result in a browser.

## See also

- **Explanation** [How a panel handles a request](../concepts/request-lifecycle.md)
- **How-to** [Add panel middleware](middleware.md)
- **Testing** [Smoke tests](../testing/smoke-tests.md)
