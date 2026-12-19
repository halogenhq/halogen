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

A [panel](index.md) is a Laravel for Rust service provider that `Panel<U, P>` builds, where `U` is the user model and `P` the type that names the panel. Each table below lists a group of `Panel`'s methods, the value that applies until you call one, and the guide that covers it.

## Registration

Shop's smallest `panel()` admits the users that `AdminPolicy::view_panel` allows and draws its pages with the React renderer.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

`src/app.rs` registers it with `providers.add(admin::panel())`. Every other method chains onto `Panel::new` and returns the panel. The [`Panel` API](https://docs.rs/halogen/latest/halogen/struct.Panel.html) has each signature and bound.

A method that takes a length of time takes `impl Into<laravel::time::ZonedDateTimeArithmetic>`: a `Span` such as `2.days()`, with `laravel::time::ToSpan` in scope, or a `std::time::Duration`.

## Identity and destinations

| Method | Default | What you set |
|---|---|---|
| `new` | Required | The [admission ability](../users-and-access/panel-access.md), or `any_user` |
| `id` | `Admin` | The [panel's ID type](multiple-panels.md), called before any page, plugin or boot callback |
| `path`, `domain` | `/admin`, every host | The mount path, and a host that the panel answers on alone |
| `renderer` | None | The renderer that draws the pages, which a panel with pages needs |
| `authorize_with` | No hook | An answer ahead of each [policy check](../users-and-access/policies.md) |
| `resource`, `configured_resource` | None | A [resource](../resources/index.md), with its default configuration or a given one |
| `resources_with` | No additions | [Actions, columns and filters](../resources/list-page.md#add-actions-and-columns-to-every-resource) on every resource, at boot |
| `page`, `page_with` | None | A [schema page](../pages/schema-pages.md), with this panel's slug and item |
| `custom_page`, `custom_page_with` | None | A [custom page](../pages/custom-pages.md), with this panel's slug and item |
| `dashboard` | None | A [dashboard](../widgets/dashboards.md), the home page when its slug is empty |
| `widget`, `widget_with` | None | A widget on the home dashboard, after its own, with its options |
| `home_url`, `home_url_with` | No override | A fixed or per-user destination for the panel's root and its logo |
| `profile` | None | The user's [account page](../users-and-access/profile.md), first in the user menu |

One thing owns the panel's root: a home dashboard or a home URL, never both. The boot also refuses two pages or resources at one slug, and a slug that is one of the panel's own paths, such as `login`.

## Requests and writes

| Method | Default | What you set |
|---|---|---|
| `middleware`, `auth_middleware` | No additions | Layers for [every route, or the logged-in users' routes](middleware.md) |
| `routes`, `authenticated_routes` | No additions | Routes under the panel's path, for everyone or for its users alone |
| `on_boot` | No callback | Work after the boot check and the plugins' boot, which reads the panel's getters |
| `database_transactions` | Off | [A transaction around each write](../concepts/writes.md) |
| `resource_create_page_redirect`, `resource_edit_page_redirect` | `RedirectPage::Edit` for both | Where a Create or Edit page goes after saving |
| `unsaved_changes_alerts` | Off | A warning before leaving a changed form |
| `form_defaults` | `FormDefaults::new()` | Defaults of every [field](../forms/field-basics.md), which a field's own setters override |
| `without_history_encryption` | Encrypted | Plain pages in the browser's history, for a panel served over HTTP |
| `content_security_policy` | The panel's own sources | [Sources to allow](../deployment/csp.md) in a directive, added to the earlier calls' |
| `content_security_policy_report_to`, `content_security_policy_report_to_panel` | No reports | [Where browsers report violations](../deployment/csp.md#collect-violation-reports) |
| `content_security_policy_report_only` | Enforced | [Reports without blocking](../deployment/csp.md#roll-out-a-stricter-policy) |
| `session_lock`, `session_lock_wait` | 10 seconds each | [How long a write holds and waits for the session's lock](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) |
| `without_session_lock` | Locked | Overlapping writes in one session |
| `ssr` | Off | [Rendering on the server](../deployment/server-rendering.md), with a Node process beside the application |
| `readiness_route` | Off | `GET {path}/ready`, `204` or `503` from `halogen:doctor`'s checks, six requests a minute, `503` during [maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) |
| `error_notification` | The catalog's words | The [toast of a failed request](errors.md) with a given status |
| `without_error_notifications` | Toasts on | Failed requests rendered as they would be without the panel |

This `panel()` turns transactions and unsaved-change alerts on, and sends users to the list after both a create and a save.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

A resource overrides the redirects with its own hooks, and its transactions with `#[halogen::resource(.., database_transactions = false)]`. With transactions on, a schema page's submit, each page's header actions and a custom page's handlers run in one too. An update that carries its version holds its row lock in a transaction, and a save with file fields settles its files in one, whatever the panel sets. A rollback leaves an email sent or a job dispatched in place.

## Files

| Method | Default | What you set |
|---|---|---|
| `files_disk` | The application's default disk | The private disk of pending uploads and of exports' and imports' files |
| `allow_public_files_disk` | Public disks refused | A public disk for those files |
| `max_pending_upload_bytes` | No cap | The bytes of one user's uploads that no save has taken yet |
| `exports_retention` | 7 days | How long exports' and imports' files stay downloadable, a second at least |

Shop keeps its files on the `local` disk, caps a user's pending uploads at 64 MiB and keeps generated files for two days.

::include[../../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/3]{meta='title="src/admin/mod.rs"'}

Each field's `max_size` and the throttle of 60 uploads a minute per user still apply. A retention of months or years counts from the moment the panel builds. `halogen:prune` deletes expired files once you schedule it: [Files and retention](../deployment/files.md) covers it, with disk visibility and expired downloads.

## Account flows

| Method | Default | What you set |
|---|---|---|
| `login`, `without_login` | The panel's login page | [Your own login page, or the application's](../users-and-access/customize-auth-pages.md) |
| `login_route_slug` | `login` | The login page's segment |
| `login_rate_limit` | Five failures a minute per IP address | The [login throttle](../users-and-access/login.md) |
| `timebox` | 500 milliseconds | [The least time a login or reset request takes](../users-and-access/login.md#make-every-attempt-take-as-long) |
| `password_reset`, `password_reset_pages` | Off | [Password recovery](../users-and-access/password-reset.md), with the panel's pages or yours |
| `request_password_reset_route_slug`, `reset_password_route_slug` | `forgot-password`, `reset-password` | The recovery pages' segments |
| `registration`, `registration_route_slug` | Off, `register` | The [sign-up page](../users-and-access/registration.md) and its segment |
| `email_verification` | Off | [Verified addresses](../users-and-access/email-verification.md) before the panel opens |
| `email_change_verification` | Off | [A verified new address](../users-and-access/email-change.md) before a change applies |
| `social_login` | Off | [Login buttons of OAuth providers](../users-and-access/social-login.md) |
| `multi_factor_authentication`, `multi_factor_authentication_provider` | Off | [Second factors](../users-and-access/mfa.md), and a provider of a plugin's |
| `password_confirmation` | 3 hours | [How long a password confirmation lasts](../users-and-access/password-confirmation.md) |
| `impersonation` | Off | [Acting as another user](../users-and-access/impersonation.md) |
| `guest_access` | Off | [Lists and View pages for guests](../users-and-access/guest-access.md) |
| `without_revealable_passwords` | Reveal buttons shown | Password inputs without a reveal button |

Each flow compiles only when the user model implements its trait, such as `HasSocialLogin` for `social_login`. The boot refuses multi-factor authentication without a `profile`, guest access in a panel with tenants, and a resource or page at an account page's segment, such as `sign-in` after `login_route_slug("sign-in")`.

## Navigation and appearance

| Method | Default | What you set |
|---|---|---|
| `navigation_groups`, `navigation_group`, `navigation_item` | Items of the resources and pages | [Groups and extra items](navigation.md) |
| `navigation_with` | The panel's navigation | A navigation built for each user |
| `top_navigation` | Sidebar | The navigation in the top bar |
| `without_navigation`, `without_topbar` | Both shown | A panel without one of them |
| `sidebar` | 16rem, 3rem collapsed to icons, docked from `ScreenSize::Lg` | [Its widths and how it collapses](layout.md) |
| `sub_navigation_position` | `SubNavigationPosition::Start` | Where [a cluster's](clusters.md) and a record's sub-navigation shows |
| `without_breadcrumbs` | Shown | Pages without [breadcrumbs](breadcrumbs.md) |
| `user_menu_items` | No additions | [Groups of user menu items](user-menu.md) |
| `user_name_with`, `user_avatar_with` | The `name` attribute or the login, the `avatar_url` attribute or initials | The user menu's name and avatar |
| `user_menu_position`, `without_user_menu` | `UserMenuPosition::Topbar` | The menu at the sidebar's foot, or none |
| `max_content_width` | `Width::SevenExtraLarge`, 80rem | The pages' widest content |
| `simple_page_max_content_width` | `Width::Small`, 24rem | The login pages' widest content |
| `brand_name` | `APP_NAME` | The [panel's name](branding.md) in the sidebar and page titles |
| `brand_logo`, `dark_mode_brand_logo` | The brand name with its monogram, the same logo in dark mode | A logo, and another for dark mode |
| `brand_logo_height`, `brand_logo_collapsed` | `1.5rem`, the monogram | The logo's height, and the image of the collapsed sidebar |
| `favicon`, `touch_icon`, `theme_color` | None | The tab's icon, the home screen's icon and the browser's chrome color |
| `manifest` | Off | A web app manifest at `{panel}/manifest.webmanifest` |
| `colors`, `icons` | The theme's palette and Lucide | [Brand colors](colors.md) and [replaced icons](icons.md) |
| `icon_set` | None | A crate's [icon set](icons.md#icon-sets), under the panel's own `icons` |
| `font`, `mono_font`, `serif_font` | Inter, JetBrains Mono, the system's serif | The fonts |
| `density` | `Density::Comfortable` | The room that controls, rows and sections take |
| `default_theme_mode` | `ThemeMode::System` | The theme of a user who hasn't chosen one |
| `without_theme_switcher` | Shown | No theme choice in the user menu |
| `without_dark_mode`, `force_dark_mode` | Both modes | Light or dark pages alone |

## Language and formatting

| Method | Default | What you set |
|---|---|---|
| `locale`, `locale_with` | `en`, or the user menu's choice | [The interface's language](languages.md), fixed or per request |
| `locales`, `on_locale_changed` | No choice | Languages in the user menu, and where a user's choice is saved |
| `preferred_locale_with` | The request's or the job's locale | A user's language for the [notifications](../notifications/database.md#send-a-notification-to-a-user) sent to them |
| `translations`, `catalog` | Halogen's English and Vietnamese, no catalog of yours | Halogen's messages reworded or in another language, and your typed labels |
| `catalog_translations` | The catalog's own messages | A catalog's messages in another locale, such as a [plugin's](languages.md#register-every-used-catalog) |
| `content_locale` | None | A [content locale](../forms/translatable-fields.md#name-the-panels-content-locales) of translatable fields, with its label |
| `translation_driver` | None | The [driver](../forms/translatable-fields.md#write-a-driver) that reads and writes translatable values |
| `timezone`, `timezone_with` | UTC | [An IANA zone](time-zones.md), fixed or per user |
| `formatting_locale`, `formatting_locale_with` | The request's language | The conventions of numbers, money and dates, fixed or per request |

## Tenants

| Method | Default | What you set |
|---|---|---|
| `tenant` | Off | [The tenant model and membership](../tenancy/set-up.md) |
| `tenant_slug_attribute`, `tenant_route_prefix` | The route key, no prefix | The column in a tenant's URL, and a segment before it |
| `tenant_domain` | Paths | [A host for each tenant](../tenancy/domains.md) |
| `tenant_middleware` | None | Layers after the membership check |
| `tenant_menu_items` | No additions | [Links and actions in the tenant menu](../tenancy/tenant-pages.md) |
| `without_tenant_switcher`, `without_tenant_menu` | Both shown | A menu without the other tenants, or no menu |
| `tenant_registration`, `tenant_profile` | None | The pages that create and edit a tenant |
| `tenant_billing_provider`, `tenant_billing_route_slug` | None, `billing` | [Billing](../tenancy/billing.md) and its page's segment |
| `requires_tenant_subscription` | Off | A subscription before a tenant's pages and writes |

Each resource over a model declares [whom its records belong to](../tenancy/ownership.md). The boot refuses `tenant_domain` beside `tenant_slug_attribute` or `tenant_route_prefix`, which shape a path that a domain doesn't have.

## Registered features and extensions

| Method | Default | What you set |
|---|---|---|
| `database_notifications` | Off | [The notification store](../notifications/database.md) and the bell |
| `database_notifications_polling_interval`, `without_database_notifications_polling` | Every 30 seconds | How often the bell reloads its count, or only with each page |
| `database_notifications_position`, `notifications_position` | The top bar, the bottom end | Where the bell and the toasts show |
| `activity_log`, `activity_log_page` | Off | [The activity log and its page](../resources/activity-log.md) |
| `activity_log_retention` | Forever | How long entries stay, counted back from each prune |
| `discussions`, `discussion_mail` | Off | [Discussions](../realtime/discussions.md) and their emails |
| `saved_views` | Off | [Saved views of the lists](../tables/saved-views.md) |
| `collaboration_drafts`, `collaboration_draft_retention` | Off, 30 days | [Drafts of collaborative fields](../realtime/collaborative-editing.md) and how long an idle one stays |
| `broadcasting` | Off | [Writes broadcast to other browsers](../realtime/set-up.md) |
| `global_search_debounce`, `global_search_key_bindings` | 500 milliseconds, `Cmd+K` and `Ctrl+K` | [The palette's delay and shortcuts](command-palette.md) |
| `global_search_provider`, `without_global_search` | No provider, records searched | Another [source of results](../resources/global-search.md), or no record search |
| `access_tokens`, `oauth` | Off | [Personal access tokens](../integrations/access.md) and the [OAuth server](../integrations/oauth.md) |
| `dynamic_client_registration` | Off | [Clients that register themselves](../integrations/oauth.md#identify-the-client), beside `oauth` |
| `mcp`, `api`, `without_ui` | Pages alone | An [MCP server](../integrations/mcp-server.md) or an [HTTP API](../integrations/http-api.md), with or without pages |
| `action` | None | [An action on no record](../integrations/http-api.md#run-an-action-on-no-record) for the API or the MCP server |
| `assistant`, `conversations` | Off | The [assistant](../integrations/assistant.md) and the store of its conversations, which it requires |
| `screens` | Off | The assistant's [saved screens](../integrations/screens.md) |
| `asset_module`, `stylesheet` | None | [Your components and stylesheets](../extending/asset-modules.md) |
| `theme`, `theme_preset` | The renderer's stylesheet | [Your theme or a crate's](../extending/themes.md) |
| `render_hook`, `render_hook_with` | None | [Components in the layout's hooks](../extending/render-hooks.md) |
| `plugin`, `plugin_with` | None | [Plugins](../plugins/build.md), with their defaults or given settings |

## Boot failures

`halogen::testing::assert_panel_boots` runs the panel's boot check in a test. The check reports every problem at once: a missing registration, a route that two declarations claim, settings that contradict each other. [Boot errors](../reference/boot-errors.md) quotes each message with its fix.

## See also

- **Explanation** [How a panel handles a request](../concepts/request-lifecycle.md)
- **How-to** [Add panel middleware](middleware.md)
- **How-to** [Run several panels](multiple-panels.md)
- **Testing** [Smoke tests](../testing/smoke-tests.md)
