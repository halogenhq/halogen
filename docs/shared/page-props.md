---
title: Page Props
description: Resolve an Inertia component, read the shared shell and merge props that arrive on separate visits.
type: reference
related:
  - shared/schema
  - shared/records
  - shared/routes
  - shared/broadcasts
---

Dispatch on `component`. Read the panel and the page's data from `props`. Keep Inertia's `url`, `version` and other visit metadata on the envelope.

## Page components

Prefix each name with `Halogen/`. The [page definitions](https://github.com/halogenhq/halogen/blob/main/contract/v1/pages.schema.json) list every required, optional and nullable prop by component.

| Component | What to draw |
|---|---|
| `Auth/Login`, `Auth/Register`, `Auth/RequestPasswordReset`, `Auth/ResetPassword` | Render `form` and submit to `url`. Offer `socialProviders`, `passkeyLoginUrl`, `registrationUrl` and `requestPasswordResetUrl` when present. Check `isExpired` before a reset. |
| `Auth/EmailVerificationPrompt`, `Auth/ConfirmPassword` | Show `email` for verification. For confirmation read `providers`, `hasPassword`, `hasRecovery` and `cancelUrl`. |
| `Auth/MultiFactorChallenge`, `Auth/SetUpRequiredMultiFactorAuthentication` | Challenge with `provider` from `providers`. Check `isLoggedIn` and `hasRecovery`. Setup reads `multiFactorAuthentication`. |
| `Dashboard`, `Error` | A dashboard can have only shared props. Errors carry `error`. |
| `Pages/Show` | Use `page`, `formActions`, file and entry URLs, header and footer widgets. |
| `Resources/Index`, `Activity/Index` | Read `records`, `can` and `query` together. Resource lists also report `canCreate`. |
| `Resources/Create`, `Resources/Edit` | Initialize choices from `optionLabels` and render `formActions`. Edit supplies `record`. |
| `Resources/View`, `Resources/Related` | Display the record with its entries and managers, or the named `relation`. |
| `Screens/Index`, `Screens/Show` | List `screens` or draw `view` with `saved` or `source`. |

An Edit or View page opened from a list asks for `recordNavigation` after it shows: its neighbours and place in [that list](records.md#links-to-a-lists-records), or `null` for a list the user can't open.

Resolve a host page by its registered name. Pass `props` to the content. The layout takes `title`, `maxContentWidth`, `breadcrumbs`, `headerActions`, `actionStates` and `actionBadges`.

### OAuth consent [#oauth-authorize]

`Halogen/OAuth/Authorize` identifies the `client`, `server` and `redirectUri`. Show `scopes` and `resources` with `selectedResources`. Use `tenantOptions` with `selectedTenants` when present. Empty selections leave access unrestricted within the granted scopes. For `isStepUp`, ask only for additional access. POST `request`, `allow`, `scopes`, `resources` and `tenants` to `url`.

## Shared props

[SharedProps](https://github.com/halogenhq/halogen/blob/main/contract/v1/shared.schema.json) requires `panel` and `auth`. Read `panel.path`, `brandName`, `loginField`, `locale`, `catalogUrl`, `timezone`, `formattingLocale`, `sidebar` and `density`. A signed-in `auth.user` has `id`, `name`, nullable `email` and nullable `avatarUrl`. During impersonation offer `auth.impersonation.stopUrl`.

## Loading modes

Merge partial responses by Inertia's delivery metadata. Keep a missing prop where the visit reuses it. Apply explicit `null` to clear a value.

| Delivery | Props and timing |
|---|---|
| Once | Reuse `resource`, navigation, `creatableResources` and `userMenu` while their keys match. |
| On demand | Ask for `navigationBadges`, `tenants`, `renderHookProps`, `databaseNotifications`, `recordModal` or lazy section data when displayed. |
| Deferred | Reserve space for `tabCounts`, `actionBadges`, manager and sub-navigation badges. A lazy list waits for records, query, row permissions and actions, `filterIndicators` and `searchCapped` too. |
| Live | Refresh `queuedRuns` and `unreadDatabaseNotificationsCount` on user events. A null count hides the bell. |
| Independent | Load `widget:{name}` by placement and replace `relationManager:{relation}` as a unit when its tab loads. |

Reserve space for `countBadge` actions until `actionBadges` arrives. Fall back to the fixed `badge` when its name is missing.

`pageSummaries` follows the rows. Request `allSummaries` in the `summaries` group after search, filter or tab changes. Hide stale totals while waiting.

[Record reads](routes.md#record-reads) return JSON separately from page visits.
