---
title: Panel configuration
description: Find a Panel method, its default and the registrations it needs for pages, accounts, tenants and integrations.
type: reference
related:
  - panels/multiple-panels
  - panels/middleware
  - reference/boot-errors
  - testing/smoke-tests
prerequisites:
  - panels
filament: Panel configuration
---

Build a [panel](index.md) for one user model, then register it as a Laravel Rust service provider. The tables give the defaults before your application or its plugins configure the panel.

## Registration

Shop uses `AdminPolicy::view_panel` to decide who can enter. The renderer supplies the browser pages and their assets.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

In `src/app.rs`, Shop passes `admin::panel()` to `configure_with`, which registers it with `providers.add(panel)`. In [`Panel<U, P>`](https://docs.rs/halogen/latest/halogen/struct.Panel.html), `U` names the user model and `P` identifies the panel. `Panel<User>` uses `Admin` for `P`.

Chain the methods below on the builder. For time intervals, pass a `std::time::Duration` or a span such as `2.days()` with `laravel::time::ToSpan` in scope.

## Identity and destinations

| Method                            | Default                | Use it to                                                                                                                                       |
| --------------------------------- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `Panel::new`                      | Required               | Supply the [admission ability](../../users-and-access/index.md#panel-access). Use `any_user` to admit every authenticated user.                          |
| `id`                              | `Admin`                | [Distinguish panels](multiple-panels.md) before adding pages, plugins or boot callbacks.                                                        |
| `path`, `domain`                  | `/admin` on every host | Choose the URL prefix and optionally restrict the host.                                                                                         |
| `renderer`                        | None                   | Select the renderer for a panel with browser pages.                                                                                             |
| `authorize_with`                  | No override            | Answer an ability check before the [policy](../../users-and-access/policies.md) runs.                                                              |
| `resource`, `configured_resource` | None                   | Register a [resource](../resources/index.md) with its default configuration or a specific value.                                                |
| `resources_with`                  | No additions           | Add [actions, columns and filters](../resources/list-page.md#add-actions-and-columns-to-every-resource) after plugins register their resources. |
| `page`, `page_with`               | None                   | Register a [schema page](../pages/schema-pages.md), optionally changing its slug or navigation item.                                            |
| `custom_page`, `custom_page_with` | None                   | Register a [custom page](../pages/custom-pages.md) with its own defaults or panel-specific options.                                             |
| `dashboard`                       | None                   | Register a [dashboard](../../widgets/dashboards.md). An empty slug makes it the home page.                                                         |
| `widget`, `widget_with`           | None                   | Append a widget to the home dashboard and optionally configure its placement.                                                                   |
| `home_url`, `home_url_with`       | No override            | Send visits to the panel root to a fixed URL or one chosen for the user.                                                                        |
| `profile`                         | None                   | Put the user's [profile page](../../users-and-access/profile.md) in the account menu.                                                              |

A home dashboard and a home URL both claim the panel root. Choose one. Give each other destination a distinct slug outside the panel's reserved paths.

## Requests and writes

| Method                                                                         | Default                   | Effect                                                                                                                                                                                     |
| ------------------------------------------------------------------------------ | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `routes`, `authenticated_routes`                                               | No extra routes           | Mount public or protected routes under the panel path.                                                                                                                                     |
| `middleware`, `auth_middleware`                                                | Panel stack               | Add [middleware](middleware.md) to the browser stack or its authenticated routes.                                                                                                          |
| `on_boot`                                                                      | No callbacks              | Run after the panel passes its checks and its plugins boot.                                                                                                                                |
| `database_transactions`                                                        | Off                       | Wrap [writes and their hooks](../concepts/writes.md) in transactions.                                                                                                                      |
| `resource_create_page_redirect`, `resource_edit_page_redirect`                 | Both `RedirectPage::Edit` | Choose where a successful create or edit takes the user.                                                                                                                                   |
| `form_defaults`                                                                | Field defaults            | Apply [field settings](../forms/field-basics.md) across forms. A field's own settings win.                                                                                                 |
| `unsaved_changes_alerts`                                                       | Off                       | Warn users before they leave a changed form.                                                                                                                                               |
| `session_lock`, `session_lock_wait`                                            | 10 seconds each           | Set how long a writer holds the [session lock](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) and how long another writer waits.                                        |
| `without_session_lock`                                                         | Lock enabled              | Allow overlapping session writes.                                                                                                                                                          |
| `without_history_encryption`                                                   | History encrypted         | Store page data in browser history without encryption.                                                                                                                                     |
| `content_security_policy`                                                      | Panel sources             | Add allowed sources to a [policy directive](../deployment/csp.md).                                                                                                                         |
| `content_security_policy_report_to`, `content_security_policy_report_to_panel` | No reports                | Send [violation reports](../deployment/csp.md#collect-violation-reports) to a URL or to the panel.                                                                                         |
| `content_security_policy_report_only`                                          | Enforced                  | [Collect reports](../deployment/csp.md#roll-out-a-stricter-policy) without blocking requests.                                                                                              |
| `error_notification`, `without_error_notifications`                            | Catalog messages          | Customize an [error toast](errors.md) by status or disable error toasts. Field errors use `422`.                                                                                           |
| `ssr`                                                                          | Off                       | [Render on the server](../deployment/server-rendering.md) with a Node process.                                                                                                             |
| `readiness_route`                                                              | Off                       | Serve `GET {path}/ready` up to six times a minute. Expect `204` when ready or `503` on a failed check or during [maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance). |

To return staff to the list after either save, set both redirects to `RedirectPage::Index`. This example also enables transactions and warns about unsaved changes.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

A resource can override the destinations in `create_page_redirect` and `edit_page_redirect`. If the user can't open the chosen page, Halogen tries Edit, View and the list in order.

With `database_transactions` enabled, the panel also wraps each schema page submit, page action and custom page handler in a transaction. For a model resource, `database_transactions = false` on `#[halogen::resource]` opts out of the panel default. Version checks that lock a row and saves that settle uploads still need transactions. A rollback can't recall an email you've sent.

## Files

| Method                     | Default             | Scope                                                    |
| -------------------------- | ------------------- | -------------------------------------------------------- |
| `files_disk`               | Application default | Pending uploads and files from exports and imports       |
| `allow_public_files_disk`  | Private disks only  | Permit a public disk for those files                     |
| `max_pending_upload_bytes` | No total limit      | Bytes per user across uploads awaiting a save            |
| `exports_retention`        | 7 days              | Lifetime of export and import files, at least one second |

This panel keeps up to 64 MiB of pending uploads per user on `local`. Export and import files expire after two days.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

Each field's `max_size` and the limit of 60 uploads per user per minute still apply. Schedule `halogen:prune` to remove expired files. See [Files and retention](../deployment/files.md).

## Account flows

| Method                                                                | Default                             | Purpose                                                                                                                                    |
| --------------------------------------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `login`, `without_login`                                              | Built-in login                      | Use [your login page](../../users-and-access/login.md#customize-auth-pages) or send guests to the application's login.                              |
| `login_route_slug`                                                    | `login`                             | Set the login path segment.                                                                                                                |
| `login_rate_limit`                                                    | 5 failures per minute per network   | Limit [failed logins](../../users-and-access/login.md) across accounts.                                                                       |
| `timebox`                                                             | 500 ms                              | Set a [minimum response time](../../users-and-access/login.md#make-every-attempt-take-as-long) for unthrottled login and reset link requests. |
| `password_reset`, `password_reset_pages`                              | Off                                 | Enable [recovery](../../users-and-access/registration.md#password-reset) with built-in or custom pages.                                                    |
| `request_password_reset_route_slug`, `reset_password_route_slug`      | `forgot-password`, `reset-password` | Set the request and reset paths.                                                                                                           |
| `registration`, `registration_route_slug`                             | Off, `register`                     | Supply a [sign-up page](../../users-and-access/registration.md) and choose its path.                                                          |
| `email_verification`                                                  | Off                                 | Require a [verified address](../../users-and-access/registration.md#email-verification) to enter.                                                          |
| `email_change_verification`                                           | Off                                 | [Verify a replacement address](../../users-and-access/profile.md#email-change) before applying the change.                                            |
| `social_login`                                                        | Off                                 | Offer [provider logins](../../users-and-access/social-login.md) for a user model implementing `HasSocialLogin`.                               |
| `multi_factor_authentication`, `multi_factor_authentication_provider` | Off                                 | Configure [second factors](../../users-and-access/mfa.md) or add a provider. Register a profile for setup.                                    |
| `password_confirmation`                                               | 3 hours                             | Set the lifetime of a [confirmation](../../users-and-access/profile.md#password-confirmation).                                                        |
| `without_revealable_passwords`                                        | Reveal buttons shown                | Hide the buttons on account forms.                                                                                                         |
| `impersonation`                                                       | Off                                 | Let authorized users [act as another user](../../users-and-access/impersonation.md).                                                          |
| `guest_access`                                                        | Off                                 | Open [lists and View pages](../../users-and-access/authorization.md#guest-access) to guests where policies allow.                                           |

A network is one IPv4 address or an IPv6 `/64`. The login handler also limits each login on that network to five failures per minute. Raising `login_rate_limit` for a shared office leaves that second limit in place.

## Navigation and appearance

| Method                                                     | Default                                             | Controls                                                                                    |
| ---------------------------------------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `navigation_groups`, `navigation_group`, `navigation_item` | Resource and page items                             | [Group order and extra links](navigation.md)                                                |
| `navigation_with`                                          | Automatic navigation                                | A navigation tree for each user                                                             |
| `top_navigation`                                           | Sidebar                                             | Navigation in the top bar                                                                   |
| `without_navigation`, `without_topbar`                     | Both visible                                        | Hide navigation or the top bar. Keep at least one.                                          |
| `sidebar`                                                  | 16rem, 3rem collapsed, docked from `ScreenSize::Lg` | [Widths and collapse behavior](layout.md)                                                   |
| `sub_navigation_position`                                  | `SubNavigationPosition::Start`                      | [Cluster](clusters.md) and record navigation                                                |
| `without_breadcrumbs`                                      | Trails visible                                      | Hide [breadcrumbs and narrow back links](breadcrumbs.md).                                   |
| `user_menu_items`                                          | No extra items                                      | Groups of [account links and actions](user-menu.md)                                         |
| `user_name_with`, `user_avatar_with`                       | `name` or login, `avatar_url` or initials           | Display name and avatar URL                                                                 |
| `user_menu_position`, `without_user_menu`                  | `UserMenuPosition::Topbar`                          | Move the menu to the sidebar or hide it.                                                    |
| `max_content_width`                                        | `Width::SevenExtraLarge` (80rem)                    | Page content width                                                                          |
| `simple_page_max_content_width`                            | `Width::Small` (24rem)                              | Login and recovery page width                                                               |
| `brand_name`                                               | `APP_NAME`                                          | [Branding](branding.md) and browser titles                                                  |
| `brand_logo`, `dark_mode_brand_logo`                       | Brand name and monogram                             | Regular and dark mode images                                                                |
| `brand_logo_height`, `brand_logo_collapsed`                | `1.5rem`, monogram                                  | Logo height and collapsed image                                                             |
| `favicon`, `touch_icon`, `theme_color`                     | None                                                | Browser tab, home screen icon and browser color                                             |
| `manifest`                                                 | Off                                                 | Web app manifest at `{panel}/manifest.webmanifest`                                          |
| `colors`                                                   | Theme palette                                       | [Semantic colors](colors.md)                                                                |
| `icons`, `icon_set`                                        | Lucide                                              | [Icon overrides](icons.md) and [packaged sets](icons.md#icon-sets). Explicit overrides win. |
| `font`, `mono_font`, `serif_font`                          | Inter, JetBrains Mono, system serif                 | Typefaces                                                                                   |
| `density`                                                  | `Density::Comfortable`                              | Spacing in forms and lists                                                                  |
| `default_theme_mode`                                       | `ThemeMode::System`                                 | Appearance before a user makes a choice                                                     |
| `without_theme_switcher`                                   | Switcher visible                                    | Hide the user's theme choice.                                                               |
| `without_dark_mode`, `force_dark_mode`                     | Both modes available                                | Fix the panel to light or dark mode.                                                        |
| `environment_indicator`, `environment_indicator_with`      | Off                                                 | [Badge and line](branding.md#mark-the-environment) that name the environment                |

## Language and formatting

| Method                                        | Default                 | Controls                                                                                                         |
| --------------------------------------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `locale`, `locale_with`                       | `en`                    | [Interface language](languages.md) and request-specific selection                                                |
| `locales`, `on_locale_changed`                | No switcher             | Menu choices and a callback to save the selection                                                                |
| `preferred_locale_with`                       | Request or job locale   | Recipient's language for [notifications](../notifications/database.md#send-a-notification-to-a-user)             |
| `translations`                                | English and Vietnamese  | Overrides and additional languages for Halogen messages                                                          |
| `catalog`, `catalog_translations`             | No application catalogs | Typed labels and [translations of catalog keys](languages.md#register-every-used-catalog)                        |
| `content_locale`                              | None                    | A [language and label](../forms/translatable-fields.md#name-the-panels-content-locales) for translatable content |
| `translation_driver`                          | None                    | [Storage](../forms/translatable-fields.md#write-a-driver) for translatable values                                |
| `timezone`, `timezone_with`                   | UTC                     | [IANA time zone](time-zones.md) for the panel or user                                                            |
| `formatting_locale`, `formatting_locale_with` | Request language        | Number, currency and date conventions                                                                            |

## Tenants

| Method                                                 | Default              | Controls                                                    |
| ------------------------------------------------------ | -------------------- | ----------------------------------------------------------- |
| `tenant`                                               | Off                  | [Tenant model and membership](../../users-and-access/tenancy.md#set-up)         |
| `tenant_slug_attribute`, `tenant_route_prefix`         | Route key, no prefix | Tenant column in the path and an optional segment before it |
| `tenant_domain`                                        | Path routing         | [A host per tenant](../../users-and-access/tenant-pages.md#domains)                  |
| `tenant_middleware`                                    | No extra layers      | Middleware after membership checks                          |
| `tenant_menu_items`                                    | No extra items       | [Tenant links and actions](../../users-and-access/tenant-pages.md)      |
| `without_tenant_switcher`, `without_tenant_menu`       | Both visible         | Hide the tenant list or the entire menu.                    |
| `tenant_registration`, `tenant_profile`                | None                 | Pages for creating and editing tenants                      |
| `tenant_billing_provider`, `tenant_billing_route_slug` | None, `billing`      | [Billing provider](../../users-and-access/tenant-pages.md#billing) and route segment |
| `requires_tenant_subscription`                         | Off                  | Require a subscription to use tenant pages and writes.      |

Declare [ownership or sharing](../../users-and-access/tenancy.md#ownership) for each model resource. Tenant panels reject guest access. If you choose `tenant_domain`, omit both path settings, `tenant_slug_attribute` and `tenant_route_prefix`.

## Registered features and extensions

| Method                                                                              | Default                     | Registration                                                                                                                    |
| ----------------------------------------------------------------------------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `database_notifications`                                                            | Off                         | [Notification store and bell](../notifications/database.md)                                                                     |
| `database_notifications_polling_interval`, `without_database_notifications_polling` | 30 seconds                  | Refresh the unread count on a timer or only on page visits.                                                                     |
| `database_notifications_position`, `notifications_position`                         | Top bar, bottom end         | Bell and toast placement                                                                                                        |
| `activity_log`, `activity_log_page`                                                 | Off                         | [Activity store](../resources/activity-log.md) and the ability to open its page                                                 |
| `activity_log_retention`                                                            | Indefinite                  | Age at which entries qualify for pruning                                                                                        |
| `discussions`, `discussion_mail`                                                    | Off                         | [Discussion store](../realtime/discussions.md) and reasons to send mail. Register database notifications first.                 |
| `saved_views`                                                                       | Off                         | [Saved list queries](../tables/saved-views.md)                                                                                  |
| `collaboration_drafts`, `collaboration_draft_retention`                             | Off, 30 days                | [Collaborative drafts](../realtime/collaborative-editing.md) and their idle lifetime                                            |
| `broadcasting`                                                                      | Off                         | [Realtime updates](../realtime/set-up.md)                                                                                       |
| `global_search_debounce`, `global_search_key_bindings`                              | 500 ms, `Cmd+K` or `Ctrl+K` | [Palette](command-palette.md) delay and shortcuts                                                                               |
| `global_search_provider`, `without_global_search`                                   | Resource search             | Add a [search provider](../resources/global-search.md) or disable global search.                                                |
| `access_tokens`, `oauth`                                                            | Off                         | [Personal tokens](../integrations/access.md) and the [OAuth server](../integrations/oauth.md)                                   |
| `dynamic_client_registration`                                                       | Off                         | Let [OAuth clients register](../integrations/oauth.md#identify-the-client). Requires `oauth`.                                   |
| `mcp`, `api`                                                                        | Off                         | [MCP server](../integrations/mcp-server.md) and [HTTP API](../integrations/http-api.md)                                         |
| `without_ui`                                                                        | Browser UI enabled          | Serve MCP or the API without a renderer or browser pages.                                                                       |
| `action`                                                                            | None                        | [Panel action without a record](../integrations/http-api.md#run-an-action-on-no-record). Expose it through MCP or the HTTP API. |
| `assistant`, `conversations`                                                        | Off                         | [Assistant](../integrations/assistant.md) and its required conversation store                                                   |
| `screens`                                                                           | Off                         | [Saved screens](../integrations/screens.md) for an enabled assistant                                                            |
| `asset_module`, `stylesheet`                                                        | None                        | [Application components and styles](../extending/asset-modules.md)                                                              |
| `theme`, `theme_preset`                                                             | Renderer stylesheet         | [Panel theme and packaged presets](../extending/themes.md)                                                                      |
| `render_hook`, `render_hook_with`                                                   | None                        | Components at [layout hooks](../extending/render-hooks.md)                                                                      |
| `plugin`, `plugin_with`                                                             | None                        | [Plugins](../plugins/build.md) with default or explicit settings                                                                |

Both MCP and the HTTP API need a credential source. To enable OAuth, call `Panel::oauth` with the client model, as in `.oauth::<OauthClient>()`. The [store derive](../reference/server-api.md#the-stores) supplies both required traits.

## Boot failures

Call `halogen::testing::assert_panel_boots(&panel)` in a test to catch conflicting paths, missing registrations and incompatible settings together. Start with the owner named in each message. [Boot errors](../reference/boot-errors.md) groups the diagnostics by declaration and shows how to fix them.

## See also

- **Explanation** [Follow a panel request](../concepts/request-lifecycle.md)
- **How-to** [Add middleware](middleware.md)
- **How-to** [Register several panels](multiple-panels.md)
- **Testing** [Smoke-test a panel](../testing/smoke-tests.md)
