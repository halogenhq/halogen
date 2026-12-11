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

`Panel<U, P>` registers one application area, typed by its user model and panel identity.

## Registration

The minimum declaration chooses an admission rule and a renderer:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
# fn main() {}
```

Register the returned service provider in `src/app.rs`. The tables below give each builder's default before your application changes it. Methods append registrations unless their description says they replace a value. Full signatures and bounds are in [the Panel API](https://docs.rs/halogen/latest/halogen/struct.Panel.html).

## Identity and destinations

| Method | Default | Purpose and guide |
|---|---|---|
| `new` | Required ability | [Panel admission](../users-and-access/panel-access.md) |
| `id` | `Admin` | Select identity before identity-bound registrations; [several panels](multiple-panels.md) |
| `path` | `/admin` | Mount path |
| `domain` | Application host | Restrict the host |
| `renderer` | None | Select the renderer; required to serve its pages |
| `resource`, `configured_resource` | Empty | Register a default or configured resource |
| `page`, `page_with` | Empty | Register [schema pages](../pages/schema-pages.md), optionally with per-panel options |
| `custom_page`, `custom_page_with` | Empty | Register [custom pages](../pages/custom-pages.md) |
| `dashboard` | None | Set the [home dashboard](../widgets/dashboards.md) |
| `home_url`, `home_url_with` | No override | Literal or per-user typed home destination |
| `profile` | None | Add the [account page](../users-and-access/profile.md) |

A dashboard and a home URL cannot both own the panel home. Duplicate and reserved slugs fail boot. IDs and derived labels follow the contract's naming rule; a resource slug is pluralized from its model name.

## Requests and writes

| Method | Default | Purpose and guide |
|---|---|---|
| `middleware`, `auth_middleware` | No application middleware | [Request boundaries](middleware.md) |
| `routes`, `authenticated_routes` | No application routes | Guest or authenticated endpoints at the panel root |
| `on_boot` | No callbacks | Run after boot checks and plugins; errors stop boot |
| `database_transactions` | Disabled | Wrap writes, page submits and actions in transactions |
| `resource_create_page_redirect` | `RedirectPage::Edit` | Destination after creating |
| `resource_edit_page_redirect` | `RedirectPage::Edit` | Destination after saving |
| `unsaved_changes_alerts` | Disabled | Ask before leaving a dirty form |
| `form_defaults` | `FormDefaults::new()` | [Common field settings](../forms/field-basics.md) |
| `without_history_encryption` | History encrypted | Permit unencrypted browser history |
| `content_security_policy` | Strict panel policy | [Allowed origins](../deployment/csp.md) |
| `session_lock`, `session_lock_wait` | 10 seconds each | Hold and wait for the lock that runs [one request of a session at a time](../deployment/deployment.md#run-one-request-of-a-session-at-a-time) |
| `without_session_lock` | Lock enabled | Let a session's requests overlap |
| `readiness_route` | Disabled | Doctor-backed `/ready`, limited to six requests a minute, `503` during [maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) |
| `error_notification` | Catalog wording | [Status-specific feedback](errors.md) |
| `without_error_notifications` | Error toasts enabled | Delegate failure presentation |

Set transactions and post-save destinations together when applying write defaults:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, RedirectPage};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_transactions()
        .resource_create_page_redirect(RedirectPage::Index)
        .resource_edit_page_redirect(RedirectPage::Index)
        .unsaved_changes_alerts()
}
# fn main() {}
```

Custom page writes need their documented `transaction` implementation. An error or a rejected write rolls back when a transaction surrounds it; external side effects are not database writes.

## Files

