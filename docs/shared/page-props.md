---
title: Page Props
description: Find the pages that a renderer draws, the props of each one, and when those props arrive.
---

## Introduction

Every page of a panel is an [Inertia](https://inertiajs.com) page. Its `component` says which page to draw, and its `props` hold the data. The other keys, such as `url` and `version`, belong to Inertia, so let your adapter read them.

Some props are the same on every page, such as the menu. Others belong to one page, such as the rows of a list. This page lists both. The contract has the full definitions, in [shared.schema.json](https://github.com/halogenhq/halogen/blob/main/contract/v1/shared.schema.json) and [pages.schema.json](https://github.com/halogenhq/halogen/blob/main/contract/v1/pages.schema.json).

## Shared props

Every page has two props: `panel` and `auth`. A guest on the login page receives them too:

```json
{
  "panel": {
    "path": "/admin",
    "brandName": "Shop",
    "loginField": "email",
    "locale": "en",
    "catalogUrl": "/admin/lang/en.js?id=3f2a9c41d07be586",
    "formattingLocale": "en",
    "timezone": "UTC",
    "sidebar": {},
    "density": "comfortable"
  },
  "auth": { "user": null }
}
```

These parts of `panel` are always there:

| Key | Holds |
|---|---|
| `path` | Where the panel's URLs start. In a panel with tenants, it includes the tenant. |
| `brandName` | The name of the panel, for the sidebar and the page titles. |
| `loginField` | The attribute that a user logs in with, such as `email`. |
| `locale`, `catalogUrl` | The language of the text, and the file with its [messages](catalog-and-icons.md). |
| `idleTimeout`, `reportsActivity` | The seconds before an [idle user](renderer-contract.md#when-the-user-is-idle) is logged out, and whether to report what the user does. |
| `loginSecondsLeft` | The seconds before the [login ends](renderer-contract.md#when-the-user-is-idle), whatever the user does. |
| `formattingLocale`, `timezone` | How to write numbers and dates. They may differ from the browser's. |
| `sidebar` | How the sidebar collapses, how wide it is, and whether this user has collapsed it. |
| `density` | `comfortable`, or `compact` for smaller rows and controls. |

The other parts only appear when the panel uses them. They hold the menu, the logo, the search, the bell, the languages, and flags such as `withoutTopbar`.

### The user

`auth.user` is `null` for a guest. Otherwise it has an `id`, a `name`, an `email` and an `avatarUrl`. The last two may be `null`.

If an admin is using the panel as another user, `auth.impersonation` has a `stopUrl`. Offer a button that sends a `DELETE` request to it.

### The data of render hooks

`pageHookProps` holds the data that the server loaded for the [render hooks](renderer-contract.md#render-hooks) above the page's content, by their `propsKey`. It is missing if the panel has no such hook.

## Account pages

These pages are for logging in and for confirming who the user is. Their names start with `Halogen/Auth/`:

| Component | What to draw |
|---|---|
| `Login` | The `form`, which posts to `url`. Both are missing if the panel takes no password. Add links to `registrationUrl` and `requestPasswordResetUrl`, a button for each of `socialProviders`, and a passkey button if there is a `passkeyLoginUrl`. With `idleTimeout`, say that the user [was idle](renderer-contract.md#when-the-user-is-idle) for that many seconds. With `hasExpired`, say that the login reached its time limit. |
| `Register`, `RequestPasswordReset` | The `form`, and a link back to `loginUrl`. |
| `ResetPassword` | The `form`, sent with the `token`. If `isExpired` is `true`, offer `requestPasswordResetUrl` instead. |
| `EmailVerificationPrompt` | A message that names the `email` address, with a button to send the link again. |
| `MultiFactorChallenge` | The second step of the login, for the current `provider`. |
| `SetUpRequiredMultiFactorAuthentication` | The ways to turn on a second factor, from `multiFactorAuthentication`. Show **Continue** once there is a `continueUrl`. |
| `ConfirmPassword` | A request to confirm who the user is, before an important action. |

A guest sees the login, the registration and the two pages for a forgotten password. `EmailVerificationPrompt`, `SetUpRequiredMultiFactorAuthentication` and `ConfirmPassword` are for a user who has logged in. `MultiFactorChallenge` may appear to both.

`continueUrl` is missing or `null` until the user has turned on a second factor.

`MultiFactorChallenge` and `ConfirmPassword` share a few props:

- `providers` lists the second factors that the user has. If there are several, let them choose.
- `hasRecovery` says whether they may use a recovery code.
- `resendUrl` is there when the provider sends its codes, for example by email.
- `passkeyOptions` is there when the provider is a passkey. Pass it to the browser.

On the challenge, `isLoggedIn` says whether to offer **Log out** or a link back to `loginUrl`. On the confirmation, `hasPassword` says whether to ask for a password when there is no second factor. If the user has neither, offer to log in again. `cancelUrl` leads back to the page they came from.

The dialog over an action asks the same question with the same props. The [renderer contract](renderer-contract.md#confirming-the-user) says how it reads them.

## Pages of the panel [#page-components]

The names in this table start with `Halogen/`:

| Component | What to draw |
|---|---|
| `Dashboard` | The widgets of `dashboard`, with its `filters` and their `filterErrors`. A panel without widgets sends only the shared props. |
| `Pages/Show` | A `page` that the developer built from fields, with its `record`, `formActions` and `table`. The profile is one, and has `isProfile`. Leave out the section that changes the password if `withoutPasswordLogin` is `true`. |
| `Resources/Index` | A list: the `records`, what the user may do with them in `can`, and the `query` that found them. `canCreate` shows the create button. |
| `Resources/Create` | An empty form, with `formActions`. |
| `Resources/Edit` | The form with its `record`, whose `$version` a save [sends back](routes.md#versions), and the tabs of `relationManagers` below it. |
| `Resources/View` | The entries of a `record`, and its timeline if `hasActivity` is `true`. |
| `Resources/Related` | One `relation` of a record, on a page of its own. |
| `Activity/Index` | The activity log, which is a list like the others. Show an export button if its table has an `exporter`. |
| `Screens/Index` | The `screens` that the assistant built and a user saved. |
| `Screens/Show` | One screen in `view`. It has `saved` if the panel keeps it, or else the `source` to save it from. |
| `Error` | The `status` and the `message` of `error`. |

Many of these pages have more in common:

- `headerActions`, `headerWidgets` and `footerWidgets` go around the content.
- `actionStates` says what each action is for this user. Hide an action that has no state. Show a disabled one with its reason.
- `optionLabels` holds the labels of the values that relationship fields have chosen, so a select shows a name and not an ID.
- `fileUrls`, `downloadUrls` and `fileDetails` hold the [links and the details of files](records-and-queries.md#files), and `entryUrls` the links of entries.
- `heading` replaces the title at the top, and `breadcrumbs` and `subNavigation` go around it.

If an Edit or View page was opened from a list, its URL has a `list`. Ask for `recordNavigation` once the page shows. It leads to the [previous and next record](records-and-queries.md#links-to-a-lists-records). A resource may turn this off, and then has `withoutRecordNavigation`.

### Pages of applications and plugins

A page may have a name that doesn't start with `Halogen/`. A developer wrote it, and registered it in an [asset module](element-contract.md#asset-module-contract). Give its component the `props` of the page.

The panel still draws the header. It uses `title`, `maxContentWidth`, `breadcrumbs`, `headerActions`, `actionStates` and `actionBadges`.

### The consent page of an AI client [#oauth-authorize]

When an AI client asks for access to the panel, the user sees `Halogen/OAuth/Authorize`. Show who asks, in `client`, and what for, in `scopes`. Also show the `server` and the `redirectUri`, so the user can check them.

The client writes its own `clientUri`. Link to it only if it's at the client's `host`, which `clientSite` of `@halogenhq/core/ai-access` checks for you.

The user may limit the client:

- `resources` lists the resources that they may choose, and `selectedResources` the ones to start with.
- `tenantOptions` lists their tenants, and `selectedTenants` the ones to start with.

If the user chooses no resource or tenant, the client may use all of them within its scopes. Say so on the page. If `isStepUp` is `true`, the client already has some access, so only ask about what it adds.

Send the answer to `url` with a `POST` request. It holds `request`, `allow`, `scopes`, `resources` and `tenants`.

## When the props arrive

Not every prop is in the first answer. The server leaves some out, so the page shows sooner. Inertia describes this in the page itself, and your adapter merges the answers. You decide what to show in the meantime.

A prop that is missing doesn't mean that its value is gone. Keep what you have. If the value is `null`, it is empty.

### Props that are sent once

The menu, the user menu, `creatableResources` and `resource` rarely change. The server sends them on the first visit, and Inertia keeps them for the pages that follow. It sends them again when their key changes.

### Props that load after the page

These props arrive in a second request, which Inertia sends by itself. Leave room for them, so the page doesn't jump:

- `tabCounts`, `actionBadges`, `relationManagerBadges` and `subNavigationBadges`
- `allSummaries`, which holds the totals of every row that matches
- Everything about the rows, in a table that loads lazily: `records`, `can`, `query`, `recordActions`, `pageSummaries`, `filterIndicators`, `filterForms` and `searchCapped`

An action with `countBadge` has its number in `actionBadges`. If its name isn't there once the prop arrives, use its fixed `badge`.

`allSummaries` belongs to the group named `summaries`. Ask for it again when the search, the filters or the tab change, and hide the old totals while you wait.

`pageSummaries` holds the totals of the rows on this page. It always comes with the rows, so in most tables it is in the first answer.

### Props that you ask for

Ask for these with a partial visit when you need them:

| Prop | Ask for it when |
|---|---|
| `navigationBadges` | The page shows, if the panel has `hasNavigationBadges`. |
| `tenants` | The user opens the menu of tenants. |
| `databaseNotifications` | The user opens the bell. |
| `renderHookProps` | A [render hook](../customization/render-hooks.md) with a `propsKey` shows, unless its data is in `pageHookProps`. |
| `recordModal` | A modal that creates or edits a record opens, in a resource without pages for this. |
| `recordNavigation` | The page of a record shows, if its URL has a `list`. |
| `lazyEntries`, `lazyStates` | A lazy section or the rows with lazy columns come into view. |
| `activity` | The timeline of a record comes into view. |

If the URL of the list already has `?create=1` or `?edit={key}`, `recordModal` is in the first answer. Open the modal at once.

### Props that follow events

In a panel with [broadcasts](broadcasts.md), Inertia reloads `queuedRuns` and `unreadDatabaseNotificationsCount` when an event for this user arrives. If the count is `null`, the server couldn't read it, so hide the bell.

A run in `queuedRuns` has `isWaiting` while no worker has taken its first job, and has no `progress` yet. In debug mode, `workerCommand` holds the command of a worker for its queue.

A table, a widget and a discussion may have a `pollingInterval`. Use it while [the socket isn't open](broadcasts.md#when-the-socket-is-lost), or if the page has no live prop for them.

### Props with a name of their own

Each widget has a prop, `widget:` followed by its name. Each table of related records has one too, such as `relationManager:items`. They load on their own, so one slow widget doesn't hold up the others. If a widget fails, Inertia lists its prop in `rescuedProps`. In debug mode, the prop is an object with the message in `widgetError` instead. When a table of related records reloads, replace the whole prop.

The data for the modal of an action isn't a prop. It comes as JSON from [the routes of a record](routes.md#record-reads).
