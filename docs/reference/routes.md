---
title: Routes and query strings
description: Every route a panel registers, the middleware and throttles in front of them, and the query string that a list, a form and a dashboard read.
type: reference
related:
  - core-concepts/request-lifecycle
  - panels/middleware
  - resources/linking
  - ai-and-apis/http-api-reference
---

A panel registers its routes under its path, `/admin` for Shop, on `APP_URL`'s host or the host its `domain` names. `{panel}` below is that path, `{resource}` a resource's slug, such as `orders`, and `{key}` a record's route key, such as an order's `number` or a product's `slug`. Segments are kebab-case, as Laravel's resource routes are. A route that a feature adds exists only while the panel has that feature.

## The middleware stack

Every route under `{panel}` runs Halogen's own stack, never your app's `web` group:

| Layer | Does |
|---|---|
| Compression | Brotli or gzip, as the browser accepts |
| `EncryptCookies` | Encrypts the panel's cookies, apart from the theme's, the color scheme's and the sidebar's, which the browser writes |
| `StartSession` | The session |
| `SetLocale` | The request's locale, from `Panel::locale` or `locale_using` |
| `HandleAppearance` | The light, dark or system theme |
| `HandleInertiaRequests` | The shared props, the asset version and the `noindex, nofollow` head |
| `PageExpired` | A toast, rather than an error page, for an expired CSRF token |
| `Panel::middleware` | Your middleware for the whole panel |

Logged-in routes add `Authenticate` and your `Panel::auth_middleware`, then the gates: `RequireVerifiedEmail`, `RequireMultiFactorChallenge`, `EnsureMultiFactorAuthenticationIsEnabled` and `RequirePasswordConfirmation`. Routes under a tenant add `IdentifyTenant`, your `tenant_middleware` and, with billing, `RequireTenantSubscription`. Guest pages run `RedirectIfAuthenticated`. Writes that validate as the user types run `HandlePrecognitiveRequests`. See [Add middleware and change requests](../panels/middleware.md).

## Assets and probes

These answer without a session:

