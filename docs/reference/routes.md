---
title: Routes and query strings
description: Panel endpoints, middleware, throttles, query-string parameters and the rule that names the URLs' segments.
type: reference
related:
  - core-concepts/request-lifecycle
  - panels/middleware
  - resources/linking
  - ai-and-apis/http-api-reference
---

Panel routes use the panel path, `/admin` in Shop, with an optional host restriction from `Panel::domain`.

In the tables, `{panel}` is the panel path, `{resource}` a resource slug and `{key}` a record route key. Shop orders use their `number`; products use their `slug`. Feature-specific routes require the corresponding panel feature. Collections take the plural, as Laravel's resource routes do: `exports`, `imports`, `saved-views`.

## How names become URLs

Every slug and ID in a URL derives from a name you declare, by one rule that Halogen applies in every language it runs in, unless you declare the slug or ID yourself:

| Segment | Derived from | Example | Declared with |
|---|---|---|---|
| `{resource}` | The model's name, its last word in the plural | `OrderItem` → `order-items` | `slug = ".."` on `#[halogen::resource]` |
| `{page}` | The page's type without `Page` | `StockReportPage` → `stock-report` | `slug = ".."` on `#[halogen::page]` |
| `{cluster}` | The cluster's type without `Cluster` | `CatalogCluster` → `catalog` | `slug = ".."` on `#[halogen::cluster]` |
| `{action}` | The action's type | `MarkAsShipped` → `mark-as-shipped` | `#[action(id = "..")]` beside `#[derive(halogen::Action)]` |
| `{widget}` | The widget's type | `RevenuePerWeek` → `revenue-per-week` | `#[widget(name = "..")]` beside `#[derive(Widget)]` |

The name splits into words before each capital that follows a lowercase letter or a digit. A run of capitals is one word, its last capital starting the next word when a lowercase letter follows, so `HttpLog` and `HTTPLog` both give `http-log`, and a digit joins the word before it, so `Top10Product` gives `top10-product`. The words are joined by dashes in lowercase. A resource's plural follows English: `Person` gives `people`, and an uncountable word such as `media` keeps its form.

Each slug and ID is in kebab case: words of lowercase ASCII letters and digits joined by single dashes. A declared resource slug, page slug, cluster slug, action ID or widget name that isn't fails to compile, as does a derived one from a name with letters outside ASCII, which then declares its own. The `SLUG` you write on a custom page or a dashboard is checked as the panel boots, and a slug outside kebab case or one that two resources, pages or clusters share prevents the boot.

The parts of a page that you name by their label alone take their key from the label by the same rule: a tab's key in `tab`, a wizard step's in `step`, a relation group's name in `relation`, a lazy section's key in the `lazyEntries` prop, and the name of a URL action, a client action or a notification action. **Pricing & inventory** gives `pricing-inventory`, and **Open original URL** gives `open-original-url`. A capital inside a word starts another, so **GitHub** gives `git-hub`.

## The middleware stack

Browser routes use Halogen's own stack. Assets, readiness probes, CSP reports and bearer endpoints use separate stacks.

| Layer | Does |
|---|---|
| Compression | Brotli or gzip, as the browser accepts |
| `EncryptCookies` | Encrypts the panel's cookies, apart from the theme's, the color scheme's and the sidebar's, which the browser writes |
| `StartSession` | The session |
| `SetLocale` | The request's locale, from `Panel::locale` or `locale_with` |
| `HandleAppearance` | The light, dark or system theme |
| `HandleInertiaRequests` | The shared props, the asset version and the `noindex, nofollow` head |
| `PageExpired` | A toast, rather than an error page, for an expired CSRF token |
| `Panel::middleware` | Your middleware for the whole panel |

Authenticated routes add `Authenticate` and `Panel::auth_middleware`. Their gates check email verification, the second-factor challenge, required second-factor setup and password confirmation. Routes needed to complete a gate are exempt from that gate.