| Method | Default | Purpose and guide |
|---|---|---|
| `files_disk` | Application default | Private disk for pending uploads and generated files |
| `allow_public_files_disk` | Public disks rejected | Opt into externally downloadable storage |
| `max_pending_upload_bytes` | No aggregate byte cap | Limit one user's unclaimed uploads |
| `exports_retention` | Seven days | Fixed positive retention for export and import files |

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::time::ToSpan;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .max_pending_upload_bytes(64 * 1024 * 1024)
        .files_disk("local")
        .exports_retention(2.days())
}
# fn main() {}
```

Each file field also enforces its own size limit. Run pruning on a schedule. [Files and retention](../deployment/files.md) covers storage visibility and expired downloads.

## Account flows

| Method | Default | Purpose and guide |
|---|---|---|
| `login` | Built-in login | [Custom account form](../users-and-access/customize-auth-pages.md) |
| `without_login` | Login enabled | Use application login |
| `login_route_slug` | `login` | Login path segment |
| `login_rate_limit` | Five failures/minute/IP | [Credential throttling](../users-and-access/login.md) |
| `timebox` | 500 milliseconds | [Make every login attempt and reset request take as long](../users-and-access/login.md#make-every-attempt-take-as-long) |
| `password_reset`, `password_reset_pages` | Disabled | [Recovery links](../users-and-access/password-reset.md) |
| `request_password_reset_route_slug` | `forgot-password` | Request form segment |
| `reset_password_route_slug` | `reset-password` | Reset form segment |
| `registration` | Disabled | [Guest sign-up](../users-and-access/registration.md) |
| `registration_route_slug` | `register` | Sign-up segment |
| `email_verification` | Disabled | [Verified-address gate](../users-and-access/email-verification.md) |
| `email_change_verification` | Disabled | [Verify replacement addresses](../users-and-access/email-change.md) |
| `social_login` | Disabled | [Provider buttons](../users-and-access/social-login.md) |
| `multi_factor_authentication` | Disabled | [Second factors](../users-and-access/mfa.md) |
| `password_confirmation` | Three hours | [Recent identity confirmation](../users-and-access/password-confirmation.md) |
| `impersonation` | Disabled | [Act as another user](../users-and-access/impersonation.md) |
| `guest_access` | Disabled | [Public read policies](../users-and-access/guest-access.md) |
| `without_revealable_passwords` | Reveal controls enabled | Hide account-form password reveals |

Each feature adds its user-model bounds at compilation. MFA requires a profile. Tenant panels reject guest access. Account slugs must be valid segments distinct from panel destinations. A timebox that isn't positive, or that counts months or years, fails the panel's build.

## Navigation and appearance

| Method | Default | Purpose and guide |
|---|---|---|
| `navigation_groups`, `navigation_item` | Automatic resource and page items | [Groups and links](navigation.md) |
| `navigation_with` | Automatic navigation | Resolve a user's navigation |
| `top_navigation` | Sidebar | Place links in the top bar |
| `without_navigation`, `without_topbar` | Both visible | Remove one shell region |
| `sidebar` | 16rem; 3rem collapsed; `Lg` threshold | [Dimensions and collapse](layout.md) |
| `sub_navigation_position` | `Start` | Cluster and record-page items |
| `without_breadcrumbs` | Trails enabled | [Breadcrumbs](breadcrumbs.md) |
| `user_menu_items` | No application items | [Account menu groups](user-menu.md) |
| `user_name_with`, `user_avatar_with` | Model attributes and fallbacks | Resolve displayed identity |
| `user_menu_position`, `without_user_menu` | Top bar; visible | Place or omit the menu |
| `max_content_width` | `SevenExtraLarge`, 80rem | Normal page limit |
| `simple_page_max_content_width` | `Small`, 24rem | Account-card limit |
| `brand_name` | Application name | [Brand identity](branding.md) |
| `brand_logo`, `dark_mode_brand_logo` | Name or monogram; regular logo in dark | Brand images |
| `brand_logo_height` | `1.5rem` | Logo height |
| `brand_logo_collapsed` | Monogram | Rail mark |
| `favicon`, `touch_icon`, `theme_color` | None | Browser metadata |
| `manifest` | Disabled | Web manifest |
| `colors` | Theme palette | [Semantic colors](colors.md) |
| `icons` | Built-in aliases | [Interface icons](icons.md) |
| `font`, `mono_font`, `serif_font` | Inter, JetBrains Mono, system serif | Font families |
| `density` | `Comfortable` | Control spacing |
| `default_theme_mode` | `System` | Initial appearance |
| `without_theme_switcher` | Choice enabled | Fix the default mode |
| `without_dark_mode`, `force_dark_mode` | Both modes available | Fix light or dark |

## Language and formatting

| Method | Default | Purpose and guide |
|---|---|---|
| `locale` | `en` | [Interface language](languages.md) |
| `locale_with` | Fixed locale | Resolve language from the request and the optional user |
| `translations` | English catalog | Register interface overrides |
| `catalog` | No application catalogs | Check typed application labels |
| `timezone` | UTC | [IANA zone](time-zones.md) |
| `timezone_with` | Fixed zone | Resolve the user's preference |
| `formatting_locale` | Request language | Number and date conventions |
| `formatting_locale_with` | Fixed locale, then language | Resolve formatting per request |

## Tenants

| Method | Default | Purpose and guide |
|---|---|---|
| `tenant` | No tenants | [Model and membership](../tenancy/set-up.md) |
| `tenant_slug_attribute` | Model route key | Path binding column |
| `tenant_route_prefix` | None | Segment before the tenant key |
| `tenant_domain` | Path routing | [Host pattern](../tenancy/domains.md) |
| `tenant_middleware` | None | Run after identification |
| `tenant_menu_items` | No application items | [Tenant commands](../tenancy/tenant-pages.md) |
| `without_tenant_switcher`, `without_tenant_menu` | Both enabled | Omit the list or the whole menu |
| `tenant_registration`, `tenant_profile` | None | Tenant lifecycle pages |
| `tenant_billing_provider` | None | [Billing adapter](../tenancy/billing.md) |
| `tenant_billing_route_slug` | `billing` | Billing endpoint segment |
| `requires_tenant_subscription` | Disabled | Gate tenant requests |

Every model-backed resource in a tenant panel declares [ownership](../tenancy/ownership.md) or sharing. Host routing cannot combine with tenant path-binding overrides.

## Registered features and extensions

| Method | Default | Purpose and guide |
|---|---|---|
| `database_notifications` | Disabled | [Notification store](../notifications/database.md) |
| `database_notifications_polling_interval` | 30 seconds | Bell refresh |
| `without_database_notifications_polling` | Polling enabled | Disable bell polling |
| `database_notifications_position` | `Topbar` | Bell placement |
| `notifications_position` | `BottomEnd` | Toast placement |
| `activity_log`, `activity_log_page` | Disabled | [Activity storage and access](../resources/activity-log.md) |
| `activity_log_retention` | Forever | Calendar retention |
| `discussions` | Disabled | [Discussion storage](../realtime/discussions.md) |
| `saved_views` | Disabled | [Remembered list views](../tables/saved-views.md) |
| `collaboration_drafts` | Disabled | [Collaborative state](../realtime/collaborative-editing.md) |
| `collaboration_draft_retention` | 30 days | Draft retention |
| `broadcasting` | Disabled | [Write broadcasts](../realtime/set-up.md) |
| `global_search_debounce` | 500 milliseconds | [Search delay](command-palette.md) |
| `global_search_key_bindings` | Primary modifier + K | Palette bindings |
| `without_global_search` | Record search enabled | Remove record search |
| `access_tokens`, `oauth_store`, `mcp` | Disabled | [Client grants and integration](../integrations/access.md) |
| `asset_module`, `stylesheet`, `theme` | No application assets | [Assets](../extending/asset-modules.md) and [themes](../extending/themes.md) |
| `render_hook`, `render_hook_with` | No application hooks | [Render hooks](../extending/render-hooks.md) |
| `plugin` | No plugins | [Packaged extensions](../plugins/build.md) |

## Boot failures

Boot checks report conflicting routes, incomplete registrations, invalid locale and appearance settings, and incompatible feature combinations before the panel accepts requests. [Boot errors](../reference/boot-errors.md) organizes their diagnostics. Use `assert_panel_boots` in an application test and keep browser checks for visible behavior.

## See also

- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Add panel middleware](middleware.md)
- Testing: [Smoke tests](../testing/smoke-tests.md)