| Method | Path | Does |
|---|---|---|
| `GET` | `/vendor/halogen-{renderer}/{path}` | The renderer's embedded bundle, such as `/vendor/halogen-react/app.js`, compressed, at the app's root |
| `POST` | `{panel}/csp-reports` | The browsers' [Content Security Policy](../production/csp.md) reports, when the panel receives them. 60 a minute, 64 KB each. |
| `GET` | `{panel}/ready` | With `Panel::readiness_route()`, `204` when [`halogen:doctor`](commands.md#halogendoctor)'s checks pass and `503` when they don't. 6 a minute. |
| `GET` | `{panel}/manifest.webmanifest` | The web app manifest |

## Login and account pages

The login pages answer guests; a logged-in user is sent on to the panel. Their slugs are the defaults below unless the panel sets others.

| Method | Path | Does |
|---|---|---|
| `GET`, `POST` | `{panel}/login` | The [login page](../users-and-access/auth-pages.md) and its submit |
| `GET`, `POST` | `{panel}/forgot-password` | Asks for a reset link |
| `GET` | `{panel}/reset-password/{token}` | The reset form the link opens |
| `POST` | `{panel}/reset-password` | Sets the new password |
| `GET`, `POST` | `{panel}/register` | [Registration](../users-and-access/registration.md) |
| `GET` | `{panel}/auth/{provider}/redirect`, `{panel}/auth/{provider}/callback` | [Social login](../users-and-access/social-login.md) |
| `GET` | `{panel}/email-change/revert` | The old address's link that keeps it |
| `POST` | `{panel}/logout` | Logs out |
| `GET`, `POST` | `{panel}/verify-email` | The verification prompt, and a new link |
| `DELETE` | `{panel}/impersonation` | Stops [impersonating](../users-and-access/impersonation.md) |
| `GET`, `POST` | `{panel}/multi-factor-authentication/challenge` | The second step of a login; `POST …/challenge/codes` mails a sign-in code |
| `GET` | `{panel}/multi-factor-authentication/set-up` | Where a user whom the panel requires a second factor of sets one up |
| `GET`, `POST`, `DELETE` | `{panel}/multi-factor-authentication/app`, `…/app/create`, `…/app/recovery-codes` | An authenticator app, and its recovery codes |
| `POST`, `DELETE` | `{panel}/multi-factor-authentication/email`, `…/email/codes` | Codes by email |
| `GET`, `POST`, `DELETE` | `{panel}/multi-factor-authentication/passkeys`, `…/passkeys/create`, `…/passkeys/{id}` | Passkeys |
| `GET`, `POST` | `{panel}/confirm-password` | [Password confirmation](../users-and-access/password-confirmation.md); `POST …/codes` mails a code |
| `GET` | `{panel}/email-change/verify` | The new address's link, which makes it the user's |
| `GET` | `{panel}/impersonation/{user}` | Starts impersonating, from the action's signed link |
| `PUT` | `{panel}/password` | Changes the password from the profile |

## The panel's own routes

| Method | Path | Does |
|---|---|---|
| `GET` | `{panel}` | The home [dashboard](../dashboards-and-widgets/dashboards.md) |
| `POST` | `{panel}/uploads` | A [file upload](../forms/file-upload.md), which returns a token for the save |
| `DELETE` | `{panel}/queued-runs/{id}` | Cancels a [queued action](../actions/queued-actions.md) |
| `POST` | `{panel}/user-menu/actions/{action}` | A [user menu](../panels/user-menu.md) action |
| `PATCH`, `DELETE` | `{panel}/database-notifications`, `{panel}/database-notifications/{id}` | Marks [notifications](../notifications/database.md) read, or deletes them |
| `GET` | `{panel}/global-search?search=…` | The [global search](../resources/global-search.md)'s results |
| `GET` | `{panel}/activity` | The [activity log](../realtime-and-collaboration/activity-log.md)'s page |
| `POST` | `{panel}/broadcasting/auth` | Authorizes the browser's [realtime](../realtime-and-collaboration/set-up.md) channels |

## Pages, dashboards and clusters

| Method | Path | Does |
|---|---|---|
| `GET` | `{panel}/{page}` | A [schema page](../panels/schema-pages.md) or a [custom page](../panels/custom-pages.md) |
| `PATCH` | `{panel}/{page}` | A schema page's submit |
| `POST` | `{panel}/{page}/actions/{action}` | A header action of a page or a dashboard |
| `POST` | `{panel}/{page}/form-actions/{action}` | A form action of a schema page that submits |
| `POST` | `{panel}/{page}/{handler}` | A custom page's handler, such as `{panel}/stock-report/restock` |
| `GET` | `{panel}/{dashboard}` | A dashboard at a slug of its own |
| `GET` | `{panel}/{dashboard}/fields/{field}/options` | A relationship select's options among a dashboard's filters |
| `GET`, `POST`, `PATCH`, `DELETE` | `{panel}/{page}/discussion`, `…/discussion/mentions`, `…/discussion/{message}` | A page's [discussion](../realtime-and-collaboration/discussions.md) |
| `GET` | `{panel}/{cluster}` | A [cluster](../panels/clusters.md), which leads to its first member |

A cluster's resources answer under its prefix, as `{panel}/catalog/products`.

## A resource's routes

| Method | Path | Does |
|---|---|---|
| `GET` | `{panel}/{resource}` | The list |
| `GET` | `{panel}/{resource}/create` | The create page |
| `POST` | `{panel}/{resource}` | Creates a record |
| `GET` | `{panel}/{resource}/{key}` | The View page |
| `GET` | `{panel}/{resource}/{key}/edit` | The edit page |
| `PATCH` | `{panel}/{resource}/{key}` | Saves a record |
| `PATCH` | `{panel}/{resource}/{key}/columns/{column}` | An [editable cell](../tables/editable-cells.md)'s write |
| `POST` | `{panel}/{resource}/{key}/actions/{action}` | A record action, such as `…/10263/actions/mark-as-shipped`. The built-in delete is `…/actions/delete`. |
| `POST` | `{panel}/{resource}/bulk-actions/{action}` | A bulk action on the selected records |
| `POST` | `{panel}/{resource}/actions/{action}` | A resource action, which runs on no record |
| `POST`, `DELETE` | `{panel}/{resource}/undo/{id}` | [Undoes](../actions/undo.md) a run, or lets the undo go |
| `POST` | `{panel}/{resource}/form-state` | A [live field](../forms/live-fields.md)'s round trip |
| `POST` | `{panel}/{resource}/form-actions/{action}` | A [form action](../forms/form-actions.md) |
| `GET` | `{panel}/{resource}/fields/{field}/options` | A relationship select's options, searched on the server |
| `GET`, `POST`, `PATCH` | `{panel}/{resource}/fields/{field}/option-form`, `…/option-form/{key}` | A select's create and edit option forms |
| `GET` | `{panel}/{resource}/fields/{field}/mentions` | A rich editor's mentions |
| `GET`, `POST` | `{panel}/{resource}/fields/{field}/blocks/{block}`, `…/blocks/{block}/preview` | A rich editor's custom block form and preview |
| `GET` | `{panel}/{resource}/filters/{filter}/options` | A select filter's options |
| `POST` | `{panel}/{resource}/exports` | Starts an [export](../resources/exports.md). 10 a minute. |
| `GET` | `{panel}/{resource}/exports/{file}` | A queued export's file |
| `GET` | `{panel}/{resource}/exports/streams/{token}` | A streamed CSV export, by its signed link |
| `POST` | `{panel}/{resource}/import` | Starts an [import](../resources/imports.md). 5 a minute. |
| `GET` | `{panel}/{resource}/import/example` | The example CSV |
| `GET` | `{panel}/{resource}/imports/{import}/failures` | The rows an import failed on |
| `GET` | `{panel}/{resource}/action-downloads/{token}` | An action's download, by its signed link |
| `POST`, `PATCH`, `DELETE` | `{panel}/{resource}/saved-views`, `…/saved-views/{id}` | A user's [saved views](../tables/saved-views.md) |
| `GET`, `POST` | `{panel}/{resource}/{key}/fields/{field}/collaboration` | A [collaborative field](../realtime-and-collaboration/collaborative-editing.md)'s updates |
| `GET`, `POST`, `PATCH`, `DELETE` | `{panel}/{resource}/{key}/discussion`, `…/discussion/mentions`, `…/discussion/{message}` | A record's discussion |

A record's [relation managers](../resources/relation-managers.md), [record pages](../resources/record-pages.md) and [nested resources](../resources/nested-resources.md) answer under the record:

| Method | Path | Does |
|---|---|---|
| `POST` | `{panel}/{resource}/{key}/relations/{relation}` | Creates a related record |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/relations/{relation}/{related}` | Edits one |
| `POST` | `{panel}/{resource}/{key}/relations/{relation}/{related}/actions/{action}`, `…/relations/{relation}/bulk-actions/{action}` | A manager's row and bulk actions |
| `POST` | `{panel}/{resource}/{key}/relations/{relation}/actions/{action}` | Attaches or associates |
| `GET` | `{panel}/{resource}/{key}/relations/{relation}/fields/{field}/options`, `…/actions/{action}/fields/{field}/options` | A manager's select options |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/{page}` | A record page or a relation page, and its save |
| `GET`, `POST` | `{panel}/{resource}/{key}/{page}`, `…/{page}/create` | A nested resource's list, create page and store |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/{page}/{record}`, `…/{record}/edit` | A nested record's View page, edit page and save |
| `POST` | `{panel}/{resource}/{key}/{page}/{record}/actions/{action}` | A nested record's action |

## Under a tenant

In a panel with [tenants](../panels/tenancy.md), the pages and resources answer under `{panel}/{tenant}`, such as `/admin/north-shop/orders`, or under the prefix `tenant_route_prefix` sets, or at the panel's path on the tenant's own host with a [tenant domain](../panels/tenant-domains.md). The login pages, the user's account routes and the tenant registration page stay outside any tenant. A tenant adds:

| Method | Path | Does |
|---|---|---|
| `GET` | `{panel}/{tenant}` | The tenant's home |
| `POST` | `{panel}/{tenant}/tenant-menu/actions/{action}` | A tenant menu action |
| `GET` | `{panel}/{tenant}/billing` | The [billing page](../panels/tenant-billing.md), at `tenant_billing_route_slug` |
| `POST` | `{panel}/{tenant}/broadcasting/auth` | The tenant's realtime channels |

## AI and API routes

| Method | Path | Does |
|---|---|---|
| `POST` | `{panel}/mcp`, `{panel}/{tenant}/mcp` | The panel's [MCP server](../ai-and-apis/mcp-server.md), outside the session, by bearer token |
| `GET` | `/.well-known/oauth-protected-resource{panel}/mcp` | The server's protected resource metadata |
| `GET` | `/.well-known/oauth-authorization-server{panel}` | The [OAuth server](../ai-and-apis/oauth.md)'s metadata |
| `GET`, `POST` | `{panel}/oauth/authorize` | The consent screen |
| `POST` | `{panel}/oauth/token`, `{panel}/oauth/register`, `{panel}/oauth/revoke` | Tokens, client registration and revocation |
| `POST` | `{panel}/assistant` | The [assistant](../ai-and-apis/assistant.md)'s message stream |
| `GET`, `POST`, `PATCH`, `DELETE` | `{panel}/api/…` | The [HTTP API](../ai-and-apis/http-api-reference.md), with its OpenAPI document at `{panel}/api/openapi.json` |

## Throttles

Each write that a guest or a script could repeat has a limit per minute. Over it, the panel answers `429` and the page says how long to wait.

| Route | Limit a minute |
|---|---|
| Login, social login | 5 |
| Password reset request, reset | 2 per address |
| Registration | 2 per address, 2 per login |
| Verification email | 2 |
| Email change | 6 |
| Multi-factor challenge, password confirmation, current password | 5 |
| Sign-in code by email | 2 |
| Uploads | 60 |
| Global search | 60 |
| Live validation and live fields | 60 |
| Export start | 10 |
| Import start | 5 |
| Impersonation start | 6 |
| Discussion messages | 30 |

`login_rate_limit(..)` changes the login's limit. An action's `rate_limit(..)` sets its own; see [Limit how often an action runs](../actions/rate-limits.md).

## A list's query string

A list keeps its whole state in its URL, so a link to it reopens the same view. The server reads only what the table offers and ignores unknown keys and empty values.

| Key | Example | Does |
|---|---|---|
| `search` | `search=aria` | The search, at most 1,000 characters, split into at most 50 words |
| `search_columns[col]` | `search_columns[email]=olivia` | A column searched on its own |
| `sort` | `sort=-placed_at,number` | Up to 5 sort levels; `-` sorts from the highest value down. A level the table doesn't offer is dropped. |
| `group` | `group=status`, `group=-status` | The group the rows are kept together by; an empty `group=` lists them ungrouped |
| `tab` | `tab=pending` | The open tab |
| `filter[name]` | `filter[status]=shipped` | A filter's value |
| `filter[name][]` | `filter[status][]=pending&filter[status][]=processing` | A filter of several values, at most 1,000 |
| `filter[name][key]` | `filter[placed_at][from]=2026-11-01` | A filter whose form has fields |
| `filter[builder][..]` | | The [query builder](../tables/query-builder.md)'s rules, at most 100, nested at most 5 deep |
| `page` | `page=3` | The page |
| `per_page` | `per_page=50` | The page size, one of the table's options |
| `cursor` | `cursor=eyJ…` | The page of a cursor-paginated table |
| `total` | `total=320` | The count the list already made, which the next pages carry so it isn't counted again |

Each table on a page keeps its keys apart under a prefix. A relation manager's are under its relation, as `orders[search]=10263` on a customer's page, and a table widget's under the widget's name, as `recent-orders[page]=2`.

## Other query strings

| Where | Key | Does |
|---|---|---|
| A [simple resource](../resources/simple-resources.md)'s list | `create=1`, `edit={key}` | Opens the create or edit modal, so a reload or a link opens it again |
| A create page | `fill[column]` | Starts a field with a value, as `fill[customer_id]=12`. A value for a field the user may not see or change is ignored. |
| A dashboard | `filters[name]` | The [dashboard's filters](../dashboards-and-widgets/dashboards.md), as `filters[from]=2026-11-01` |
| A chart widget | `{widget}[filter]` | The chart's choice, as `revenue-per-week[filter]=quarter` |
| The global search | `search` | What the user typed |

`ResourcePage` and `url(..)` build these links for you; see [Link to a resource's pages](../resources/linking.md).

## See also

- Concept: [How a panel handles a request](../core-concepts/request-lifecycle.md)
- How-to: [Link to a resource's pages](../resources/linking.md)
- How-to: [Add middleware and change requests](../panels/middleware.md)
- Reference: [HTTP API reference](../ai-and-apis/http-api-reference.md)
