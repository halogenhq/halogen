---
title: Testing helpers and assertions
description: Look up halogentest's readers, requests, assertions on fakes, boot and conformance checks, stand-ins and the HTTP case runner, with what each helper does.
type: reference
related:
  - testing/index
  - testing/resources
  - testing/pages-and-widgets
  - testing/extensions
prerequisites:
  - testing/set-up
---

[`halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest) supplies the panel's readers, requests, assertions and stand-ins, and these tables map each helper to its purpose. Laravel Go's test client sends what no helper wraps, and its assertions read the response. The examples use Shop's paths, such as `/admin/orders`. The clients of the MCP server, the HTTP API and the assistant, and the access-token helper beside them, have their own guides: [Test the MCP server](mcp.md), [Test the HTTP API](http-api.md) and [Test the assistant](assistant.md).

A helper names a field, a column, an entry or a filter as the page's schema names it, such as `customer_id`, and a computed column or a saved view by the name that declares it. A record goes by its route key, which a helper takes as any value, an ID or a slug. A helper that sends a request takes the browser that sends it: the `*webtest.Client` of a test client, such as `client.ActingAs(&staff).Client`.

## Requests to a resource

Send a page's `GET` from the browser to the path that the panel registers, such as `browser.Get("/admin/orders/87101/edit")`. [The resource routes](../../shared/routes.md#resources) list each path. A select's options, a filter's options and an option form answer JSON at their own paths, which `GetJSON` requests, as [Test forms](forms.md#fetch-a-relationship-selects-options) shows. See [resource tests](resources.md).

| Helper | Does |
|---|---|
| [`ResourceAt(url)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ResourceAt) | Returns the resource whose list is at `url`, such as `/admin/orders`, for its [writes](#writes) and its live fields |
| [`GlobalSearch(browser, base, search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#GlobalSearch) | `GET {base}/global-search?search=…`, the palette under `base`, such as `/admin` |
| [`IndexURLIn(ctx, panel)`](https://pkg.go.dev/halogenhq.dev/halogen#Resource.IndexURLIn), [`CreateURLIn(ctx, panel)`](https://pkg.go.dev/halogenhq.dev/halogen#Resource.CreateURLIn), [`EditURLIn(ctx, panel, &record)`](https://pkg.go.dev/halogenhq.dev/halogen#Resource.EditURLIn), [`ViewURLIn(ctx, panel, &record)`](https://pkg.go.dev/halogenhq.dev/halogen#Resource.ViewURLIn) | Nothing: these methods of `halogen.Resource` return the URL of the resource's page in `panel`, and an error, for a redirect's assertion. `ctx` is the test client's `Context()` |

## Writes

Give a write's input as a `map[string]any` of the form's fields by name, as the browser's form sends it. `Resource`'s writes send it as JSON, and check the answer against the contract, whether a page, a `422` or an error. Send a body that no form would, such as one that isn't an object, with the browser's `PostBody` or `PatchBody`. See [form tests](forms.md) and [resource writes](resources.md#create-save-and-delete-a-record).

| Helper | Sends |
|---|---|
| [`Resource.Store(t, browser, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.Store) | `POST /admin/customers`, as the create page's form sends it |
| [`Resource.Update(t, browser, key, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.Update) | `PATCH /admin/customers/{key}`, as the edit page's form sends it |
| [`Resource.Autosave(t, browser, key, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.Autosave) | `PATCH /admin/orders/{key}?_autosave=1`, which saves with no toast and goes back to the edit page |
| [`Resource.SubmittedFrom(t, page)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.SubmittedFrom) | Nothing: returns the resource whose writes are Inertia visits from `page`, so a validation error redirects back with the errors in the page's props rather than answering a `422` |
| [`UpdateColumn(browser, record, name, value, version)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#UpdateColumn) | `PATCH /admin/orders/{key}/columns/{name}`, an editable cell's write, with the version that `TableRecordVersion` reads, or `nil` for a resource without versions |
| [`Reorder(browser, list, keys...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Reorder) | `POST /admin/categories/reorderings`, the route keys in their order, as the list sends them when the user drops a row |
| [`Resource.FormState(state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.FormState) | A [`FormState`](#input-builders) for `POST /admin/customers/form-state`, a live field's change, that answers a [`FormStateResponse`](#form-state-responses) |
| [`Export(browser, list, choice)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Export) | `POST /admin/orders/exports`, with an [`ExportChoice`](#input-builders) as JSON. A streamed export follows its signed link to the file, and a queued one goes back to the list |
| [`Import(browser, list, name, file, mapping)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Import) | `POST /admin/customers/imports`, a multipart form of the file, named `name`, and of `mapping`, which gives each of the import's columns the file's header that it reads |
| [`ImportWith(t, browser, list, name, file, mapping, options)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportWith) | The same, with `options`, the input of the options that the import's dialog asks for |
| [`Resource.SaveView(t, browser, view)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.SaveView) | `POST /admin/orders/saved-views`, with what a [`View`](#input-builders) sets |
| [`Resource.UpdateView(t, browser, id, changes)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.UpdateView) | `PATCH /admin/orders/saved-views/{id}`, with the `name`, `query`, `layout`, `shared` or `isDefault` that `changes` holds |
| [`Resource.DeleteView(t, browser, id)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.DeleteView) | `DELETE /admin/orders/saved-views/{id}` |

An upload has no helper. Post the file with the browser's `Upload` to the panel's `uploads` route, as [Upload a file](forms.md#upload-a-file) shows, and save the token that it answers from the same browser. A run's undo is a `POST` to the URL that [`UndoURL`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#UndoURL) reads from the run's toast, and a `DELETE` to that URL forgets it.

## Precognition

A write that takes Precognition authorizes and validates its input and writes nothing, as a modal's steps and live validation ask. Turn the browser into a Precognition client before the write, then pass it to the write's helper, as `ResourceAt("/admin/products").Store(t, browser.WithPrecognition(), input)`, or post the JSON with it. See [action tests](actions.md#validate-an-actions-input-without-running-it).

| Helper | Does |
|---|---|
| [`browser.WithPrecognition()`](https://laravel.com/go/docs/0.x/validation#testing-precognition) | Laravel's. Sends the requests with `Precognition: true`, asking for JSON |
| [`WithHeader("Precognition-Validate-Only", "sku")`](https://laravel.com/go/docs/0.x/validation#testing-precognition) | Laravel's. Validates only the fields that the header names, separated by commas, by the keys of the input's JSON |
| [`response.AssertSuccessfulPrecognition()`](https://laravel.com/go/docs/0.x/validation#testing-precognition) | Laravel's. Passes on a `204` with `Precognition: true` and `Precognition-Success: true` |
| [`response.AssertUnprocessable().AssertInvalid("sku")`](https://laravel.com/go/docs/0.x/validation#testing-precognition) | Laravel's. Passes on a `422` with an error on each field that it names |

## Actions

Choose the helper of the action's place and pass the modal's values as its input. Whether the place registers the action is checked as the request runs: an action that it doesn't register answers `404`. See [action tests](actions.md).

| Helper | Sends |
|---|---|
| [`CallAction(browser, record, name, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallAction) | `POST /admin/orders/{key}/actions/mark-as-shipped`, with the input as JSON. With a page's path in place of a record's, it runs an action of the page's header |
| [`CallActionAsShown(browser, record, name, version, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallActionAsShown) | The same, with the record's version as the page showed it, which an action that requires the version compares with the record's |
| [`CallFooterAction(browser, record, name, footer, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallFooterAction) | `POST {record}/actions/{name}.{footer}`, an extra footer action of the action's modal, with its own input, under its own authorization |
| [`ActionModal(t, browser, list, name, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ActionModal) | `GET {list}/{key}/action-modal?action={name}`, and returns the `schema.ActionModal` that the modal reads of its record as it opens: its heading, description, content and the input that its fields start from |
| [`FooterActionModal(t, browser, list, name, footer, key, parent)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FooterActionModal) | The same for a footer action's modal, as `action={name}.{footer}`, with the parent modal's input, valid or not. It returns the response, a `422` with the fields' errors for invalid input |
| [`CallResourceAction(browser, list, name, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallResourceAction) | `POST {list}/actions/{name}`, an action on no record, such as one of the list's header |
| [`CallBulkAction(browser, list, name, keys, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallBulkAction) | `POST /admin/orders/bulk-actions/mark-selected-as-shipped`, with `{ "keys": [...], "input": {...} }` |
| [`ActionFormState(action, state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ActionFormState) | A [`FormState`](#input-builders) for a live field of the modal of the action at the URL `action`, authorized as the run, which runs nothing |
| [`Resource.FormAction(name, state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.FormAction) | A [`FormAction`](#input-builders) for `POST {list}/form-actions/{name}`, that answers a [`FormActionResponse`](#form-state-responses) |

## Requests to a page

A schema page, a custom page or a dashboard answers a `GET` at its path, under a cluster's path when the page joins one. A record page answers at its slug under the record, as `/admin/products/linen-apron/shelf`. A schema page's save is a `PATCH` to its path. See [page and widget tests](pages-and-widgets.md).

| Helper | Sends |
|---|---|
| [`ResourceAt(page).FormState(state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.FormState) | A `FormState` for `POST {page}/form-state`, a live field's change on a schema page's form |
| [`ResourceAt(page).FormAction(name, state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Resource.FormAction) | A `FormAction` for `POST {page}/form-actions/{name}` |
| [`CallAction(browser, page, name, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallAction) | `POST {page}/actions/{name}`, an action of the page's header |
| [`NewRelationManager(record, relation)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewRelationManager) | A [`RelationManager`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager) for the manager of `relation` under the record whose View page is at `record`, with the [requests below](#relation-manager-requests) |

## Relation manager requests

Name the manager with `NewRelationManager("/admin/orders/10263", "items")` before these methods. The owner's and the related resource's policies bound every request.

| Method | Does |
|---|---|
| [`Page(browser)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Page) | Visits the record's edit page with the manager's tab open |
| [`Reload(browser)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Reload) | Reloads the manager's table alone, with a partial reload of the edit page for its prop |
| [`Store(browser, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Store) | Creates a related record from `input`, as the create modal does |
| [`FormState(state)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.FormState) | A `FormState` for a live field of the create modal's form, or of the edit modal's with `Record` |
| [`Edit(browser, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Edit), [`View(browser, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.View) | Fetches the related record of the edit or View modal, as JSON |
| [`Update(browser, key, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Update) | Saves the related record from its edit modal |
| [`CallAction(browser, key, name, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.CallAction) | Runs a row action, such as `detach`, on the related record |
| [`CallBulkAction(browser, name, keys, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.CallBulkAction) | Runs a toolbar action on the related records |
| [`Link(browser, name, keys...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Link) | Runs the header action `attach` or `associate` on the records whose keys are `keys` |
| [`AttachWith(browser, input, keys...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.AttachWith) | Attaches the records whose keys are `keys` with `input`, the values of the manager's join row form, written to each join row |
| [`Linkable(browser, name, search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Linkable) | Fetches the records that the header action may link, whose title contains `search` |
| [`LinkableTable(browser, name, query)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.LinkableTable) | Fetches the table that the header action's picker opens, at the `url.Values` of `query` |
| [`Options(browser, field, search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Options) | Fetches the options of a relationship select of the manager's form |
| [`SelectTable(browser, field, query)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.SelectTable) | Fetches the table that a relationship select of the manager's form opens, at the `url.Values` of `query` |
| [`Search(search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Search) | Returns a copy of the manager whose table searches `search` |
| [`Query(key, value)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Query) | Returns a copy whose table's state holds `value` at `key`, under the manager's name: `Query("page", "2")` sends `items[page]=2`, and `Query("filter[status]", "shipped")` sends `items[filter][status]=shipped` |
| [`PageURL()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.PageURL), [`ViewPageURL()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.ViewPageURL) | Returns the URL of the record's edit or View page with the manager's tab open |
| [`Prop()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManager.Prop) | Returns the prop that holds the manager's table, such as `relationManager:items` |

## Discussions and shared drafts

A discussion's helpers take the path of the record's page, such as `/admin/orders/87101`, or of a page. The draft's broadcast assertions take the record's primary key and sit with the [fakes](#assertions-on-events-and-fakes). See [Test a discussion](events-and-notifications.md#test-a-discussion).

| Helper | Sends |
|---|---|
| [`Discussion(browser, record)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Discussion) | `GET {record}/discussion`, as JSON |
| [`PostMessage(browser, record, message)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#PostMessage) | `POST {record}/discussion`, with a [`MessageInput`](#input-builders) |
| [`MentionCandidates(browser, record, search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#MentionCandidates) | `GET {record}/discussion/mentions?search=…` |
| [`PageDiscussion(browser, page)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#PageDiscussion), [`PostPageMessage(browser, page, message)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#PostPageMessage) | The same on a page's discussion |
| [`ReadDiscussionThread(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadDiscussionThread), [`ReadDiscussionPosted(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadDiscussionPosted), [`ReadMentionCandidates(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadMentionCandidates) | Nothing: they return the `schema.DiscussionThread`, `schema.DiscussionPosted` or `[]schema.DiscussionUser` that the response answers, checked against the contract |
| [`CollaborationDraft(browser, record, field)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CollaborationDraft) | `GET {record}/fields/{field}/collaboration` |
| [`StartDraft(browser, record, field, update)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StartDraft), [`SyncDraft(browser, record, field, update)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#SyncDraft) | `POST {record}/fields/{field}/collaboration`, with the Yjs update in its first encoding |
| [`ReadDraft(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadDraft) | Nothing: it returns the draft's state that `CollaborationDraft` answers, or `nil` before the document has a draft |

## The query string, the panel and the tenant

The query string, the panel and the tenant are parts of the path that a request goes to: `/admin/orders?search=8700&sort=-placed_at`, another panel's `/warehouse/rates`, or `/shops/audio/orders` under the store whose route key is `audio`. [Query strings and saved-view state](../../shared/records.md#query) lists a table's parameters. These helpers carry what a path doesn't.

| Helper | Does |
|---|---|
| [`ResourceAt(url)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ResourceAt) | Takes a nested resource's whole path, such as `/admin/orders/10263/order-items`, which keeps its parent record's route key for its pages, writes and actions |
| [`CallActionAsShown(browser, record, name, version, input)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CallActionAsShown) | Sends the record's version that the page showed, which the action's state on that page holds |
| [`TableRecordVersion(t, list, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#TableRecordVersion) | Returns the version of a record that a list carries, which `UpdateColumn` sends back |
| [`InTenant(t, ctx, panel, &tenant)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InTenant) | Returns `ctx` inside the panel under the tenant, as the panel's `InTenant` does, so the test's own code reaches the tenant's records, such as a resource's `ScopedQuery` or its URLs |

## Assertions on a page

A reader checks a page's props, flash and errors against the contract, then returns a value whose assertions chain and name the page's component and URL when they fail. Laravel Go's [Inertia assertions](https://laravel.com/go/docs/0.x/testing#testing-inertia-pages) read the rest, apart from `AssertInertia`, which is for [the pages of your application](set-up.md#import-the-preludes).

| Helper | Reads |
|---|---|
| [`ReadFormPage(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadFormPage) | A create, edit or View page, or a list with its create form and a simple resource's edit modal, as a [`FormPage`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage) |
| [`ReadList(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList) | A list page, or a partial reload of its table, as a [`ListPage`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ListPage) |
| [`ReadRelationManager(t, response, relation)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadRelationManager) | The table of the manager of `relation` on an edit or View page with its tab open, or a partial reload of its prop, as a [`RelationManagerTable`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RelationManagerTable) |
| [`ReadInfolist(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadInfolist) | A View page's infolist, or the entries beside another page's fields, as an [`InfolistPage`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InfolistPage) |
| [`ReadPage[P](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadPage) | Returns the page's props read into `P`, the `schema` type of the page's props, such as `schema.ResourcesIndexProps`, `schema.DashboardProps` or a custom page's `schema.HostPageProps`. A page of another kind fails the test |
| [`LoadTable(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#LoadTable) | Returns the list with its records, after the partial reload that a lazily loaded table sends after its first paint. A list that holds its records already returns as it is |
| `AssertProp(path, want)`, `AssertPropCount(path, n)`, `AssertPropMissing(path)`, `Prop[T](path)` | Laravel's. Check the value, the number of items or the absence at a prop's dotted path, or return the value |
| `ReloadOnly(props...)` | Laravel's. Asks again for the props that it names, with the page's asset version, and returns the reloaded page |

A `FormPage`'s assertions take a field by its name, inside a layout or not, and a field of a list's items by its path through the list, such as `items.product_id`.

| Method of `FormPage` | Passes when |
|---|---|
| [`AssertFormFieldExists(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldExists), [`AssertFormFieldDoesNotExist(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldDoesNotExist) | The form has the field, or lacks it, as `VisibleFor` leaves it out for the user |
| [`AssertFormFieldHidden(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldHidden), [`AssertFormFieldVisible(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldVisible) | The page hides the field, on its operation or over the values that the form starts with, or shows it |
| [`AssertFormFieldDisabled(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldDisabled), [`AssertFormFieldEnabled(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldEnabled) | The field starts disabled, or enabled |
| [`AssertFormFieldReadOnly(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertFormFieldReadOnly) | The field is read-only, as `ReadOnly` or `EditableFor` makes it |
| [`AssertHasFormErrors(columns...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertHasFormErrors), [`AssertHasNoFormErrors()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.AssertHasNoFormErrors) | The page shows a validation error on each of those fields, or none, as after a save that `SubmittedFrom` sent |
| [`Field(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.Field) | Returns the field's props, such as `field["maxLength"]` |
| [`Submitted()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormPage.Submitted) | Returns what the form submits as the page opens, the record's values or the fields' defaults, for a save that changes a field or two |

A `ListPage` and a `RelationManagerTable` share these assertions, which take a record by its route key.

| Method | Passes when |
|---|---|
| `AssertCanSeeTableRecords(keys...)`, `AssertCanNotSeeTableRecords(keys...)` | The rows include, or leave out, those records |
| `AssertCountTableRecords(count)` | The paginator has that total, or the page has that many rows for simple and cursor pagination |
| `AssertTableColumnExists(name)`, `AssertTableFilterExists(name)` | The table has the column, or the filter that reads `filter[name]` |
| `AssertRecordAllowed(ability, key)`, `AssertRecordForbidden(ability, key)` | The table lets the user view, update or delete the record, by a `schema.RecordAbility` such as `schema.RecordAbilityUpdate`, or doesn't |
| `AssertRecordActionVisible(key, name)`, `AssertRecordActionHidden(key, name)` | The row shows the action, enabled or not, or hides it |
| `AssertRecordActionEnabled(key, name)`, `AssertRecordActionDisabled(key, name, tooltip)` | The row shows the action enabled, or disabled with that tooltip. An empty tooltip isn't compared |
| `AssertRecordActionHasURL(key, name, url)` | The row's action leads to `url` |
| `AssertCellEnabled(key, name)`, `AssertCellDisabled(key, name)`, `AssertCellLabel(key, name, label)` | The row's cell of the column is editable, or read-only, or shows that label for its value |
| `AssertBulkActionVisible(name)`, `AssertBulkActionHidden(name)` | The selection bar offers the action on a record of the page, or doesn't |
| `AssertBulkActionAllowed(key, name)`, `AssertBulkActionNotAllowed(key, name)` | The selection bar's action may run on that record, or may not |
| `AssertHeaderActionVisible(name)`, `AssertHeaderActionHidden(name)` | The table's header shows the action, such as `create` or `attach`, or hides it |
| `AssertActionHasLabel(name, label)` | The record, toolbar or header action has that label |
| `Keys()`, `RecordActionState(key, name)` | Return the route keys of the rows in their order, or the state of a row's action, with the record's version that `CallActionAsShown` takes |

An `InfolistPage` takes an entry by its column's name, as `total`, its relationship's column, as `customer.name`, or its computed state's name.

| Method of `InfolistPage` | Passes when |
|---|---|
| [`AssertInfolistEntryExists(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InfolistPage.AssertInfolistEntryExists) | The page has the entry |
| [`AssertInfolistEntryHidden(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InfolistPage.AssertInfolistEntryHidden) | The page hides the entry, so it receives nothing of its state |
| [`AssertInfolistEntryState(name, expected)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InfolistPage.AssertInfolistEntryState) | The entry shows that state, compared as JSON |
| [`Entry(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#InfolistPage.Entry) | Returns the entry's props |

These functions read a page of any reader:

| Function | Passes when |
|---|---|
| [`AssertRecordActionVisible(t, page, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordActionVisible), [`AssertRecordActionHidden(t, page, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordActionHidden) | An edit or View page's header shows the action on its record, and returns its state, or hides it |
| [`AssertRecordActionEnabled(t, page, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordActionEnabled), [`AssertRecordActionDisabled(t, page, name, tooltip)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordActionDisabled) | That header shows the action enabled, or disabled with that tooltip, an empty one not compared |
| [`AssertRecordActionHasURL(t, page, name, want)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordActionHasURL) | That header's action leads to `want` |
| [`AssertHeaderActionVisible(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertHeaderActionVisible), [`AssertHeaderActionHidden(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertHeaderActionHidden) | The header of a resource's page shows the action, or hides it |
| [`AssertPageActionVisible(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPageActionVisible), [`AssertPageActionHidden(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPageActionHidden) | The header of a schema page, a custom page or a dashboard shows the action, and returns its state, or hides it |
| [`AssertPageActionEnabled(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPageActionEnabled), [`AssertPageActionDisabled(t, response, name, tooltip)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPageActionDisabled) | That header shows the action enabled for the user, or disabled with that tooltip, an empty one not compared |
| [`AssertActionHasLabel(t, response, name, label)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActionHasLabel) | The action has that label, wherever the page shows it |
| [`AssertActionHalted(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActionHalted) | The run that led to the page halted with a danger toast, which keeps its modal open |
| [`AssertNotified(t, response, status, title)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNotified), [`AssertNotification(t, response, notification)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNotification), [`AssertNotNotified(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNotNotified) | A toast has that `schema.Status` and title, or is that `*halogen.Notification` whole, or there is none |
| [`Toasts(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Toasts) | Returns the page's toasts as `[]schema.Notification` |
| [`UndoURL(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#UndoURL), [`ToastActionURL(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ToastActionURL), [`AssertNoToastAction(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNoToastAction) | Returns the URL that a toast's **Undo** or named action posts to, or passes when no toast offers the action |
| [`SavedViews(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#SavedViews), [`SavedView(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#SavedView), [`AssertSavedViewMissing(t, response, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertSavedViewMissing) | Returns the list's **Views** menu or one of its views, or passes when it holds none of that name |
| [`AssertWidgetVisible[W](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertWidgetVisible), [`AssertWidgetHidden[W](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertWidgetHidden) | The page shows the user the widget `W`, or doesn't and holds none of its data |
| [`StatsOverviewData[W](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StatsOverviewData), [`ChartData[W](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ChartData), [`TableWidgetData[W](t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#TableWidgetData), [`CustomWidgetData[W, D](t, response, schema)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#CustomWidgetData) | Returns the widget's data from the page, or from the partial reload that the browser sends for a widget that loads after it |
| [`AssertRenderHookProps(t, response, component, schema)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRenderHookProps) | The props that a render hook's `PropsFunc` computes for this request are what the component's `.schema.json` describes, and returns them |
| [`LiveProps(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#LiveProps) | Returns the page's live props by their paths, each with the broadcasts that reload it |
| [`ReadAIAccess(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadAIAccess) | Returns the `schema.AIAccessState` that a page whose form places `form.NewAIAccess`, or a user's View page, shows |

## Global search assertions

Send the search with `GlobalSearch(browser, base, search)`, then read the answer with `AssertGlobalSearch`. The other assertions take the groups that it returns: a resource's group by its slug, a search provider's by its ID.

| Function | Does |
|---|---|
| [`AssertGlobalSearch(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearch) | Checks every group against the contract and returns them, as `[]halogen.GlobalSearchGroup` |
| [`AssertGlobalSearchGroup(t, groups, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearchGroup), [`AssertGlobalSearchGroupMissing(t, groups, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearchGroupMissing) | Returns a resource's results, failing when its group is missing, or checks that the palette left the group out |
| [`AssertGlobalSearchResultURL(t, groups, slug, location)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearchResultURL) | Returns the resource's result that links to `location` |
| [`AssertGlobalSearchResultMissing(t, groups, location)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearchResultMissing) | Checks that no result links to `location` |
| [`AssertGlobalSearchProviderResults(t, groups, id, titles...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertGlobalSearchProviderResults) | Checks that a search provider's group holds those titles, in order |
| [`GlobalSearchProviders(groups)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#GlobalSearchProviders) | Returns the IDs of the search providers that have a group, in their order |

## JSON answers

The helpers that read JSON check it against the contract, as `ActionModal`, the discussions' readers and the form state's answers do. Decode an answer that no helper reads with Laravel's `JSON[T]()`, such as a select's options with `JSON[[]schema.SelectOption]()`, and check it with `Validate`.

| Function | Does |
|---|---|
| [`ReadSelectTable(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadSelectTable) | Returns the `schema.SelectTable` that a select with `TableSelect` and a manager's `SelectTable` and `LinkableTable` answer: the related resource's table, the page of its records and the option of each |
| [`Validate(definition, value)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#Validate) | Reports where `value`, JSON, isn't what the contract's definition describes, such as `Validate("uploads.schema.json#/$defs/UploadToken", []byte(response.Body))` for an upload's token. It returns `nil` when it is |

A JSON request's `422`, such as an option form's save or a cell's write, holds its errors by field, which Laravel's `AssertUnprocessable().AssertInvalid(fields...)` reads.

## Form state responses

Live fields and form actions answer a change of the form that writes no record. `FormState.Send` returns a `FormStateResponse`, and `FormAction.Send` a `FormActionResponse`.

| Method | Does |
|---|---|
| [`FormStateResponse.AssertSet(name, value)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormStateResponse.AssertSet), [`FormActionResponse.AssertSet(name, value)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormActionResponse.AssertSet) | Passes when the change set the field to that value, as the field submits it |
| [`FormStateResponse.AssertNotSet(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormStateResponse.AssertNotSet), [`FormActionResponse.AssertNotSet(name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormActionResponse.AssertNotSet) | Passes when the change left the field as the user had it |
| [`FormStateResponse.Patch()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormStateResponse.Patch) | Returns the whole `schema.FormStatePatch`: the values written and each touched field's state |
| [`FormActionResponse.Result()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormActionResponse.Result) | Returns the whole `schema.FormActionResult`: the form's changes, the toast and the page that the action leads to |
| [`FormActionResponse.AssertNotification(status, title)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormActionResponse.AssertNotification) | Passes when the form action shows a toast of that status and title |
| [`FormActionResponse.AssertRedirect(to)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormActionResponse.AssertRedirect) | Passes when the form action leads to `to` |

## Inputs [#input-builders]

A form's input is a `map[string]any` of its fields by name, and an import's mapping a `map[string]string` from each of its columns to the file's header. These types carry what a map can't.

| Type | Built with |
|---|---|
| [`FormState`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormState) | `Resource.FormState(state)`, `RelationManager.FormState(state)` or `ActionFormState(action, state)`, then [`Record(key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormState.Record), [`Set(name, value)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormState.Set) with an item's field by its path, as `items.0.product_id`, and [`Send(t, browser)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormState.Send) |
| [`FormAction`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormAction) | `Resource.FormAction(name, state)`, then [`Record(key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormAction.Record) and [`Send(t, browser)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FormAction.Send) |
| [`ExportChoice`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ExportChoice) | The fields `Query`, the list's query string, `Columns`, `Format`, `Keys`, `Except` with every matching record selected, and `Options`, the input of the dialog's options. `Columns` left `nil` exports the columns that the dialog starts with checked |
| [`View`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#View) | The fields `Name`, `Query`, `Layout`, `Shared` and `IsDefault` |
| [`MessageInput`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#MessageInput) | [`NewMessageInput(body)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewMessageInput), then [`ReplyTo(id)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#MessageInput.ReplyTo), [`Mention(user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#MessageInput.Mention) and [`MentionKey(key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#MessageInput.MentionKey), the last for a forged mention |
| [`StoreFixtures`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures) | [`NewStoreFixtures(&user, key, keys...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewStoreFixtures), with `key` a function that points to the record's key field, then [`Search(text, keys...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures.Search), [`Sort(field)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures.Sort), [`Outside(key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures.Outside), [`Create(data)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures.Create) and [`Update(key, data)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#StoreFixtures.Update), with a `form.FormData` of the record |

## Export and import rows [#rows-without-a-request]

`ImportRow` runs an import's access and conversion without a request. An export's rows come from the file that its request streams. See [export and import tests](exports-and-imports.md).

| Helper | Does |
|---|---|
| [`ExportRows(t, browser, list, choice)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ExportRows) | Starts the export of the list as its dialog does, and returns the rows of the CSV file that it streams, its header first |
| [`ReadCSV(t, file)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadCSV) | Returns the rows of a CSV file that an export or an import wrote, without its byte order mark |
| [`ImportRow(t, ctx, panel, tenant, resource, &user, row, mapping)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportRow) | Writes one row into the resource whose slug is `resource`, in the panel whose ID is `panel` and under the tenant whose route key is `tenant`, as a job of the import's batch writes it, with no file, queue or notification. It returns its [`ImportOutcome`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportOutcome), [`ImportOutcomeImported()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportOutcomeImported) or [`ImportOutcomeFailed(reason)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportOutcomeFailed) with the reason that the file of failed rows gives, and an error as the import's request fails |
| [`ImportRowWith(t, ctx, panel, tenant, resource, &user, row, mapping, options)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImportRowWith) | The same, with the input of the import's options |
| [`RunImportWorkflow(t, client, workflows, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RunImportWorkflow) | Runs the recorded import's workflow in the test, as a worker would, until it finishes or waits for the batch of its chunks |

## Checks of a whole panel or extension

Boot checks cover declarations, smoke tests the basic requests and snapshots each role's view of the schema. The conformance checks hold a plugin, a record store, a renderer, a theme or an icon set to its contract. See [extension tests](extensions.md).

| Function | Checks |
|---|---|
| [`AssertPanelBoots(t, panel)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPanelBoots) | The panel boots, with the report of every problem that its `Register` finds |
| [`AssertResourceBoots(t, resource)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertResourceBoots) | The resource boots on its own: its form and table resolve over its model, and its policy, pages and actions agree |
| [`ResourceSchema(t, ctx, resource)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ResourceSchema) | Returns the `schema.Resource` that the resource's pages draw for the user on `ctx` |
| [`AssertResourceSmoke(t, client, panel, resource, &user, create, denied...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertResourceSmoke) | The resource works end to end for `user`, and refuses each denied user what the policy denies them |
| [`AssertNestedResourceSmoke(t, client, panel, resource, &user, parent, create, denied...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNestedResourceSmoke) | The nested resource works end to end under the parent record whose route key is `parent`, as `AssertResourceSmoke` checks a resource of its own |
| [`AssertSchemaSnapshot(t, client, panel, resource, &user, role)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertSchemaSnapshot) | The role's view of the resource matches `testdata/snapshots/<slug>.<role>.json` beside the test |
| [`AssertTenantIsolation(t, client, panel, resource, &user, own, &record)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertTenantIsolation) | No request under `own` reaches `record`, a record of another tenant, or writes to it |
| [`AssertStoreTenantIsolation(t, client, panel, resource, stored, &user, own, &record)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertStoreTenantIsolation) | The same for a resource whose records a store keeps, which `stored` reads past its scope |
| [`AssertTenantOwns(t, client, panel, resource, &user, own, forged, foreign...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertTenantOwns) | A create belongs to `own` whatever its ownership column says, and another tenant's relationship values are refused |
| [`AssertCustomProps(t, component, schema, props...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertCustomProps) | The props that `props`, parts of a page, give each custom field, column, entry or render hook named `component`, set once, are what its `.schema.json` describes |
| [`AssertPluginConforms(t, panel, id, schemas)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertPluginConforms) | The plugin whose ID is `id`, as `panel` adds it, meets the panel's contract, and its components' props match their schemas in `schemas` |
| [`AssertStoreConforms(t, ctx, store, fixtures)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertStoreConforms) | The record store keeps the store contract, over its [`StoreFixtures`](#input-builders) |
| [`AssertRendererConforms(t, renderer)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRendererConforms) | The renderer keeps the renderer contract: its ID, schema version, bundle files, Vite manifest, shared modules, a manifest entry for each page, its stubs and its stylesheet |
| [`AssertThemeConforms(t, theme, renderer)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertThemeConforms) | The theme loads only its own files, sets and selects only what its version of the [theme contract](../../extending/themes.md#the-theme-contract) holds, and over the renderer's stylesheet keeps core's contrast rules in light and dark mode and every density |
| [`AssertIconSetConforms(t, set)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertIconSetConforms) | The [icon set](../../panels/branding.md#icon-sets) keeps a set's rules, which the panel's boot checks too, and gives every `IconAlias` of this Halogen's contract a custom icon that it draws |
| [`NewFixtureRenderer()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFixtureRenderer) | Nothing: it returns a renderer over a static bundle, for the panel of a test that draws no page |

A plugin module has no application of its own. Its tests declare a user type and build `laravel.Options` themselves, as [Test a plugin module](extensions.md#test-a-plugin-crate) shows. A panel with a queued action shows database notifications: [`FixtureNotifications()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FixtureNotifications) returns the test kit's own, for users of any type, in the table that [`FixtureMigrations`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FixtureMigrations) creates among `laravel.Options.Migrations`.

## Assertions on events and fakes

Install the framework's fake before the operation, with its package's `New(client)`. The event fake records events instead of running their listeners, so a test of the activity log or an undo runs without it. An event dispatched inside a transaction is recorded once the transaction commits. See [event tests](events-and-notifications.md).

A queued action's run is one batch of jobs, whether it runs a record's action, a selection's, a list's header action or a page's. The queue fake holds the batch, and the test runs its jobs one at a time with `client.Attempt`, then its callbacks with `RunBatchFinally`. See [Test a queued action](actions.md#test-a-queued-action).

| Function | On | Asserts |
|---|---|---|
| [`AssertWriteEvent[E](t, events, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertWriteEvent) | `eventtest.New(client)` | A write event that `match` accepts: `halogen.RecordCreated`, `RecordUpdated`, `RecordDeleted`, `FilesNotDeleted` or `PageSaved` |
| [`AssertActionEvent[E](t, events, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActionEvent) | The event fake | An action's run: `halogen.ActionRan`, `BulkActionRan`, `ResourceActionRan`, `PageActionRan` or `PanelActionRan` |
| [`AssertSecurityEvent[E](t, events, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertSecurityEvent) | The event fake | A security event, such as `halogen.LoginFailed` |
| [`AssertDatabaseNotificationSent[T](t, notifications, user, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDatabaseNotificationSent), [`AssertDatabaseNotificationNotSent[T](t, notifications, user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDatabaseNotificationNotSent) | `notificationtest.New(client)` | A notification of type `T` in the user's database notifications, or none |
| [`AssertRecordBroadcast(t, broadcasts, slug, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertRecordBroadcast), [`AssertNotificationBroadcast(t, broadcasts, user, title)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNotificationBroadcast) | `broadcasttest.New(client)` | A record's change on its channel, by its primary key, or a notification on the user's private channel |
| [`AssertActionQueued(t, queue, slug, action)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActionQueued), [`AssertBulkBatch(t, queue, jobs)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertBulkBatch) | `queuetest.New(client)` | The batch of a queued run of the action, which the first returns, or a batch of that many jobs: one for each 100 selected records, or one for a record action, a collection action or an action on no record |
| [`QueuedRun(t, queue, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#QueuedRun), [`QueuedRelationManagerRun(t, queue, slug, relation)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#QueuedRelationManagerRun), [`QueuedRunFinish(t, queue, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#QueuedRunFinish) | The queue fake | Return the batch of the last queued run of a resource's own actions, the list's header among them, of a page's header actions or of a relation manager's, and the job that tells the user how it went. A page's run goes by the page's path, as `website/settings` |
| [`AssertQueuedOutcome(t, ctx, batch, key, want)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertQueuedOutcome) | A recorded batch | A record's `schema.Outcome` after the jobs run and before the finishing job |
| [`RunBatchFinally(t, ctx, batch, cancelled)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RunBatchFinally), [`RunBatchThen(t, ctx, batch)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RunBatchThen), [`RunBatchCatch(t, ctx, batch, err)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#RunBatchCatch) | A recorded batch | Run its callbacks as the queue does once its jobs have run, once each succeeded, or once one failed for good |
| [`QueuedExportPlan(t, queue, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#QueuedExportPlan), [`AssertExportQueued(t, queue, slug, ranges)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertExportQueued), [`QueuedExportFinish(t, queue, slug)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#QueuedExportFinish) | The queue fake | The plan job of a queued export, its batch of that many range jobs, and the job that writes the file and sends its link |
| [`AssertImportQueued(t, queue, slug, chunks)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertImportQueued) | The queue fake | The batch of an import's chunks, with a job for each |
| [`AssertActivityQueued[J](t, queue, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActivityQueued) | The queue fake | Returns the job that will write a matching entry of the activity log |
| [`AssertActivityLogged(t, ctx, log, panel, slug, key, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActivityLogged), [`AssertActivityNotLogged(t, ctx, log, panel, slug, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertActivityNotLogged) | The panel's activity store | An entry of the record's timeline that `match` accepts, which it returns, or an empty timeline. `panel` is the panel's path, such as `/admin` |
| [`AssertDiscussionNotified(t, notifications, user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionNotified), [`AssertDiscussionNotifiedWhere(t, notifications, user, match)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionNotifiedWhere), [`AssertDiscussionNotNotified(t, notifications, user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionNotNotified) | The notification fake | A discussion's message notified the user, with a notification that `match` accepts, or didn't |
| [`DeliverDiscussionNotification(t, ctx, notifications, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#DeliverDiscussionNotification) | The notification fake | Delivers the queued notification as the worker does, which checks the user's access again |
| [`AssertDiscussionMailed(t, emails, user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionMailed), [`AssertDiscussionNotMailed(t, emails, user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionNotMailed) | `mailtest.New(client)` | A discussion's notification was mailed to the user's address, or wasn't |
| [`AssertDiscussionBroadcast(t, broadcasts, slug, key)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDiscussionBroadcast) | The broadcast fake | A message of the record's discussion changed, on the record's channel |
| [`AssertDraftSynced(t, broadcasts, slug, key, field)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDraftSynced), [`AssertDraftNotSynced(t, broadcasts, slug, key, field)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertDraftNotSynced), [`AssertAttachmentsSettled(t, broadcasts, slug, key, field)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertAttachmentsSettled) | The broadcast fake | An update reached the draft and wrote no record, or didn't reach it, or a save put the images' stored paths in place of their tokens |

## A screen's rules

`halogentest.ResolveScreen` resolves a screen of the assistant's `show-screen` as the tool does for a user, in the panel and under the tenant that it names, with no conversation and no provider. A test of what a [screen](../../integrations/screens.md) refuses or shows reads its answer.

| Function | On | Gives and asserts |
|---|---|---|
| [`ResolveScreen(t, ctx, panel, tenant, user, screen)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ResolveScreen) | `halogentest` | A [`*ScreenResolution`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ScreenResolution): the `View` as the user sees it, and each fault with its `Path` and `Message` |
| [`AssertResolved()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ScreenResolution.AssertResolved) | `*ScreenResolution` | No fault refuses the screen |
| [`AssertFault(path, message)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ScreenResolution.AssertFault) | `*ScreenResolution` | The screen is refused with `message` at `path`, such as `parts[0].stats[0].column` |
| [`AssertScreen(see)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ScreenResolution.AssertScreen) | `*ScreenResolution` | `see` holds for the parts as the user sees them |

## Stand-ins for providers

A plugin that fills one of the panel's provider contracts tests it beside a stand-in, and an application tests a panel that a plugin's provider joins. Each constructor returns a pointer, so the panel and the test share what the stand-in records. See [extension tests](extensions.md).

| Stand-in | Builds with | Asserts |
|---|---|---|
| [`FakeExportFormat`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeExportFormat), an export format that writes a line of JSON for each row | [`NewFakeExportFormat(id, extension)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeExportFormat), offered by the export's `Formats` and chosen by `ExportChoice.Format` | [`AssertWrote(t, headers, rows)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeExportFormat.AssertWrote), [`AssertNothingWritten(t)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeExportFormat.AssertNothingWritten) |
| [`FakeGlobalSearchProvider`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeGlobalSearchProvider), a search provider with fixed results | [`NewFakeGlobalSearchProvider[U](id, label)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeGlobalSearchProvider) and [`Result(title, url)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeGlobalSearchProvider.Result), given to `Panel.GlobalSearchProviders` | [`AssertSearched(t, search)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeGlobalSearchProvider.AssertSearched), [`AssertNothingSearched(t)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeGlobalSearchProvider.AssertNothingSearched), [`Searches()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeGlobalSearchProvider.Searches) |
| [`FakeMultiFactorAuthenticationProvider`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider), a second factor that sends nothing and accepts one code, `123456` by default | [`NewFakeMultiFactorAuthenticationProvider[U](id)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeMultiFactorAuthenticationProvider), [`Code(code)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider.Code) and [`Enable(&user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider.Enable), given to `Panel.MultiFactorAuthenticationProvider` | [`AssertPreparedFor(t, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider.AssertPreparedFor), [`AssertVerifiedFor(t, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider.AssertVerifiedFor), [`AssertNothingPrepared(t)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeMultiFactorAuthenticationProvider.AssertNothingPrepared) |
| [`FakeTranslations`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeTranslations), a [translation driver](../../forms/translatable-fields.md) over the JSON maps themselves, for a panel that installs no translations plugin | [`NewFakeTranslations()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeTranslations), [`Translates[M](columns...)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeTranslations.Translates) and [`Fallback(locale)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeTranslations.Fallback), given to `Panel.TranslationDriver` | Nothing: a test reads the columns back |

Two more stand in for the parties whose keys sign what the panel verifies.

| Stand-in | Builds with | Gives |
|---|---|---|
| [`FakeIdentityProvider`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeIdentityProvider), an organization's identity provider for [enterprise-managed authorization](../../integrations/oauth.md#enterprise), with an ES256 key that it generates | [`NewFakeIdentityProvider(t, issuer, kid)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeIdentityProvider) | [`JWKSet()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeIdentityProvider.JWKSet), which Laravel Go's HTTP fake serves at the address that the panel trusts, and [`IDJAG(t, claims)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeIdentityProvider.IDJAG), an ID-JAG signed with its key, whose `iss` is the issuer unless `claims` give one |
| [`FakeAuthenticator`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeAuthenticator), a device with one passkey that signs for `APP_URL`, as the panel asks | [`NewFakeAuthenticator()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeAuthenticator), or [`NewFakeAuthenticatorWithID(id)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewFakeAuthenticatorWithID) for a second device | [`Create(t, ctx, options)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeAuthenticator.Create), the credential for a registration's options, and [`Get(t, ctx, options, counter)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#FakeAuthenticator.Get), the assertion for a challenge's or a passkey login's, with a counter that grows with each use |

## Account helpers

These helpers give a test client a session state, read the codes and links that the account flows mail, and check an impersonation. See [account-flow tests](accounts.md).

| Helper | Does |
|---|---|
| [`WithMultiFactorChallengePassed(ctx, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#WithMultiFactorChallengePassed) | Returns a context that acts as the user past a passed challenge, for `client.WithContext` |
| [`AppAuthenticationCode(t, ctx, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AppAuthenticationCode) | The code that the user's authenticator app shows on the test clock |
| [`EmailAuthenticationCode(t, emails, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#EmailAuthenticationCode) | The last code that the challenge queued for the user, failing when it queued none |
| [`WithPasswordConfirmed(client, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#WithPasswordConfirmed) | Starts a session in which the user confirmed their password at the test clock's time, for a client that acts as the user |
| [`ConfirmPassword(browser, panel, password)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ConfirmPassword) | Submits the password to the confirmation of the panel at `panel`, such as `/admin` |
| [`ImpersonatedBy(client, panel, &admin, &user)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImpersonatedBy) | Starts a session in which `admin` acts as `user` from the panel at `panel`, as an impersonation starts one, for a client that acts as `user` |
| [`ImpersonationURL(t, response)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ImpersonationURL), [`AssertImpersonating(t, page, name, stop)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertImpersonating), [`AssertNotImpersonating(t, page)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#AssertNotImpersonating) | Read the signed link of an impersonation, check whom the page shows and its stop link, or check that the page has none |
| [`EmailChangeLinks(t, emails, old, email)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#EmailChangeLinks) | Checks that both addresses got their mail, and returns the links that verify and revert the change |
| [`VerificationLink(t, emails, email)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#VerificationLink) | The last verification link queued for `email` |

## HTTP conformance cases

Package [`conformance`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance) of the test kit runs the cases of `conformance/http`, which The Forge and Shop answer in Rust and Go. `RunEach` runs each case as a subtest named by its path without `.json`, such as `lists/search`, on an application that the test opens for the case with the case's environment.

| Function or method | Does |
|---|---|
| [`ReadHTTPCases(t, directory)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#ReadHTTPCases) | Reads every case beneath the directory, and checks each against the format's `case.schema.json` |
| [`Names()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#HTTPCases.Names), [`Case(t, name)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#HTTPCases.Case) | The cases' names in order, or one case |
| [`ReadKnownMissing(t, path)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#ReadKnownMissing) | Reads the cases that the application doesn't pass yet, each with the phase that passes it, as a [`KnownMissing`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#KnownMissing) |
| [`RunEach(t, names, missing, open)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#HTTPCases.RunEach) | Runs each case on the client and the [`ActAs`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#ActAs) that `open` returns for the case's `env`. A case that `missing` lists is skipped while it fails, and fails once it passes |
| [`ActAsFirst[U](t, ctx, column)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#ActAsFirst) | Signs a persona in as the user with the lowest key whose `column` holds it, past the multi-factor challenge |
| [`Run(t, client, actAs)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#HTTPCase.Run), [`Check(client, actAs)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#HTTPCase.Check) | Runs one case and fails at its first difference, or returns that difference as an error |

Each persona keeps its own cookies between steps. Expected objects match exactly unless `$etc: true` permits additional keys. `$any` matches any value, `$absent` a key that isn't there, and `{ "$contains": [..] }` a list that holds an item for each of its own. `{ "$capture": "token" }` keeps a header's text, or a text or a number of a JSON body or of a page's props or flash, which a later step sends as `{token}` in its path, a header or its JSON body. `"{token}"` alone in a body is the value itself, so a number stays one. A step's response accepts a difference on purpose in its `go` field, with a note. A failure names the case, the step and each mismatch, and the expected values come from the contract and Halogen's rules.

The package also runs Halogen's own builder parity, `ReadParity` with its `AssertCoverage` and `AssertBuilds`, which an application doesn't call.

## The development server

[`DevMCP`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#DevMCP) calls the tools of [`halogen:mcp`](../../getting-started/coding-agents.md) without its transport, and a test needs no build tag for it.

| Function or method | Does |
|---|---|
| [`NewDevMCP(t, client)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#NewDevMCP) | Opens the application's server |
| [`ToolNames()`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#DevMCP.ToolNames) | The tools that it lists: none where `APP_ENV` is neither `local` nor `testing` |
| [`Call(name, arguments)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#DevMCP.Call) | Calls a tool with a map, and returns its answer as `jsontext.Value` or the error that it tells the agent. It fails the test when the server has no such tool, or the answer isn't what the tool says of it |
| [`conformance.AssertDevMCPCases[U](t, client, path, column)`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance#AssertDevMCPCases) | Runs the cases of a file such as `conformance/dev-mcp/cases.json`, each persona being the user with the lowest key whose `column` holds it |

## The test packages [#the-prelude]

Go has no prelude: a test imports each package that it calls. Your application's `tests.New(t)` returns Laravel Go's `*laraveltest.Client`, and a helper that sends a request takes its `Client` field, a `*webtest.Client`.

| Package | Import path | What a test takes from it |
|---|---|---|
| `halogentest` | `halogenhq.dev/halogen/halogentest` | The helpers on this page |
| `conformance` | `halogenhq.dev/halogen/halogentest/conformance` | The [HTTP cases' runner](#http-conformance-cases) and the development server's cases |
| `laraveltest` | `go.laravel.com/laraveltest` | The test client: `ActingAs`, `WithContext`, `Context` and `Attempt` |
| `webtest` | `go.laravel.com/webtest` | The browser and its responses: `Get`, `PostJSON`, `AssertOK`, `AssertProp` and `JSON[T]` |
| `eventtest`, `notificationtest`, `broadcasttest`, `queuetest`, `mailtest`, `workflowtest`, `httpclienttest` | `go.laravel.com/eventtest` and its siblings | The fakes that the [assertions on fakes](#assertions-on-events-and-fakes) read |
| `schema` | `halogenhq.dev/halogen/schema` | Statuses such as `schema.StatusSuccess`, record abilities such as `schema.RecordAbilityUpdate`, and the types that the readers return |
| `halogen` | `halogenhq.dev/halogen` | The events, such as `halogen.RecordUpdated`, and `halogen.NewNotification` for `AssertNotification` |

## See also

- Explanation: [Testing a panel](index.md)
- Testing: [Test pages, dashboards and widgets](pages-and-widgets.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- How-to: [Test server extensions and stores](extensions.md)
