---
title: Panels
description: A panel is a service provider that serves one admin app under one path, with its pages, navigation, brand, access rule and boot check.
type: concept
related:
  - panels/navigation
  - panels/branding
  - panels/schema-pages
  - panels/multiple-panels
  - core-concepts/request-lifecycle
prerequisites:
  - core-concepts
filament: Panel configuration
---

A panel is the admin app your users log in to: a Laravel for Rust service provider that serves its pages, its login and its assets under one path, `/admin` unless you give another. Everything about it, from who may enter to the color of its buttons, is one chain of typed builder calls.

## A panel in code

This panel declares Shop's core resources, brand and dashboard in `src/admin/mod.rs`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::{dashboard, resources};
use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```

`src/app.rs` registers it with `providers.add(admin::panel())`, as `halogen:install` writes it.

## How a panel works

**It is named by types.** `Panel<User>` uses the user model `User` and defaults to the panel identity type `halogen::Admin`. What the panel builds itself it takes by type: `.renderer::<React>()`, `.resource::<OrderResource>()`, `.dashboard::<ShopDashboard>()`. A link into its pages is typed too, as `OrderResource::url(ResourcePage::Create)`. What may change between deployments, such as the path, the brand's URLs or the fonts, takes a string, so configuration can supply it. An application that serves several audiences runs [a panel for each](multiple-panels.md).

**It decides who enters.** `Panel::new` takes a policy method that reads the user and no record, such as `AdminPolicy::view_panel`, which lets Shop's whole team in. The panel asks it again on each request, so a user whose access is withdrawn is out at their next click. Each page then checks its own policy, as [Decide who may use a panel](../users-and-access/panel-access.md) describes.

**It keeps its own routes.** Its routes stay out of your application's `web` routes and pass through a middleware stack of the panel's own: encrypted cookies, the session, CSRF protection, the request's locale, Inertia, and a strict Content Security Policy. [How a panel handles a request](../core-concepts/request-lifecycle.md) follows one request through it.

**It checks itself as it boots.** As the application starts, the panel checks its resources, pages, clusters, navigation, theme, key bindings, stores and plugins, and fails with a list of every problem rather than serving a panel that would misbehave. [Boot checks and errors](../reference/boot-errors.md) lists them.

**It serves these kinds of page:**

| Page | Registered with | Is |
|---|---|---|
| A resource's pages | `resource::<OrderResource>()` | A model's list, create, edit and View pages ([Resources](../resources/index.md)) |
| A dashboard | `dashboard::<ShopDashboard>()` | Widgets on a grid, the home page when its slug is empty ([Dashboards and widgets](../dashboards-and-widgets/index.md)) |
| A schema page | `page::<SettingsPage>()` | A page laid out in Rust over your own data ([Build a page from fields, tables and widgets](schema-pages.md)) |
| A custom page | `custom_page::<ScanToShipPage>()` | A page your own component draws ([Build a page with your own components](custom-pages.md)) |
| The profile | `profile::<ProfilePage>()` | The user's own account page ([Profile and account page](../users-and-access/profile.md)) |

## The panel's options

| Area | Methods | Page |
|---|---|---|
| Identity and access | `new`, `id`, `path`, `domain`, `renderer` | [Run several panels](multiple-panels.md) |
| Accounts | `login`, `login_route_slug`, `login_rate_limit`, `without_login`, `password_reset`, `password_reset_pages`, `request_password_reset_route_slug`, `reset_password_route_slug`, `email_verification`, `email_change_verification`, `password_confirmation`, `registration`, `registration_route_slug`, `profile`, `multi_factor_authentication`, `social_login`, `impersonation`, `guest_access`, `without_revealable_passwords` | [Users and access](../users-and-access/index.md) |
| Tenants | `tenant`, `tenant_slug_attribute`, `tenant_route_prefix`, `tenant_domain`, `tenant_middleware`, `tenant_menu_items`, `without_tenant_menu`, `without_tenant_switcher`, `tenant_registration`, `tenant_profile`, `tenant_billing_provider`, `tenant_billing_route_slug`, `requires_tenant_subscription` | [Multi-tenancy](tenancy.md) |
| Pages | `resource`, `configured_resource`, `resource_create_page_redirect`, `resource_edit_page_redirect`, `dashboard`, `page`, `page_with`, `custom_page`, `custom_page_with`, `home_url`, `home_url_using` | This section |
| Navigation | `navigation_groups`, `navigation_item`, `navigation_using`, `top_navigation`, `without_navigation`, `without_topbar`, `sub_navigation_position` | [Organize the navigation](navigation.md) |
| User menu | `user_menu_items`, `user_menu_position`, `without_user_menu`, `user_name`, `user_avatar` | [Customize the user menu](user-menu.md) |
| Brand | `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest`, `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode`, `density`, `theme`, `icons` | [Brand a panel](branding.md) |
| Layout | `max_content_width`, `simple_page_max_content_width`, `sidebar` | [Set the layout](layout.md) |
| Keyboard | `global_search_key_bindings`, `global_search_debounce`, `without_global_search` | [Command palette and keyboard shortcuts](command-palette.md) |
| Errors | `error_notification`, `without_error_notifications`, `notifications_position`, `without_breadcrumbs` | [Error pages and breadcrumbs](errors-and-breadcrumbs.md) |
| Language and time | `locale`, `locale_using`, `translations`, `catalog`, `formatting_locale`, `formatting_locale_using`, `timezone`, `timezone_using` | [Translate a panel](languages.md), [Time zones and formatting](time-zones.md) |
| Requests and writes | `middleware`, `auth_middleware`, `content_security_policy`, `database_transactions`, `form_defaults`, `unsaved_changes_alerts`, `without_history_encryption`, `max_pending_upload_bytes`, `files_disk`, `allow_public_files_disk` | [Add middleware and change requests](middleware.md) |
| Notifications and realtime | `database_notifications`, `database_notifications_position`, `database_notifications_polling_interval`, `without_database_notifications_polling`, `broadcasting` | [Database notifications](../notifications/database.md), [Realtime and collaboration](../realtime-and-collaboration/index.md) |
| Shared data | `saved_views`, `activity_log`, `activity_log_page`, `activity_log_retention`, `discussions`, `discussion_mail`, `collaboration_drafts`, `collaboration_draft_retention` | [Save and share views](../tables/saved-views.md), [Keep an activity log](../realtime-and-collaboration/activity-log.md), [Discuss records and pages](../realtime-and-collaboration/discussions.md) |
| AI and APIs | `mcp`, `api`, `without_ui`, `assistant` | [Serve an MCP server](../ai-and-apis/mcp-server.md), [Serve an HTTP API](../ai-and-apis/http-api.md), [Add the in-panel assistant](../ai-and-apis/assistant.md) |
| Extensions | `asset_module`, `stylesheet`, `render_hook`, `render_hook_using`, `plugin`, `routes`, `authenticated_routes`, `boot_using` | [Extending Halogen](../extending/index.md) |
| Operations | `readiness_route`, `exports_retention` | [Deploy a panel](../production/deployment.md) |

docs.rs lists every method with its signature: [`Panel` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Panel.html).

## Guides

- [Build a page from fields, tables and widgets](schema-pages.md)
- [Build a page with your own components](custom-pages.md)
- [Organize the navigation](navigation.md)
- [Group resources in a cluster](clusters.md)
- [Customize the user menu](user-menu.md)
- [Brand a panel](branding.md)
- [Set the layout](layout.md)
- [Command palette and keyboard shortcuts](command-palette.md)
- [Error pages and breadcrumbs](errors-and-breadcrumbs.md)
- [Translate a panel](languages.md)
- [Time zones and formatting](time-zones.md)
- [Add middleware and change requests](middleware.md)
- [Run several panels](multiple-panels.md)
- [Multi-tenancy](tenancy.md)
- [Tenant switching, registration and profile](tenant-pages.md)
- [Serve tenants on their own domains](tenant-domains.md)
- [Require a subscription](tenant-billing.md)

## Reference and concepts

- [Colors](colors.md)
- [Icons](icons.md)
- [Accessibility](accessibility.md)