Tenant routes add `IdentifyTenant`, `tenant_middleware` and subscription checks where required. Guest auth pages use `RedirectIfAuthenticated`. Validating writes use `HandlePrecognitiveRequests`. [Add middleware and change requests](../panels/middleware.md) explains placement; [How a panel handles a request](../core-concepts/request-lifecycle.md) explains the lifecycle.

## Assets and probes

These routes do not start a session:

| Method | Path | Does |
|---|---|---|
| `GET` | `/vendor/halogen-{renderer}/{path}` | The renderer's embedded bundle, such as `/vendor/halogen-react/app.js`, compressed, at the app's root |
| `POST` | `{panel}/csp-reports` | The browsers' [Content Security Policy](../production/csp.md) reports, when the panel receives them. 60 a minute, 64 KB each. |
| `GET` | `{panel}/ready` | With `Panel::readiness_route()`, `204` when [`halogen:doctor`](commands.md#halogendoctor)'s checks pass and `503` when they don't. 6 a minute. |

`GET {panel}/manifest.webmanifest` uses the browser stack, although browsers fetch it without cookies. It returns `404` unless `.manifest()` is enabled.

## Login and account pages

Authentication paths use the default slugs shown here unless configured otherwise. Guest pages redirect authenticated users. The second-factor challenge also accepts a user whose password passed before login completes.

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
| `GET` | `{panel}/multi-factor-authentication/app/create` | Prepares an authenticator app |
| `POST`, `DELETE` | `{panel}/multi-factor-authentication/app` | Enables or removes the app |
| `POST` | `{panel}/multi-factor-authentication/app/recovery-codes` | Regenerates recovery codes |
| `POST`, `DELETE` | `{panel}/multi-factor-authentication/email` | Enables or removes email authentication |
| `POST` | `{panel}/multi-factor-authentication/email/codes` | Sends a setup code |
| `GET` | `{panel}/multi-factor-authentication/passkeys/create` | Prepares passkey registration |
| `POST` | `{panel}/multi-factor-authentication/passkeys` | Registers a passkey |
| `DELETE` | `{panel}/multi-factor-authentication/passkeys/{id}` | Removes a passkey |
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
| `GET`, `POST` | `{panel}/{page}/discussion` | Reads or posts to a page's [discussion](../realtime-and-collaboration/discussions.md) |
| `GET` | `{panel}/{page}/discussion/mentions` | Finds users to mention |
| `PATCH`, `DELETE` | `{panel}/{page}/discussion/{message}` | Edits or deletes a message |
| `GET` | `{panel}/{cluster}` | A [cluster](../panels/clusters.md), which leads to its first member |

A cluster prefixes its member resources, for example `{panel}/catalog/products`. The home dashboard uses `{panel}/actions/{action}` and `{panel}/fields/{field}/options` for actions and filter options.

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
| `GET`, `POST` | `{panel}/{resource}/fields/{field}/option-form` | A select's create option form and save |
| `GET`, `PATCH` | `{panel}/{resource}/fields/{field}/option-form/{key}` | A select's edit option form and save |
| `GET` | `{panel}/{resource}/fields/{field}/mentions` | A rich editor's mentions |
| `GET`, `POST` | `{panel}/{resource}/fields/{field}/blocks/{block}` | A rich editor's custom block form and preview of submitted values |
| `POST` | `{panel}/{resource}/fields/{field}/blocks/{block}/preview` | A stored block's preview |
| `GET` | `{panel}/{resource}/filters/{filter}/options` | A select filter's options |
| `POST` | `{panel}/{resource}/exports` | Starts an [export](../resources/exports.md). 10 a minute. |
| `GET` | `{panel}/{resource}/exports/{file}` | A queued export's file |
| `GET` | `{panel}/{resource}/exports/streams/{token}` | A streamed CSV export, by its signed link |
| `POST` | `{panel}/{resource}/imports` | Starts an [import](../resources/imports.md). 5 a minute. |
| `GET` | `{panel}/{resource}/imports/example` | The example CSV |
| `GET` | `{panel}/{resource}/imports/{import}/failures` | The rows an import failed on |
| `GET` | `{panel}/{resource}/action-downloads/{token}` | An action's download, by its signed link |
| `POST` | `{panel}/{resource}/saved-views` | Creates a user's [saved view](../tables/saved-views.md) |
| `PATCH`, `DELETE` | `{panel}/{resource}/saved-views/{id}` | Updates or deletes a saved view |
| `GET`, `POST` | `{panel}/{resource}/{key}/fields/{field}/collaboration` | A [collaborative field](../realtime-and-collaboration/collaborative-editing.md)'s updates |
| `GET`, `POST` | `{panel}/{resource}/{key}/discussion` | Reads or posts to a record's discussion |
| `GET` | `{panel}/{resource}/{key}/discussion/mentions` | Finds users to mention |
| `PATCH`, `DELETE` | `{panel}/{resource}/{key}/discussion/{message}` | Edits or deletes a message |

[Relation managers](../resources/relation-managers.md), [record pages](../resources/record-pages.md) and [nested resources](../resources/nested-resources.md) use the parent record path:

| Method | Path | Does |
|---|---|---|
| `POST` | `{panel}/{resource}/{key}/relations/{relation}` | Creates a related record |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/relations/{relation}/{related}` | Edits one |
| `POST` | `{panel}/{resource}/{key}/relations/{relation}/{related}/actions/{action}`, `…/relations/{relation}/bulk-actions/{action}` | A manager's row and bulk actions |
| `POST` | `{panel}/{resource}/{key}/relations/{relation}/actions/{action}` | Attaches or associates |
| `GET` | `{panel}/{resource}/{key}/relations/{relation}/fields/{field}/options`, `…/actions/{action}/fields/{field}/options` | A manager's select options |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/{page}` | A record page or a relation page, and its save |
| `GET`, `POST` | `{panel}/{resource}/{key}/{page}` | A nested resource's list and store |
| `GET` | `{panel}/{resource}/{key}/{page}/create` | A nested resource's create page |
| `GET`, `PATCH` | `{panel}/{resource}/{key}/{page}/{record}` | A nested record's View page and save |
| `GET` | `{panel}/{resource}/{key}/{page}/{record}/edit` | A nested record's edit page |
| `POST` | `{panel}/{resource}/{key}/{page}/{record}/actions/{action}` | A nested record's action |

Signed export streams and action downloads remain directly below the panel or tenant prefix. A clustered resource is one encoded resource segment in these routes, such as `catalog%2Fproducts`.

## Under a tenant

[Tenant panels](../panels/tenancy.md) put pages and resources below `{panel}/{tenant}`, for example `/admin/north-shop/orders`. `tenant_route_prefix` adds a path prefix; [tenant domains](../panels/tenant-domains.md) instead place the panel path on each tenant's host.

Login and tenant registration stay outside the tenant. Account endpoints, logout and second-factor management also have tenant-path registrations so forms can submit under their page's path.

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
| `GET` | `{panel}/screens/preview`, `{panel}/screens/{id}` | An assistant-composed screen |
| `POST` | `{panel}/assistant` | The [assistant](../ai-and-apis/assistant.md)'s message stream |
| `GET`, `POST`, `PATCH`, `DELETE` | `{panel}/api/…` | The [HTTP API](../ai-and-apis/http-api-reference.md), with its OpenAPI document at `{panel}/api/openapi.json` |

Account credentials use authenticated browser routes:

| Method | Path | Operation |
|---|---|---|
| `POST` | `{panel}/access-tokens` | Creates a personal token and returns its secret once |
| `DELETE` | `{panel}/access-tokens/{id}` | Revokes the user's token |
| `DELETE` | `{panel}/ai-clients/{id}` | Revokes a connected client's access |
| `DELETE` | `{panel}/{resource}/{key}/access-tokens/{id}` | Revokes a user's token under `revoke_ai_access` authorization |
| `DELETE` | `{panel}/{resource}/{key}/ai-clients/{id}` | Revokes a user's connected client under `revoke_ai_access` authorization |

Dynamic client registration requires `.dynamic_client_registration()`. [OAuth](../ai-and-apis/oauth.md) describes consent and token handling. [HTTP API reference](../ai-and-apis/http-api-reference.md) lists API requests and responses.

## Throttles

Limits are per minute. A throttled request returns `429`.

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

MCP requests permit 600 per minute and a 4 MB body. Metadata endpoints permit 60 per minute. OAuth token and revocation endpoints permit 60 per minute; dynamic client registration permits 10. OAuth request bodies are limited to 64 KB.

`login_rate_limit(..)` configures login limits. An action can declare `.rate_limit(..)`; see [Limit how often an action runs](../actions/rate-limits.md).

## A list's query string

List-query state is encoded in the URL. The server accepts only searches, sorts and filters the table declares. Empty values clear controls where supported; `group=` explicitly removes grouping.

| Key | Example | Does |
|---|---|---|
| `search` | `search=aria` | The search, at most 1,000 characters, split into words when there are at most 50; longer searches match as one phrase |
| `search_columns[col]` | `search_columns[email]=olivia` | A column searched on its own |
| `sort` | `sort=-placed_at,number` | Up to 5 sort levels; `-` sorts from the highest value down. A level the table doesn't offer is dropped. |
| `group` | `group=status`, `group=-status` | The group the rows are kept together by; an empty `group=` lists them ungrouped |
| `tab` | `tab=pending` | The open tab |
| `filter[name]` | `filter[status]=shipped` | A filter's value |
| `filter[name][]` | `filter[status][]=pending&filter[status][]=processing` | A filter of several values, at most 1,000 |
| `filter[name][key]` | `filter[placed_at][from]=2026-11-01` | A filter whose form has fields |
| `filter[builder][..]` | | The [query builder](../tables/query-builder.md)'s rules, at most 100, nested at most 5 deep |
| `page` | `page=3` | The page |
| `per_page` | `per_page=50` | The page size, one of the table's options. An unlisted size uses the default, initially 10; the initial options are 10, 25, 50 and 100. |
| `cursor` | `cursor=eyJ…` | The page of a cursor-paginated table |
| `total` | `total=320` | The count the list already made, which the next pages carry so it isn't counted again |

Tables sharing a page use separate prefixes: `orders[search]=10263` for a relation manager and `recent-orders[page]=2` for a widget, under the widget's name.

## Other query strings

| Where | Key | Does |
|---|---|---|
| A [simple resource](../resources/simple-resources.md)'s list | `create=1`, `edit={key}` | Opens the create or edit modal, so a reload or a link opens it again |
| A create page | `fill[column]` | Starts a field with a value, as `fill[customer_id]=12`. A value for a field the user may not see or change is ignored. |
| A form or an infolist with [tabs](../forms/tabs.md) | `tab` | The open tab, by its label's key, as `tab=pricing` |
| A form in a [wizard](../forms/wizard.md) | `step` | The open step, by its label's key, as `step=review` |
| An edit or View page with [relation managers](../resources/relation-managers.md) | `relation` | The open manager's tab, by its relation's name or its group's, as `relation=orders` |
| A dashboard | `filters[name]` | The [dashboard's filters](../dashboards-and-widgets/dashboards.md), as `filters[from]=2026-11-01` |
| A chart widget | `{widget}[filter]` | The chart's choice, as `revenue-per-week[filter]=quarter` |
| The global search | `search` | What the user typed |

The AI access dialog uses `new_token=1` when resuming after password confirmation. `ResourcePage` and `url(..)` construct resource links; [Link to a resource's pages](../resources/linking.md) covers route keys and filled forms.
