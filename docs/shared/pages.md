---
title: "Page components and shared props"
description: Locate page components and interpret their props on full and partial visits.
type: reference
related:
  - shared/schema
  - shared/renderer-contract
  - shared/custom-pages
  - shared/flash-and-errors
---

Use the Inertia component name to choose a page and its prop contract. Resolve every built-in name under `Halogen/`. Application pages use registered names outside that namespace.

## Page components

All rows include the [shared props](#shared-props). “Required” describes a full page's page-specific shape; a partial response carries the props requested by that visit.

| Component | Required page-specific props |
|---|---|
| `Halogen/Auth/Login` | `form`, `url` |
| `Halogen/Auth/RequestPasswordReset` | `form`, `url`, `loginUrl` |
| `Halogen/Auth/ResetPassword` | `form`, `url`, `token`, `email`, `isExpired`, `requestPasswordResetUrl` |
| `Halogen/Auth/Register` | `form`, `url`, `loginUrl` |
| `Halogen/Auth/EmailVerificationPrompt` | `email` |
| `Halogen/Auth/MultiFactorChallenge` | `providers`, `provider`, `url`, `hasRecovery`, `isLoggedIn`, `loginUrl` |
| `Halogen/Auth/SetUpRequiredMultiFactorAuthentication` | `multiFactorAuthentication` |
| `Halogen/Auth/ConfirmPassword` | `url`, `providers`, `cancelUrl` |
| `Halogen/Dashboard` | None |
| `Halogen/Error` | `error` |
| `Halogen/Pages/Show` | `page`, `fileUrls`, `downloadUrls`, `entryUrls`, `formActions`, `isProfile`, `headerWidgets`, `footerWidgets` |
| `Halogen/Resources/Index` | `canCreate`, `headerActions`, `actionStates`, `headerWidgets`, `footerWidgets` |
| `Halogen/Resources/Create` | `optionLabels`, `formActions`, `headerActions`, `actionStates` |
| `Halogen/Resources/Edit` | `record`, `optionLabels`, `fileUrls`, `downloadUrls`, `entryUrls`, `headerActions`, `actionStates`, `formActions`, `canView`, `relationManagers`, `headerWidgets`, `footerWidgets` |
| `Halogen/Resources/View` | `record`, `entryUrls`, `headerActions`, `actionStates`, `canView`, `relationManagers`, `headerWidgets`, `footerWidgets` |
| `Halogen/Resources/Related` | `record`, `relation`, `title`, `breadcrumbs` |
| `Halogen/Activity/Index` | `resource`, `records`, `can`, `recordUrls`, `query` |
| `Halogen/OAuth/Authorize` | `url`, `request`, `client`, `server`, `redirectUri`, `scopes`, `resources`, `selectedResources`, `tenantOptions`, `selectedTenants`, `isStepUp` |
| `Halogen/Screens/Index` | `screens` |
| `Halogen/Screens/Show` | `view`, and `saved` or `source` |

## Shared props

`panel` and `auth` are required on a full shared-props object. `auth.user` is required and nullable. A guest receives `{"user": null}`; a member's user has required `id`, `name`, `email` and `avatarUrl`. Email and avatar URL are nullable. The object contains no other model attributes.

The panel includes required `path`, `brandName`, `loginField`, `locale`, `catalogUrl`, `timezone`, `formattingLocale`, `sidebar` and `density`. Optional values configure logos, navigation, content widths, menus, broadcasting, asset modules, render hooks and shell opt-outs. Use the contract's `Panel` definition for the complete configuration shape. `assistant` is present when the user may open the panel's assistant, with its `conversationsUrl`, the `screensUrl` of a panel that keeps screens, whether the user may share them, and the empty conversation's description, suggestions and key bindings: the [assistant protocol](assistant-protocol.md) uses them. `catalogUrl` names the module that holds the [messages](catalog.md#the-catalogs-module) of the page's `locale`.

A member's `navigation`, `creatableResources` and `userMenu` are once props, each under a key that hashes its contents. The browser keeps them across visits, and a visit from a page that has one leaves it out until what it holds changes, as with another role, tenant or locale. Every instance of a deploy gives the same contents the same key. `creatableResources` lists, in the panel's order, each resource whose policy lets the user create a record, as its `modelLabel` and the `url` that creates one: the create page, or a simple resource's list with `?create=1`. The command palette offers Create for each from any page.

| Shared prop | Delivery and meaning |
|---|---|
| `iconNodes` | [Drawings](icons.md#drawings) of the icons that the page's own props name. A prop that loads or stays apart from the page carries its own. |
| `navigationBadges` | Nullable map keyed by navigation URL; loaded after the page |
| `tenants` | Nullable list requested when the tenant menu opens |
| `renderHookProps` | Nullable map requested when a computed hook needs its `propsKey` |
| `databaseNotifications` | Nullable infinite-scroll notification data, requested by the drawer |
| `unreadDatabaseNotificationsCount` | Nullable count; `null` hides the bell after a reported store failure |
| `queuedRuns` | Nullable list of ongoing runs and runs completed since the last visit |

An absent optional prop isn't an empty result. A renderer must preserve retained data according to Inertia's delivery metadata.

## Loading modes

A resource schema is a once prop. Visits sharing that schema can leave `resource` out. A simple resource's `recordModal` loads when its modal opens. Widget data can arrive after the page. A lazy section loads its entries on demand.

Counts load after the page. The badges of the sub-navigation, the relation managers' tabs, the list's tabs and the actions without a record are each a deferred prop of the `default` group. The shell asks for `navigationBadges` by itself.

An action whose `countBadge` is `true` has its badge in `actionBadges`, by its name. Draw its trigger with room for a count until the prop arrives. An action missing from the map shows its fixed `badge`, or none. A partial reload that asks for `actionStates` asks for `actionBadges` too, as does a list's reload after a write, a poll or a live update, which brings its `tabCounts`.

A list's `pageSummaries` come with its records, and `allSummaries` in a deferred group of its own, `summaries`. Until the browser receives them, draw the footer's labels with a placeholder for each value. A partial reload of a list's records leaves `allSummaries` as it was: ask for it again after a change of the search, the filters or the tab, and hide the earlier values until the answer arrives. `null` means that no column the user sees sums its values.

When `table.lazyLoaded` is true, draw the list frame on the first visit. The browser requests the `default` group in a partial reload after the page paints. It receives `records`, `can` and `query` together with `recordUrls`, `recordActions`, `recordIconNodes`, `bulkActions`, `recordVersions`, `groups`, `pageSummaries`, `filterIndicators` and `searchCapped`. Subsequent searches and page changes carry the same props as any other list.

Widget data is keyed as `widget:{name}`, for example `widget:shop-overview`. Relation manager tables use `relationManager:{relation}`, for example `relationManager:items`. Reloading one manager replaces its whole table prop. The manager includes `resource`, `optionLabels`, `records`, `can`, `recordActions`, `bulkActions` and `query`, with optional groups, version tokens and the `recordIconNodes` of its rows.

These are partial-prop fragments, not complete page objects:

```json
[
  {},
  { "recordModal": null },
  { "tabCounts": { "pending": 12 } }
]
```

Absent `recordModal` leaves it unprovided by that response; `null` explicitly clears it. A count of zero is a value and must remain visible where the component displays counts.

### Reads apart from the page

An action's modal, a row's expansion and a record's View in a modal aren't props. The browser reads each as JSON from the resource's [record reads](routes.md#record-reads) as it opens, so the page's props and its address stay as they are. They answer the contract's `ActionModal`, `EntryStates` and [`RecordView`](#record-view).

## Built-in prop reference

The tables below list the page-specific properties from `pages.schema.json`. Nullable properties accept explicit `null`; optional properties may be absent independently of nullability.

### Auth Login

| Prop | Presence | Meaning |
|---|---|---|
| `form` | Required | The login form: the panel's login page's, its login, password and "Remember me" unless the page sets others. |
| `registrationUrl` | Optional, nullable | The sign-up page, when the panel has a registration. |
| `requestPasswordResetUrl` | Optional, nullable | The page that asks for a link to reset a forgotten password, when the panel has one. |
| `socialProviders` | Optional | The buttons of the providers that the social login offers and the application configured, in order. |
| `url` | Required | Where the form posts. |

### Auth Request Password Reset

| Prop | Presence | Meaning |
|---|---|---|
| `form` | Required | The form, which asks for the email address unless the page sets other fields. |
| `loginUrl` | Required | The login page, which the page links back to. |
| `url` | Required | Where the form posts. |

### Auth Reset Password

| Prop | Presence | Meaning |
|---|---|---|
| `email` | Required | The email address that the link was sent to, from the link. |
| `form` | Required | The form: the email address, read-only, the replacement password and its confirmation, unless the page sets other fields. |
| `isExpired` | Required | Whether the link is invalid: it was used, replaced or is over an hour old. |
| `requestPasswordResetUrl` | Required | The page that asks for another link, which an expired link's page offers. |
| `token` | Required | The token of the link that opened the page. |
| `url` | Required | Where the form posts, with the token. |

### Auth Register

| Prop | Presence | Meaning |
|---|---|---|
| `form` | Required | The sign-up form: the name, the login, the password and its confirmation, unless the page sets others. |
| `loginUrl` | Required | Where those who have an account log in, which the page links to: the panel's login page, or the panel's own path, where the application's login page takes a guest. |
| `url` | Required | Where the form posts. |

### Auth Email Verification Prompt

| Prop | Presence | Meaning |
|---|---|---|
| `email` | Required | The address that the verification link goes to. |

### Auth Multi Factor Challenge

| Prop | Presence | Meaning |
|---|---|---|
| `hasRecovery` | Required | Whether the user may answer with one of their recovery codes instead. |
| `isLoggedIn` | Required | Whether the user is logged in already, as after a login elsewhere in the application, so that the page offers to log out rather than to go back to the login page. |
| `loginUrl` | Required | The login page, which a user who isn't logged in yet may go back to. |
| `passkeyOptions` | Optional | The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`, when the provider is a passkey. |
| `provider` | Required | The provider that the challenge asks for, by its ID. |
| `providers` | Required | The providers that the user turned on, in the panel's order, which the page offers a choice between when there are several. |
| `resendUrl` | Optional, nullable | Where "Send a new code" posts, when the provider sends its codes, as email authentication does. |
| `url` | Required | Where the answer posts, as `{ provider, code }` or `{ recovery_code }`. |

### Auth Set Up Required Multi Factor Authentication

| Prop | Presence | Meaning |
|---|---|---|
| `continueUrl` | Optional, nullable | Where "Continue" leads once a provider is on: the page that the user asked for, or else the panel's home. None while the user has no provider on. |
| `multiFactorAuthentication` | Required | Each provider's state for the user, with its buttons, as the profile shows them. |

### Auth Confirm Password

| Prop | Presence | Meaning |
|---|---|---|
| `cancelUrl` | Required | The page that the user returns to without confirming: the one the action ran from. |
| `hasPassword` | Required | Whether the user has a password, which the page asks for without a second factor. With neither, the page offers to log in again, since a recent login then confirms it's them. |
| `hasRecovery` | Required | Whether the user may answer with one of their recovery codes instead. |
| `passkeyOptions` | Optional | The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`, when the provider is a passkey. |
| `provider` | Optional, nullable | The second factor that the page asks for, by its ID, when the user has one. |
| `providers` | Required | The second factors that the user turned on, in the panel's order, which the page asks for instead of the password, and offers a choice between when there are several. None asks for the password. |
| `resendUrl` | Optional, nullable | Where "Send a new code" posts, when the provider sends its codes, as email authentication does. |
| `url` | Required | Where the answer posts, as `{ password }`, or `{ provider, code }` or `{ recovery_code }` for a second factor. |

### Dashboard

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Optional | What each action in the page's header is for the user, by name: the header hides an action without a state, and shows a disabled one with its tooltip. |
| `breadcrumbs` | Optional | A dashboard's breadcrumbs in a cluster: the cluster and the dashboard. |
| `dashboard` | Optional, nullable | The dashboard, with the widgets and header actions that the user may see. |
| `filterErrors` | Optional, nullable | The errors of the filters' values that their rules refuse, by field. |
| `filters` | Optional, nullable | The values of the dashboard's filters that the query string sets, by field. |
| `optionLabels` | Optional, nullable | The labels of the records that the filters' relationship selects hold, by field. |
| `subNavigation` | Optional | The sub-navigation of the cluster that the dashboard joins: the cluster's members that the user may open. |
| `subNavigationBadges` | Optional | The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows: none when no member of the cluster has a badge. |

### Error

| Prop | Presence | Meaning |
|---|---|---|
| `error` | Required | The failure. |

### Pages Show

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Optional | What each action in the page's header is for the user, by name: the header hides an action without a state, and shows a disabled one with its tooltip. |
| `aiAccess` | Optional, nullable | The user's AI access, which the form's `AiAccess` component shows, when it places one. |
| `breadcrumbs` | Optional | A record page's breadcrumbs, its resource's list, its record and the page itself, or a cluster's page's, the cluster and the page. |
| `discussion` | Optional, nullable | The page's discussion, when it has one. |
| `downloadUrls` | Required | The signed URLs that download the files of the mounted data's `downloadable` fields, under their original names where the field keeps them. |
| `entryUrls` | Required | The URLs that the entries link to, by name. |
| `fileUrls` | Required | The URLs of the files that the mounted data's file fields hold. |
| `footerWidgets` | Required | The widgets below the page's content that the user may see. |
| `formActions` | Required | What each of the form's actions that run on the server is for the user, by name. |
| `headerWidgets` | Required | The widgets above the page's content that the user may see. |
| `isProfile` | Required | Whether the page is the panel's profile, which the form that changes the user's password follows. |
| `multiFactorAuthentication` | Optional, nullable | The profile's section of the user's multi-factor authentication, when the panel has it. |
| `optionLabels` | Optional, nullable | The labels of the records that the form's relationship selects hold, by field. |
| `page` | Required | The page, with its form as the user may see it and the header actions they may run. |
| `record` | Optional, nullable | The data that the page's `mount` gives its form, with only the form's fields and its entries' states, or none when it mounts nothing. |
| `subNavigation` | Optional | A record page's sub-navigation, the pages of its record that the user may open, or a cluster's page's, the cluster's members that the user may open. |
| `subNavigationBadges` | Optional | The badges of the sub-navigation, by item URL, which the page loads after it shows: a record page's are those of the resources nested under its record, and a cluster's page's those of the cluster's members. None when no item has a badge. |
| `table` | Optional, nullable | The page's table, under its form, whose state lives under `table` in the query string: none when the page has no table. |

### Resources Index

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's and the toolbar's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Required | What each action of the header and the table's toolbar that runs on no record is for the user, by name. |
| `allSummaries` | Optional, nullable | The summaries of all the records that the list's search, filters and tab match, which load after the page: none for a table without any. |
| `bulkActions` | Optional, nullable | The bulk actions that each record of the page allows. |
| `can` | Optional | What the user may do to each record of the page, absent where `records` is. |
| `canCreate` | Required | Whether the user may create a record. |
| `filterIndicators` | Optional | What the custom filters that the query sets keep, by filter name, as their `indicators` say: none for a filter without them, whose chip shows its label. |
| `filters` | Optional, nullable | The table's filters with the options that each visit reads again for the user, unlike the kept schema: a relationship filter's related records and a select filter's options that a closure reads. None when the table has neither. |
| `footerWidgets` | Required | The widgets below the table that the user may see. |
| `groups` | Optional, nullable | The groups of the page's records, in order, when the query groups them. |
| `headerActions` | Required | The header's actions, such as the import, which run on no record. |
| `headerWidgets` | Required | The widgets above the table that the user may see, which read its query. |
| `heading` | Optional | What the page shows above its content in place of its title, heading, subheading and last breadcrumb, as the resource sets them. |
| `lazyStates` | Optional, nullable | The values of the table's lazy columns, by the route key of each record and then by column name, which the page asks for as its rows show: those of the page's records, or those of the records whose route keys the query string's `lazy[]` names alone. `null` for a table without lazy columns. |
| `pageSummaries` | Optional, nullable | The summaries of the page's records, for the columns that summarize their values: none for a table without any, and for a list with one page or one that scrolls on without pages. |
| `query` | Optional | The table's search, sort, group, filters, tab and page, absent where `records` is. |
| `recordActions` | Optional, nullable | What each record action is on each record of the page. |
| `recordIconNodes` | Optional | The [drawings](icons.md#drawings) of the icons that the records' cells and record actions name. |
| `recordModal` | Optional, nullable | What the modal that creates a record of a simple resource, or edits the record that the query string's `edit` names, starts from, which the page asks for as the modal opens. |
| `records` | Optional | The page of records that the query asks for, absent from the first response of a list whose table is lazily loaded, which asks for it right after it paints. On a list that scrolls infinitely, a partial reload whose query string's `row` names a record's route key holds that record's row alone. |
| `recordUrls` | Optional, nullable | Where the rows that the table's `record_url` gives a URL lead. |
| `recordVersions` | Optional, nullable | The version of each record that a bulk action requiring versions may select. |
| `resource` | Optional | The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out. |
| `savedViews` | Optional, nullable | The views of the list that the user may apply, which the panel's `saved_views` keeps: none for a panel without them and for a table `without_saved_views`. |
| `searchCapped` | Optional | Whether the search engine found more records than the list reads of it, so that the search should be refined. |
| `simple` | Optional | Whether the resource is simple: the list creates and edits its records in modals, as it has no create or edit pages. |
| `subNavigation` | Optional | The sub-navigation of the page: a nested resource's parent record's, whose page the list is, the cluster's that the resource joins, with its members' lenses, or else the list itself and the resource's lenses, when it has any. |
| `subNavigationBadges` | Optional | The badges of the sub-navigation, by item URL, which the page loads after it shows: a nested resource's parent record's are those of the resources nested under that record, and the cluster's those of its members. None when no item has a badge. |
| `tabCounts` | Optional, nullable | How many records each tab with a badge keeps, by name, which load after the page: none when no tab counts. |

### Resources Create

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Required | What each of the header's actions is for the user, by name. |
| `formActions` | Required | What each of the form's actions that run on the server is for the user, by name. |
| `headerActions` | Required | The header's actions, which run on no record. |
| `heading` | Optional | What the page shows above its content in place of its title, heading, subheading and last breadcrumb, as the resource sets them. |
| `optionLabels` | Required | The labels of the records that the form's relationship selects start with for the user. |
| `resource` | Optional | The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out. |
| `subNavigation` | Optional | The sub-navigation of the cluster that the resource joins. |
| `subNavigationBadges` | Optional | The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows: none when no member of the cluster has a badge. |

### Resources Edit

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Required | What each of the header's actions is on the record, by name. |
| `canView` | Required | Whether the user may open the record's View page, which its breadcrumb then links to. |
| `discussion` | Optional, nullable | The record's discussion, for a user who may read it, when the resource has one. |
| `downloadUrls` | Required | The signed URLs that download the files of the record's `downloadable` fields, under their original names where the field keeps them. |
| `entryUrls` | Required | The URLs that the record's entries link to, by name. |
| `fileUrls` | Required | The URLs of the files that the record's file fields hold. |
| `footerWidgets` | Required | The widgets below the form that the user may see. |
| `formActions` | Required | What each of the form's actions that run on the server is on the record, by name. |
| `headerActions` | Required | The header's actions, by default the built-in View and Delete. |
| `headerWidgets` | Required | The widgets above the form that the user may see, which read the record's key. |
| `heading` | Optional | What the page shows above its content in place of its title, heading, subheading and last breadcrumb, as the resource sets them. |
| `optionLabels` | Required | The labels of the records that the record's relationship fields have chosen. |
| `presence` | Optional, nullable | The name of the record's presence channel without its `presence-` prefix, in a panel that broadcasts: the form shows who else has the record open, and the field each of them is in. |
| `record` | Required | The record, without the fields that the user may not see. |
| `relationManagerBadges` | Optional, nullable | The badges of the managers' tabs, by relation, which the page loads after it shows. |
| `relationManagers` | Required | The tabs of the record's relation managers, under the form. |
| `relationManagersCombined` | Optional | Whether the managers' tabs follow a first tab of the record's own, in one row. |
| `resource` | Optional | The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out. |
| `subNavigation` | Optional | The record's sub-navigation, the pages of the record that the user may open, or else the sub-navigation of the cluster that the resource joins. |
| `subNavigationBadges` | Optional | The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's are those of the resources nested under it, and the cluster's those of its members. None when no item has a badge. |

### Resources View

| Prop | Presence | Meaning |
|---|---|---|
| `actionBadges` | Optional | The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it shows: an action with nothing to show has none. Absent when no action that the user sees has such a badge. |
| `actionStates` | Required | What each of the header's actions is on the record, by name. |
| `activity` | Optional, nullable | The record's timeline, most recent first, a page at a time, which the page asks for as its Activity section scrolls into view. |
| `activityUrl` | Optional, nullable | The panel's Activity page filtered by the record, when the user may open it. |
| `aiAccess` | Optional, nullable | The AI access of the user whom the record is, which the resource's policy's `revoke_ai_access` lets an admin see and revoke here. |
| `canView` | Required | Whether the user may view the record, which the previews of its private files require. |
| `discussion` | Optional, nullable | The record's discussion, for a user who may read it, when the resource has one. |
| `downloadUrls` | Optional, nullable | The signed URLs that download the files of the form's `downloadable` fields, under their original names where the field keeps them, which only the form needs. |
| `entryUrls` | Required | The URLs that the record's entries link to, by name. |
| `fileUrls` | Optional, nullable | The URLs of the files that the form's file fields hold, which only the form needs. |
| `footerWidgets` | Required | The widgets below the record that the user may see. |
| `hasActivity` | Optional | Whether the page shows the record's timeline of the panel's activity log, which the user may see: the resource's policy's `view_activity`, or else its `view`, allows them. |
| `headerActions` | Required | The header's actions, by default the built-in Edit. |
| `headerWidgets` | Required | The widgets above the record that the user may see, which read its key. |
| `heading` | Optional | What the page shows above its content in place of its title, heading, subheading and last breadcrumb, as the resource sets them. |
| `lazyEntries` | Optional, nullable | The states of the entries of the infolist's lazy sections that have loaded, by section key. |
| `optionLabels` | Optional, nullable | The labels of the records that the form's relationship fields have chosen, which only the form needs. |
| `record` | Required | The record, with the states of the entries that the page shows outside lazy sections. |
| `relationManagerBadges` | Optional, nullable | The badges of the managers' tabs, by relation, which the page loads after it shows. |
| `relationManagers` | Required | The tabs of the record's relation managers, which only show the related records here. |
| `relationManagersCombined` | Optional | Whether the managers' tabs follow a first tab of the record's own, in one row. |
| `resource` | Optional | The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out. |
| `subNavigation` | Optional | The record's sub-navigation, the pages of the record that the user may open, or else the sub-navigation of the cluster that the resource joins. |
| `subNavigationBadges` | Optional | The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's are those of the resources nested under it, and the cluster's those of its members. None when no item has a badge. |

### Resources Related

| Prop | Presence | Meaning |
|---|---|---|
| `breadcrumbs` | Required | The page's breadcrumbs: the owner's list, the owner record and the page itself. |
| `record` | Required | The owner record's route key and title. |
| `relation` | Required | The manager, whose table the prop `relationManager:{name}` holds. |
| `resource` | Optional | The owner record's resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out. |
| `subNavigation` | Optional | The owner record's sub-navigation: the pages of the record that the user may open. |
| `subNavigationBadges` | Optional | The badges of the owner record's sub-navigation, by item URL, which the page loads after it shows: those of the resources nested under the record. None when none of them has a badge. |
| `title` | Required | The page's title, the manager's label. |

### Activity Index

| Prop | Presence | Meaning |
|---|---|---|
| `can` | Required | What the user may do to each entry, which is nothing. |
| `query` | Required | The table's search, sort, filters and page. |
| `records` | Required | The page of entries that the query asks for, each an `ActivityEntry` under `entry` beside the columns' values. |
| `recordUrls` | Required | Where each entry's row leads: its record's View page, or nowhere. |
| `resource` | Required | The log's table, as a resource whose slug is the page's path segment, `activity`. |

### OAuth Authorize

| Prop | Presence | Meaning |
|---|---|---|
| `client` | Required | The client that asks. |
| `isStepUp` | Required | Whether the user let the client in before, at this server or another, so that the page asks only for what the client adds: a step-up. |
| `redirectUri` | Required | Where the client sends the user back, exactly as it registered it. |
| `request` | Required | The pending authorization request that the answer is for, which the server takes once. |
| `resources` | Required | The resources that the user may narrow the scopes to, by their slugs, all of them unless the user picks some. |
| `scopes` | Required | The scopes that the client asks for, in their order from the least to the most privileged. One that the client holds at any of the panel's servers shows as granted. |
| `selectedResources` | Required | The resources that the request narrowed its scopes to already, which the page starts with, or none for every resource. |
| `selectedTenants` | Optional | The keys of the tenants that the user limited the client to before, which the page starts with, or none for a client that works wherever the user does. |
| `server` | Required | The server that the client asks to act at: its `url`, the token's `resource`, and its `label`, such as `MCP server` or `HTTP API of The Forge`. |
| `tenantOptions` | Optional | The user's tenants, which the client works in all of, and in those that the user joins later, unless the user picks some. None in a panel without tenants. |
| `url` | Required | Where the answer posts, as `{ request, allow, scopes, resources, tenants }`. |

### Screens Index

| Prop | Presence | Meaning |
|---|---|---|
| `screens` | Required | The screens of the panel and tenant that the user may open: their own first, then those that others share, each in title order. Each `SavedScreen` names its `id`, `title`, `url` and `updatedAt`, and its `description`, `isOwn`, `owner`, `pinned` and `shared`. |

### Screens Show

| Prop | Presence | Meaning |
|---|---|---|
| `view` | Required | The screen as the viewer sees it: its `title`, `description` and `url`, and its parts in order. Each part has its `type` and `width`, and a `heading`, a `dataUrl` that answers its `ScreenPartData`, a table's `listUrl`, a host widget's `component`, or the `text` of a text or of a `notice` that stands in for a part that the viewer can't read. |
| `saved` | Optional | What the panel keeps of a saved screen, as `SavedScreen`. Absent for a screen of a conversation. |
| `source` | Optional | The conversation and the call that composed a screen that nobody saved, which a save names. Absent for a saved one. |

### Record view

A View action that opens in a modal, and a row that previews its record, read this object from [`{resource}/{key}/record-view`](routes.md#record-reads) rather than a page's props.

| Property | Presence | Meaning |
|---|---|---|
| `downloadUrls` | Optional | The signed URLs that download the files of the form's `downloadable` fields, under their original names where the field keeps them, which only the form needs. |
| `entryUrls` | Required | The URLs that the record's entries link to, by name. |
| `fileUrls` | Optional | The URLs of the files that the form's file fields hold, which only the form needs. |
| `lazyEntries` | Optional | The states of the entries of the infolist's lazy sections, by section key. |
| `optionLabels` | Optional | The labels of the records that the form's relationship fields have chosen, which only the form needs. |
| `record` | Required | The record, with the states of the entries that the infolist shows outside lazy sections. |
| `resource` | Required | The resource, as the user may see it on the record. |

Draw the resource's infolist when it has one, or else its form read-only.

## Custom pages

A custom page receives shared props, required `title`, `props` and `headerActions`, and optional nullable `maxContentWidth`. The optional `actionStates` and `actionBadges` say what each header action is for the user, as on every page with a header. A page in a cluster adds `breadcrumbs`, `subNavigation` and `subNavigationBadges`. Only the nested `props` value is application-defined; surrounding props remain closed.

```json
{
  "title": "Stock report",
  "props": { "lowStockCount": 4 },
  "headerActions": [],
  "maxContentWidth": null
}
```

This fragment shows the custom-page addition to shared props. The renderer places the content inside the panel layout and draws the authorized header actions. [Draw a custom page](custom-pages.md) covers the browser component.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- Reference: [HTTP routes](routes.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
