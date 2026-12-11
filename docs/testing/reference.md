---
title: halogen::testing
description: Look up typed panel requests, page and JSON assertions, contract checks and assertions on framework fakes.
type: reference
related:
  - testing/set-up
  - testing/resources
  - testing/actions
  - testing/smoke-tests
---

`halogen::testing` supplies typed panel requests, assertions on pages and on the JSON of the panel's endpoints, contract checks and assertions on framework fakes. Use [docs.rs](https://docs.rs/halogen/latest/halogen/testing/index.html) for signatures.

## Requests to a resource

Start with `app.halogen()`, which selects the default `Admin` panel through a [`TestPanel`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html). Resource helpers return the framework's `TestRequest`; authenticate it and await it as any request. The tables use Shop's `/admin` path and its records' route keys, and the resources' slugs and the actions' IDs that their names derive.

| Helper | Sends |
|---|---|
| [`index::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.index) | `GET /admin/orders` |
| [`create::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create) | `GET /admin/orders/create`, or for a simple resource `GET /admin/categories?create=1`, its list with the create modal open |
| [`show::<OrderResource>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.show) | `GET /admin/orders/{key}`, the View page |
| [`edit::<OrderResource>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit) | `GET /admin/orders/{key}/edit`, or for a simple resource `GET /admin/categories?edit={key}` |
| [`options::<OrderResource>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.options) | `GET /admin/orders/fields/{field}/options`, a relationship select's options |
| [`filter_options::<ProductResource>(filter)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_options) | `GET /admin/products/filters/{filter}/options`, a relationship filter's options |
| [`option_form::<OrderResource>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.option_form) | `GET /admin/orders/fields/{field}/option-form`, the select's create form |
| [`edit_option_form::<OrderResource>(field, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_option_form) | `GET /admin/orders/fields/{field}/option-form/{key}`, the select's edit form |
| [`global_search(search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.global_search) | `GET /admin/global-search?search=…` |

Read the options and the option forms with [`assert_options()`](#json-answers) and [`assert_option_form()`](#json-answers). Guides: [Resource pages and writes](resources.md), [relationship options](forms.md#fetch-a-relationship-selects-options).

## Writes

Write helpers build a resource's requests of typed input, raw JSON, uploads, imports, exports, saved views and undos.

| Helper | Sends |
|---|---|
| [`store::<CustomerResource>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.store) | `POST /admin/customers`, with a `FormData<Customer>` as JSON |
| [`store_raw::<CustomerResource>(json)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.store_raw) | `POST /admin/customers`, with any JSON |
| [`update::<CustomerResource>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update) | `PATCH /admin/customers/{key}`, with a `FormData<Customer>` as JSON |
| [`update_raw::<CustomerResource>(key, json)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_raw) | `PATCH /admin/customers/{key}`, with any JSON |
| [`autosave::<OrderResource>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.autosave) | `PATCH /admin/orders/{key}?_autosave=1` |
| [`update_column::<OrderResource, _>(key, column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_column) | `PATCH /admin/orders/{key}/columns/{name}`, an editable cell's write, with the row's version when `versions` gives it |
| [`create_option::<OrderResource, Customer>(field, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create_option) | `POST /admin/orders/fields/{field}/option-form`, with a `FormData<Customer>` |
| [`update_option::<OrderResource, Customer>(field, key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_option) | `PATCH /admin/orders/fields/{field}/option-form/{key}` |
| [`form_state::<CustomerResource>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.form_state) | A `TestFormState` for `POST /admin/customers/form-state`, built with `set`, `record` and `acting_as`, that answers a `FormStateResponse` |
| [`upload::<ProductResource>(field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.upload) | `POST /admin/uploads`, a multipart form of the resource's slug, the create form's file field and the file, which asks for JSON |
| [`edit_upload::<ProductResource>(key, field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_upload) | The same for the edit form of the record whose route key is `key` |
| [`export::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export) | `POST /admin/orders/exports`, with the query string in the body |
| [`export_with::<OrderResource>(choice)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_with) | `POST /admin/orders/exports`, with the `columns`, `format` and `keys` an `ExportChoice` picks |
| [`import::<CustomerResource>(file, mapping)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.import) | `POST /admin/customers/imports`, a multipart form of the file, named `import.xlsx` or `import.csv` by its bytes, and an `ImportMapping<Customer>` |
| [`save_view::<OrderResource>(choice)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.save_view) | `POST /admin/orders/saved-views`, with the query string and what a `SavedViewChoice` picks |
| [`update_view::<OrderResource>(&id, changes)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_view) | `PATCH /admin/orders/saved-views/{id}`, with what a `SavedViewChanges` sets |
| [`delete_view::<OrderResource>(&id)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.delete_view) | `DELETE /admin/orders/saved-views/{id}` |
| [`undo(&url)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.undo) | `POST /admin/{resource}/undo/{id}`, at the URL that `undo_url()` reads from the run's toast |
| [`forget_undo(&url)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.forget_undo) | `DELETE /admin/{resource}/undo/{id}`, as the toast does when it closes without an undo |

Build typed input with [`FormData::<M>::new()`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html#method.new). The raw helpers send malformed JSON. Give a `version` for a [stale save's check](resources.md#catch-a-stale-save). An upload's token comes from [`assert_upload_token()`](#json-answers).

Guides: [Create, save and delete](resources.md#create-save-and-delete-a-record), [uploads](forms.md#upload-a-file), [saved views](tables.md#test-saved-views), [exports and imports](exports-and-imports.md), [undo](actions.md#undo-a-run).

## Actions

Choose the helper of the action's placement. Each needs the placement's action trait and the action's input type, and posts to the action's ID, which `#[derive(Action)]` derives from the type's name or `#[action(id = "..")]` declares.

| Helper | Sends |
|---|---|
| [`call_action::<OrderResource, MarkAsShipped>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_action) | `POST /admin/orders/{key}/actions/mark-as-shipped`, with the input as JSON and the record's version when `versions` gives it |
| [`call_resource_action::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_resource_action) | `POST /admin/{resource}/actions/{action}`, an action on no record |
| [`call_bulk_action::<OrderResource, MarkSelectedAsShipped>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action) | `POST /admin/orders/bulk-actions/mark-selected-as-shipped`, with `{ "keys": [...], "input": {...} }` |
| [`call_bulk_action_on_matching::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action_on_matching) | The same, with `{ "all": true, "input": {...} }` over the query string's matches |
| [`call_bulk_action_on_matching_except::<R, A>(except, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action_on_matching_except) | The same, with `{ "all": true, "except": [...], "input": {...} }` |
| [`call_bulk_collection_action::<R, A>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_collection_action) | A collection action's run, once on the whole selection |
| [`call_form_action::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_form_action) | A `TestFormAction` for `POST /admin/{resource}/form-actions/{action}`, built with `record` and `acting_as`, that answers a `FormStateResponse` |

Guide: [Test actions](actions.md).

## Requests to a page

Page helpers address schema pages, custom pages, dashboards and the pages under a record. A relation manager's requests go through its own builder.

| Helper | Sends |
|---|---|
| [`page::<ShopDashboard>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page) | `GET /admin`, the home dashboard; a schema page, a custom page or a dashboard at its slug, under its cluster's path when it joins one |
| [`submit::<P>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.submit) | `PATCH` to the schema page's URL, with a `FormData` of the page's data |
| [`call_page_action::<P, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_page_action) | `POST {page}/actions/{action}`, an action of the page's header |
| [`call_page_form_action::<P, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_page_form_action) | A `TestFormAction` for `POST {page}/form-actions/{action}` |
| [`page_options::<ShopDashboard>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_options) | `GET /admin/fields/{field}/options`, a dashboard filter's options |
| [`record_page::<P>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.record_page) | `GET /admin/{resource}/{key}/{slug}`, a record page |
| [`submit_record_page::<P>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.submit_record_page) | `PATCH /admin/{resource}/{key}/{slug}` |
| [`relation_manager::<OrderResource, M>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.relation_manager) | A [`TestRelationManager`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html) for a manager under the record, with the [requests and query helpers below](#relation-manager-requests) |

Guides: [Pages and widgets](pages-and-widgets.md), [relation managers](resources.md#test-a-relation-manager).

## Relation manager requests

Select an owner by its route key with `relation_manager::<R, M>(key)`. The record requests after it take the related model's route keys and input. Clone a manager that you need again before a query builder consumes it.

| Helper | Does |
|---|---|
| [`page()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.page) | Opens the owner’s edit page with the manager’s tab, or the manager’s relation page |
| [`reload(version)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.reload) | Requests the manager’s table prop again, with the Inertia asset version |
| [`store(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.store) | Creates a related record from a FormData of the related model |
| [`edit(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.edit) | Loads the related record’s edit modal |
| [`update(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.update) | Saves the related record from its edit modal |
| [`view(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.view) | Loads the related record’s View modal |
| [`call_action::<A>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.call_action) | Runs a related record’s action |
| [`call_bulk_action::<A>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.call_bulk_action) | Runs a bulk action on related records |
| [`link::<A>(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.link) | Attaches or associates the selected records |
| [`linkable::<A>(search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.linkable) | Searches the records that may be attached or associated |
| [`options(field, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.options) | Fetches a relationship field’s options |
| [`search(text)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.search) | Sets the manager’s search |
| [`sort(column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.sort) | Sets its sort, by the related model’s column |
| [`filter(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.filter) | Sets its filter, by the related model’s column |
| [`query(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.query) | Adds query pairs under the relation’s name |
| [`page_url()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.page_url) | Returns the page’s URL |
| [`prop()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.prop) | Returns the path to the manager’s table prop |

## Discussions and shared drafts

Discussion helpers send JSON requests. The collaborative draft's helpers exchange a record field's Yjs updates.

| Helper | Sends |
|---|---|
| [`discussion::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.discussion) | `GET /admin/{resource}/{key}/discussion`, as JSON |
| [`post_message::<R>(key, message)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.post_message) | `POST /admin/{resource}/{key}/discussion`, with a `MessageInput` |
| [`mention_candidates::<R>(key, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.mention_candidates) | `GET /admin/{resource}/{key}/discussion/mentions?search=…` |
| [`page_discussion::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_discussion), [`post_page_message::<P>(message)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.post_page_message) | The same on a page's discussion |
| [`collaboration_draft::<R>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.collaboration_draft) | `GET /admin/{resource}/{key}/fields/{field}/collaboration` |
| [`start_draft::<R>(key, field, &update)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.start_draft), [`sync_draft::<R>(key, field, &update)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sync_draft) | `POST /admin/{resource}/{key}/fields/{field}/collaboration`, with the Yjs update |

Guide: [Discussion requests and side effects](events-and-notifications.md#test-a-discussion).

## The query string, the panel and the tenant

These builders consume the `TestPanel` value and configure the requests that you build from it.

| Helper | Does |
|---|---|
| [`search(text)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.search) | `search=…` |
| [`sort(column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort), [`sort_relationship(relation, column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort_relationship), [`sort_computed(name, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort_computed) | `sort=…`, `-` for descending |
| [`filter(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter), [`filter_relationship(relation, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_relationship), [`filter_named(name, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_named) | `filter[…]=…` |
| [`query(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.query) | Any pairs, each encoded, such as `tab`, `group`, `page` and `per_page` |
| [`versions(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.versions) | The records' versions that the action runs and cell writes send |
| [`under::<Parent>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.under) | Puts the requests under a parent record, for a nested resource |
| [`panel::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.panel) | Sends the requests to the panel whose ID type is `P`, at its path and on its domain |
| [`tenant(&tenant)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.tenant) | Sends the requests under one of the panel's tenants |

Build the addresses of visits and redirects with [`index_url`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.index_url), [`create_url`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create_url), [`show_url`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.show_url), [`edit_url`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_url) and [`page_url`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_url).

To run your own code, [`scope(async || ..)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.scope) enters the selected panel's and tenant's context. Guides: [Table queries](tables.md), [code under a tenant](tenancy.md#run-your-own-code-under-a-tenant).

## Assertions on a page

Call `assert_halogen()` on a response for an [`AssertableHalogenPage`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html). Chain assertions, and select `resource::<R>()` to type the column assertions by that resource's model.

| Assertion | Passes when |
|---|---|
| [`component(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.component) | The page's component is that one |
| [`resource::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.resource) | The page belongs to the resource, which types the page from then on |
| [`assert_can_see_table_records(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_can_see_table_records), [`assert_can_not_see_table_records(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_can_not_see_table_records) | The rows include, or leave out, those route keys |
| [`assert_count_table_records(n)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_count_table_records) | The paginator has that total, or the page has that many rows for simple and cursor pagination |
| [`assert_table_column_exists(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_table_column_exists) | The table has the column; needs `resource` |
| [`assert_computed_column_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_computed_column_exists) | The table has the computed column; needs `resource` |
| [`assert_table_filter_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_table_filter_exists) | The table has the filter |
| [`assert_form_field_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_exists), [`assert_form_field_does_not_exist(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_does_not_exist) | The form has the field, or lacks it |
| [`assert_form_field_hidden(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_hidden), [`assert_form_field_visible(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_visible) | The field starts hidden, or shown |
| [`assert_form_field_disabled(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_disabled), [`assert_form_field_enabled(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_enabled) | The field starts disabled, or enabled |
| [`assert_form_field_read_only(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_read_only) | The field is read-only |
| [`assert_has_form_errors(columns)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_has_form_errors), [`assert_has_no_form_errors()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_has_no_form_errors) | The page shows errors on those columns' fields, or none; the first needs `resource` |
| [`assert_infolist_entry_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_exists), [`assert_infolist_entry_hidden(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_hidden), [`assert_infolist_entry_state(name, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_state) | The page has the entry, hides it, or shows that state in it |
| [`assert_record_allowed(ability, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_allowed), [`assert_record_forbidden(ability, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_forbidden) | The list lets the user view, update or delete the record, or doesn't |
| [`assert_record_action_visible::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_visible), [`assert_record_action_hidden::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_hidden) | The record shows the action, or hides it |
| [`assert_record_action_enabled::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_enabled), [`assert_record_action_disabled::<A>(key, tooltip)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_disabled) | The record shows the action enabled, or disabled with that tooltip |
| [`assert_record_action_has_url(&action, key, url)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_has_url) | The record's URL action opens `url` |
| [`assert_bulk_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_bulk_action_visible), [`assert_bulk_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_bulk_action_hidden) | The selection bar offers the bulk action, or doesn't |
| [`assert_header_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_header_action_visible), [`assert_header_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_header_action_hidden) | The resource page's header shows the action, or hides it |
| [`assert_page_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_visible), [`assert_page_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_hidden) | The header of a schema page, a custom page or a dashboard shows the action, or hides it |
| [`assert_action_has_label::<A>(label)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_has_label), [`assert_action_has_color::<A>(color)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_has_color) | The action has that label or color, in the page's locale |
| [`assert_action_halted()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_halted) | The run that led to the page halted with a danger toast |
| [`assert_outcome(key, outcome)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_outcome), [`bulk_outcome()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.bulk_outcome) | The bulk run did that with the record; the second returns every record's outcome |
| [`assert_partial()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_partial) | The run did part of its work |
| [`assert_notified(status, title)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_notified), [`assert_notification(notification)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_notification), [`assert_not_notified()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_not_notified) | A toast has that status and title, or is that notification, or there is none |
| [`undo_url()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.undo_url), [`toast_action_url(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.toast_action_url), [`assert_no_toast_action(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_no_toast_action) | The URL that a toast's **Undo** or named action posts to; or no toast offers the action |
| [`saved_views()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.saved_views), [`saved_view(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.saved_view), [`assert_saved_view_missing(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_saved_view_missing) | The views the user may apply, one of them, or none of that name |
| [`assert_widget_visible::<W>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_widget_visible), [`assert_widget_hidden::<W>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_widget_hidden), [`widget_data::<W>().await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.widget_data) | The page shows the widget under its name, or hides it; the last returns its data typed |
| [`form_field(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.form_field) | Returns a field's props |
| [`reload_only(props).await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.reload_only) | Asks again for the props it names, and returns the reloaded page |
| [`equals(path, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.equals), [`has(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.has), [`has_count(path, n)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.has_count), [`missing(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.missing) | The props hold that value, a value, that many items, or nothing at the path |

The framework's `AssertablePage` methods work on the page too, `prop` and `flash` among them.

## Global search assertions

Call [`assert_global_search()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsGlobalSearch.html#tymethod.assert_global_search) for an `AssertableGlobalSearch` over the response's groups and results.

| Method | Does |
|---|---|
| [`assert_global_search_result::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result), [`assert_global_search_result_missing::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result_missing) | Checks whether a resource’s results include the route key |
| [`assert_global_search_result_url::<R, _>(key, page)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result_url) | Checks the result’s destination against a `ResourcePage` |
| [`assert_global_search_group::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_group), [`assert_global_search_group_missing::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_group_missing) | Checks whether the response includes a resource’s group |
| [`groups()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.groups) | Returns the result groups |
| [`resources()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.resources) | Returns the result groups’ resource slugs |

## JSON answers

Call these on the response of an endpoint that answers JSON rather than a page. Each reads the answer typed, and with the `contract-checks` feature first validates it against its definition in Halogen's contract, as `assert_halogen()` validates a page.

| Method of [`AssertsHalogenJson`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html) | Reads |
|---|---|
| [`assert_options()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_options) | The `SelectOption`s that `options`, `filter_options` and `page_options` answer |
| [`assert_option_form()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_option_form) | The `OptionForm` that `option_form` and `edit_option_form` answer |
| [`assert_upload_token()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_upload_token) | The token that `upload` and `edit_upload` answer, which a save submits in the file's place |
| [`assert_halogen_invalid(fields)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_halogen_invalid) | A `422` whose `ValidationErrorResponse` has an error on each of the fields, from a request that sends JSON, such as an option form's save, an upload or a cell's write |

Guide: [Test forms](forms.md).

## Form state responses

Live fields' hooks and form actions answer a [`FormStateResponse`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html). Use its patch assertions below, or its dereference to `TestResponse` for status and JSON assertions.

| Method | Does |
|---|---|
| [`assert_set(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.assert_set) | Passes when the change wrote that value |
| [`assert_not_set(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.assert_not_set) | Passes when the change left the field as the user set it |
| [`patch()`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.patch) | Returns the whole change: the values written and each touched field's state |

## Input builders

Input builders describe the values, choices and fixtures of a request or a contract check.

| Type | Methods |
|---|---|
| [`FormData<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html) | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html#method.new), [`set(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html#method.set), [`set_relationship(relation, keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html#method.set_relationship), [`version(value)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormData.html#method.version) |
| [`ExportChoice`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html) | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.new), [`columns(names)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.columns), [`format(format)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.format), [`keys(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.keys) |
| [`ImportMapping<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html) | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html#method.new), [`column(column, header)`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html#method.column) |
| [`SavedViewChoice`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html) | [`new(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.new), [`shared()`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.shared), [`as_default()`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.as_default), [`layout(layout)`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.layout) |
| [`MessageInput`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html) | [`new(body)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.new), [`reply_to(id)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.reply_to), [`mention(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.mention), [`mention_key(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.mention_key) |
| [`StoreFixtures`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html) | [`new(&user, keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.new), [`search(term, keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.search), [`sort(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.sort), [`outside(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.outside), [`create(data)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.create), [`update(key, data)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.update) |
| [`TestFormState<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html) | [`record(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.record), [`set(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.set), [`acting_as(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.acting_as) |
| [`TestFormAction<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html) | [`record(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html#method.record), [`acting_as(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html#method.acting_as) |

Await a configured `TestFormState` or `TestFormAction` to send its request and receive a `FormStateResponse`.

## Rows without a request

The row helpers exercise an export's and an import's rows directly, or run a stored import's workflow step by step.

| Helper | Does |
|---|---|
| [`export_rows::<R>(&user).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_rows) | Reads the rows of `R`'s CSV export, for the records the query string selects |
| [`export_rows_with::<R>(&user, choice).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_rows_with) | Reads them with the columns and records an `ExportChoice` picks |
| [`import_row::<R>(&user, cells, mapping).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.import_row) | Writes one row of `R`'s import and answers an `ImportOutcome` |
| [`app.run_import_workflow::<R>(user, import)`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html#tymethod.run_import_workflow) | Runs a stored import's workflow step by step |

The row helpers enter the selected `TestPanel`'s context. The workflow enters the context that `QueuedImport` stores. Guide: [Test exports and imports](exports-and-imports.md).

## Checks of a whole resource or panel

These checks cover the boot, each role's schemas, a resource's behavior, tenant boundaries and extensions' contracts.

| Function | Checks |
|---|---|
| [`assert_panel_boots(&panel)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_panel_boots.html) | The panel boots, with the boot check's report of every problem |
| [`assert_resource_smoke::<R>(&app, &user, denied, factory).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_resource_smoke.html) | `R` works end to end for `user`, and refuses each denied user what the policy denies them |
| [`assert_schema_snapshot::<R>(&user, role).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_schema_snapshot.html) | The role's view of `R` matches `tests/snapshots/<slug>.<role>.json` |
| [`assert_tenant_isolation::<R, _>(&app, &user, &own, &record).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_tenant_isolation.html) | No request under `own` reaches a record of another tenant |
| [`assert_tenant_owns::<R, _>(&app, &user, &own, forged, foreign).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_tenant_owns.html) | A create belongs to `own`, and another tenant's relationship values are refused |
| [`assert_plugin_conforms::<U, P, R>()`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_plugin_conforms.html) | The plugin `P` meets the panel's contract with the renderer `R` |
| [`assert_store_conforms::<S, U>(&app, fixtures).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_store_conforms.html) | The record store `S` keeps the store contract |
| [`assert_renderer_conforms::<R>()`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_renderer_conforms.html) | The renderer `R` keeps the renderer contract; outside the prelude |

Guides: [Resource smoke tests](smoke-tests.md), [authorization snapshots](authorization.md), [tenant isolation](tenancy.md), [extension contracts](extensions.md).

## Assertions on events and fakes

Import the assertion traits to check the side effects that the framework's fakes record.

| Function or trait | On | Asserts |
|---|---|---|
| [`assert_write_event::<E>(&events, matches)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_write_event.html) | the event fake | A write event: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan` |
| [`assert_security_event::<E>(&events, matches)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_security_event.html) | the event fake | A security event, such as `LoginFailed` |
| [`DatabaseNotificationAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.DatabaseNotificationAssertions.html) | the notification fake | [`assert_database_notification_sent::<T>(&user, matches)`](https://docs.rs/halogen/latest/halogen/testing/trait.DatabaseNotificationAssertions.html#tymethod.assert_database_notification_sent), [`assert_database_notification_not_sent::<T>(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DatabaseNotificationAssertions.html#tymethod.assert_database_notification_not_sent) |
| [`BroadcastAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.BroadcastAssertions.html) | the broadcast fake | [`assert_record_broadcast::<R, U>(key)`](https://docs.rs/halogen/latest/halogen/testing/trait.BroadcastAssertions.html#tymethod.assert_record_broadcast), [`assert_notification_broadcast(&user, title)`](https://docs.rs/halogen/latest/halogen/testing/trait.BroadcastAssertions.html#tymethod.assert_notification_broadcast) |
| [`QueueAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.QueueAssertions.html) | the queue fake | [`assert_action_queued::<A>()`](https://docs.rs/halogen/latest/halogen/testing/trait.QueueAssertions.html#tymethod.assert_action_queued), [`assert_bulk_batch(jobs)`](https://docs.rs/halogen/latest/halogen/testing/trait.QueueAssertions.html#tymethod.assert_bulk_batch), [`queued_run::<R, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.QueueAssertions.html#tymethod.queued_run) |
| [`BatchAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.BatchAssertions.html) | the queue fake | [`queued_export_plan::<R, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.BatchAssertions.html#tymethod.queued_export_plan), [`assert_export_queued::<R, _>(jobs)`](https://docs.rs/halogen/latest/halogen/testing/trait.BatchAssertions.html#tymethod.assert_export_queued), [`queued_export::<R, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.BatchAssertions.html#tymethod.queued_export) |
| [`DiscussionNotificationAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionNotificationAssertions.html) | the notification fake | [`assert_discussion_notified(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionNotificationAssertions.html#tymethod.assert_discussion_notified), [`assert_discussion_notified_where(&user, matches)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionNotificationAssertions.html#tymethod.assert_discussion_notified_where), [`assert_not_notified(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionNotificationAssertions.html#tymethod.assert_not_notified), [`deliver_discussion_notification(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionNotificationAssertions.html#tymethod.deliver_discussion_notification) |
| [`DiscussionMailAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionMailAssertions.html) | the mail fake | [`assert_discussion_mailed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionMailAssertions.html#tymethod.assert_discussion_mailed), [`assert_discussion_not_mailed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionMailAssertions.html#tymethod.assert_discussion_not_mailed) |
| [`DiscussionBroadcastAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionBroadcastAssertions.html) | the broadcast fake | [`assert_discussion_broadcast::<R, U>(key)`](https://docs.rs/halogen/latest/halogen/testing/trait.DiscussionBroadcastAssertions.html#tymethod.assert_discussion_broadcast) |
| [`CollaborationAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.CollaborationAssertions.html) | the broadcast fake | [`assert_draft_synced::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.CollaborationAssertions.html#tymethod.assert_draft_synced), [`assert_draft_not_synced::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.CollaborationAssertions.html#tymethod.assert_draft_not_synced), [`assert_attachments_settled::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.CollaborationAssertions.html#tymethod.assert_attachments_settled) |
| [`ActivityLogAssertions`](https://docs.rs/halogen/latest/halogen/testing/trait.ActivityLogAssertions.html) | a `TestPanel` | [`assert_activity_logged::<R>(key, matches)`](https://docs.rs/halogen/latest/halogen/testing/trait.ActivityLogAssertions.html#tymethod.assert_activity_logged), [`assert_activity_not_logged::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/trait.ActivityLogAssertions.html#tymethod.assert_activity_not_logged) |

Activity predicates receive a [`LoggedActivity`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html). Check whether a field changed with [`changed(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html#method.changed) and read its values with [`change(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html#method.change). Match an action's kind with [`ActivityEvent::action::<A>()`](https://docs.rs/halogen/latest/halogen/testing/enum.ActivityEvent.html#method.action) or [`ActivityEvent::bulk_action::<A>()`](https://docs.rs/halogen/latest/halogen/testing/enum.ActivityEvent.html#method.bulk_action).

### `queued_export_plan::<R, _>()`

A queued export's request dispatches a planning job. With the queue fake, `queued_export_plan::<R, _>()` returns the last plan recorded for `R`. Run it with `app.job(..)` before `assert_export_queued` or `queued_export`: the plan queues the batch that those helpers inspect.

| Helper | Result |
|---|---|
| `queued_export_plan::<R, _>()` | Returns the recorded plan job to run with `app.job(..)`; panics when none was recorded |
| `assert_export_queued::<R, _>(jobs)` | Checks that a recorded export batch has that many range jobs; panics when none matches |
| `queued_export::<R, _>()` | Returns the last export batch's jobs and callback; panics when no batch was recorded |

The plan checks the panel's access, the tenant's membership and the policy's export ability again (`view_any`, then `export`). It reads the records' keys in the list's order and freezes them on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`). It then queues one batch job per range and a callback. Planning may take up to `halogen::export::PLAN_TIMEOUT`, 30 minutes.

Use `app.job(..)` for each batch job and `app.callback(..)` for the callback, changing records or access between the steps as you need. When the plan fails for good, because access is denied, it times out or the storage fails, its `failed` hook sends the user who asked an **Export failed** database notification and deletes its frozen ranges. A failed batch sends the same notification.

Without a queue fake, the tests' sync queue runs the plan, the batch's jobs and the callback during the request. Check the file and the notification then. [Test exports and imports](exports-and-imports.md) has examples.

Guide: [Events, notifications and realtime](events-and-notifications.md).

## Account helpers

Account helpers seed the sessions of challenges and confirmations, and read the codes, links and impersonation state that the account flows produce.

| Helper | Does |
|---|---|
| [`request.with_multi_factor_challenge_passed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html#tymethod.with_multi_factor_challenge_passed) | Seeds the session as the multi-factor challenge leaves it |
| [`app_authentication_code(&user)`](https://docs.rs/halogen/latest/halogen/testing/fn.app_authentication_code.html) | The code the user's authenticator app shows at `laravel::now()` |
| [`mail.email_authentication_code(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.EmailAuthenticationCodes.html#tymethod.email_authentication_code) | The last code the challenge mailed to the user |
| [`request.with_password_confirmed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html#tymethod.with_password_confirmed) | Seeds the session as the confirm page leaves it |
| [`request.impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html#tymethod.impersonated_by) | Seeds the session as an impersonation's link leaves it |
| [`response.impersonation_url()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.impersonation_url), [`assert_impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.assert_impersonated_by), [`assert_not_impersonating()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.assert_not_impersonating) | Read and check an impersonation |
| [`mail.email_change_verification_url(email)`](https://docs.rs/halogen/latest/halogen/testing/trait.EmailChangeLinks.html#tymethod.email_change_verification_url), [`mail.email_change_revert_url(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.EmailChangeLinks.html#tymethod.email_change_revert_url) | The links an email change mails |
| [`request.submitted_from(page)`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html#tymethod.submitted_from) | Sends the request as an Inertia form from `page`, so errors redirect back |

Guide: [Test account flows](accounts.md).

## AI clients, the API and the assistant

These clients and fakes exercise the panel's access through AI tools, the HTTP API and the assistant.

| Helper | Does |
|---|---|
| [`app.halogen().access_token(&user)`](ai-and-api.md#create-an-access-token) | Creates a personal access token with `scopes`, `only::<R>()` and `expires_in`, and returns its plain text |
| [`app.halogen().mcp(&user).scopes(..)`](ai-and-api.md#call-the-mcp-servers-tools) | A client over the panel's MCP server, with `tool`, `tools`, `accept` and `decline` |
| [`app.halogen().api(&user).scopes(..)`](ai-and-api.md#call-the-http-api) | A client over the panel's HTTP API, with `get`, `patch` and `action` |
| [`fake_assistant()`](ai-and-api.md#script-the-assistant) | Scripts the assistant's provider with no network |

The [AI testing guide](ai-and-api.md) covers credentials, tools' results and the assistant's assertions.

## The prelude

Import `use halogen::testing::prelude::*;` for the extension traits of applications, requests, responses and fakes.

| Trait | Extends | With |
|---|---|---|
| [`InteractsWithHalogen`](https://docs.rs/halogen/latest/halogen/testing/trait.InteractsWithHalogen.html) | `Application` | [`app.halogen()`](https://docs.rs/halogen/latest/halogen/testing/trait.InteractsWithHalogen.html#tymethod.halogen) |
| [`AssertsHalogenPages`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenPages.html) | `TestResponse` | [`assert_halogen()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenPages.html#tymethod.assert_halogen) |
| [`AssertsHalogenJson`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html) | `TestResponse` | `assert_options`, `assert_option_form`, `assert_upload_token`, `assert_halogen_invalid` |
| [`SubmitsHalogenForms`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html) | `TestRequest` | [`submitted_from(page)`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html#tymethod.submitted_from) |
| [`PassesMultiFactorChallenges`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html) | `TestRequest` | [`with_multi_factor_challenge_passed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html#tymethod.with_multi_factor_challenge_passed) |
| [`ConfirmsPasswords`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html) | `TestRequest` | [`with_password_confirmed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html#tymethod.with_password_confirmed) |
| [`ImpersonatesUsers`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html) | `TestRequest` | [`impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html#tymethod.impersonated_by) |
| [`AssertsImpersonation`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html) | `TestResponse` | [`impersonation_url()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.impersonation_url), `assert_impersonated_by`, `assert_not_impersonating` |
| [`EmailAuthenticationCodes`](https://docs.rs/halogen/latest/halogen/testing/trait.EmailAuthenticationCodes.html), [`EmailChangeLinks`](https://docs.rs/halogen/latest/halogen/testing/trait.EmailChangeLinks.html) | the mail fake | The codes and links the account flows mail |
| [`AssertsGlobalSearch`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsGlobalSearch.html) | `TestResponse` | [`assert_global_search()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsGlobalSearch.html#tymethod.assert_global_search) |
| [`RunsImportWorkflows`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html) | `Application` | [`run_import_workflow::<R>(user, import)`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html#tymethod.run_import_workflow) |

The prelude also holds `TestPanel`, `TestRelationManager`, `TestAccessToken`, `TestFormState`, `TestFormAction`, `FormStateResponse`, `AssertableHalogenPage`, `AssertableGlobalSearch`, `FormData`, `ExportChoice`, `ImportMapping`, `ImportOutcome`, `SavedViewChoice`, `MessageInput`, `StoreFixtures`, `ActivityEvent`, `SortDirection` and `Outcome`, with the fakes' assertion traits and the shipped contract checks. Import `assert_renderer_conforms` on its own.

The module's exports outside the prelude include `LoggedActivity` for activity predicates, `SearchedResource` for typed search results, `IntoInput` for form values, `WidgetData` for a widget's typed content, and the query types bound to a model, `TableOf` and `Of`.

## See also

- Guide: [Set up tests](set-up.md)
- Concept: [Testing](index.md)
- Laravel for Rust: [Testing](https://laravel.com/rust/docs/0.x/testing)
