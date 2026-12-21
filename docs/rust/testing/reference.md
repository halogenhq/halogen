---
title: Testing helpers and assertions
description: Look up typed requests, page assertions, Precognition, framework fakes, extension checks and HTTP case runners.
type: reference
related:
  - testing/index
  - testing/resources
  - testing/pages-and-widgets
  - testing/extensions
prerequisites:
  - testing/set-up
---

[`halogen::testing`](https://docs.rs/halogen/latest/halogen/testing/index.html) supplies the panel's requests, assertions and stand-ins, and these tables map each helper to its purpose. The examples use Shop's resources and pages. The clients of the MCP server, the HTTP API and the assistant, and the access-token and AI access helpers beside them, have their own guides: [Test the MCP server](mcp.md), [Test the HTTP API](http-api.md) and [Test the assistant](assistant.md).

A helper that takes a field names it by a column of the model, a key of the form's input or a [`FieldPath`](#input-builders), so a field of another model doesn't compile. Filters, computed columns and saved views go by the names that declare them.

## Requests to a resource

Start with `app.halogen()`. The helpers use the registered path, slug and route key, and return a framework request to authenticate before awaiting it. See [resource tests](resources.md).

| Helper | Sends |
|---|---|
| [`index::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.index) | `GET /admin/orders` |
| [`create::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create) | `GET /admin/orders/create`, or for a simple resource `GET /admin/categories?create=1`, its list with the create modal open |
| [`show::<OrderResource>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.show) | `GET /admin/orders/{key}`, the View page |
| [`edit::<OrderResource>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit) | `GET /admin/orders/{key}/edit`, or for a simple resource `GET /admin/categories?edit={key}` |
| [`options::<OrderResource>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.options) | `GET /admin/orders/fields/{field}/options`, a relationship select's options, with the query string's `search` and `page` |
| [`filter_options::<ProductResource>(filter)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_options) | `GET /admin/products/filters/{filter}/options`, the options of the relationship filter of that name |
| [`column_options::<OrderResource, _>(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.column_options) | `GET /admin/orders/columns/{column}/options`, a page of the options of a relationship select's cell, with the query string's `search` |
| [`option_form::<OrderResource>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.option_form) | `GET /admin/orders/fields/{field}/option-form`, the select's create form |
| [`edit_option_form::<OrderResource>(field, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_option_form) | `GET /admin/orders/fields/{field}/option-form/{key}`, the select's edit form |
| [`select_table::<OrderResource>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.select_table) | `GET /admin/orders/fields/{field}/table`, the table that a select with `table_select` opens, as `search`, `filter` and `sort` set it |
| [`global_search(search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.global_search) | `GET /admin/global-search?search=…` |
| [`index_url::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.index_url), [`create_url::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create_url), [`show_url::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.show_url), [`edit_url::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_url) | Nothing: they return the URL that the request helper of the same name visits, for a redirect's assertion |

## Writes

Build a model's input with [`FormData`](#input-builders). The raw helpers skip its type checks, for malformed requests. An upload answers a token for the session that sent it, so the save takes its cookies. See [form tests](forms.md) and [resource writes](resources.md#create-save-and-delete-a-record).

| Helper | Sends |
|---|---|
| [`store::<CustomerResource>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.store) | `POST /admin/customers`, with a `FormData<Customer>` as JSON |
| [`store_raw::<CustomerResource>(json)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.store_raw) | `POST /admin/customers`, with any JSON |
| [`update::<CustomerResource>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update) | `PATCH /admin/customers/{key}`, with a `FormData<Customer>` as JSON |
| [`update_raw::<CustomerResource>(key, json)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_raw) | `PATCH /admin/customers/{key}`, with any JSON |
| [`autosave::<OrderResource>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.autosave) | `PATCH /admin/orders/{key}?_autosave=1` |
| [`update_column::<OrderResource, _>(key, column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_column) | `PATCH /admin/orders/{key}/columns/{name}`, an editable cell's write, with the row's version when `versions` gives it |
| [`reorder::<R>(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.reorder) | `POST /admin/{resource}/reorderings`, the route keys in their order after the user drops a row, as the list sends them |
| [`create_option::<OrderResource, Customer>(field, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.create_option) | `POST /admin/orders/fields/{field}/option-form`, with a `FormData<Customer>`. It goes back with the created record's option flashed as `option` |
| [`update_option::<OrderResource, Customer>(field, key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_option) | `PATCH /admin/orders/fields/{field}/option-form/{key}` |
| [`form_state::<CustomerResource>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.form_state) | A [`TestFormState`](#input-builders) for `POST /admin/customers/form-state`, a live field's change, that answers a [`FormStateResponse`](#form-state-responses) |
| [`upload::<ProductResource>(field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.upload) | `POST /admin/uploads?resource=…&field=…`, the resource's slug and the create form's file field, with a multipart form of the file, asking for JSON |
| [`edit_upload::<ProductResource>(key, field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.edit_upload) | The same for the edit form of the record whose route key is `key` |
| [`action_upload::<R, A>(key, field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.action_upload) | The same for a file field of the modal of the record action `A`, by a key of its input |
| [`export::<OrderResource>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export) | `POST /admin/orders/exports`, with the query string in the body |
| [`export_with::<OrderResource>(choice)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_with) | `POST /admin/orders/exports`, with the `columns`, `format`, `keys` and `options` that an [`ExportChoice`](#input-builders) picks |
| [`import::<CustomerResource>(file, mapping)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.import) | `POST /admin/customers/imports`, a multipart form of the file, named `import.xlsx` or `import.csv` by its bytes, and an [`ImportMapping<Customer>`](#input-builders) |
| [`save_view::<OrderResource>(choice)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.save_view) | `POST /admin/orders/saved-views`, with the query string and what a [`SavedViewChoice`](#input-builders) picks |
| [`update_view::<OrderResource>(&id, changes)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.update_view) | `PATCH /admin/orders/saved-views/{id}`, with what a `halogen::SavedViewChanges` sets. Another user's view is a `404` |
| [`delete_view::<OrderResource>(&id)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.delete_view) | `DELETE /admin/orders/saved-views/{id}` |
| [`undo(&url)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.undo) | `POST /admin/{resource}/undo/{id}`, at the URL that `undo_url()` reads from the run's toast |
| [`forget_undo(&url)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.forget_undo) | `DELETE /admin/{resource}/undo/{id}`, as the toast does when it closes without an undo |

## Precognition

A write that takes Precognition authorizes and validates its input and writes nothing, as a modal's steps and live validation ask. Turn any write's request into one before awaiting it, then read its answer. See [form tests](forms.md).

| Helper | Does |
|---|---|
| [`request.precognitive()`](https://laravel.com/rust/docs/0.x/validation#testing-precognition) | Laravel's. Sends the request with `Precognition: true`, asking for JSON |
| [`request.precognitive_only(columns)`](https://docs.rs/halogen/latest/halogen/testing/trait.MakesPrecognitiveRequests.html#tymethod.precognitive_only) | The same, validating only the fields of `columns`, such as `[Product::sku]`, as `Precognition-Validate-Only` names them |
| [`response.assert_successful_precognition()`](https://laravel.com/rust/docs/0.x/validation#testing-precognition) | Laravel's. Passes on a `204` with `Precognition: true` and `Precognition-Success: true` |
| [`response.assert_precognition_invalid(columns)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsPrecognition.html#tymethod.assert_precognition_invalid) | Passes on a `422` with an error on each of those fields, such as `[Product::sku]` |
| [`response.assert_precognition_link_invalid()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsPrecognition.html#tymethod.assert_precognition_link_invalid) | Passes on a `422` on the records that a relation manager's `AttachAction` or `AssociateAction` links |

## Actions

Choose the helper of the action's placement and pass its declared input type. Whether the place registers the action is checked as the request runs: an action it doesn't register answers `404`. See [action tests](actions.md).

| Helper | Sends |
|---|---|
| [`call_action::<OrderResource, MarkAsShipped>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_action) | `POST /admin/orders/{key}/actions/mark-as-shipped`, with the input as JSON and the record's version when `versions` gives it |
| [`call_footer_action::<ProductResource, Restock, RestockAndActivate>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_footer_action) | `POST /admin/products/{key}/actions/restock.restock-and-activate`, an extra footer action of Restock's modal, with its own input, under its own authorization |
| [`action_modal::<OrderResource, ChangeCustomer>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.action_modal) | `GET /admin/orders/{key}/action-modal?action=change-customer`, what the modal reads of its record as it opens |
| [`footer_action_modal::<R, A, F>(key, parent)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.footer_action_modal) | The same for the footer action `F`'s modal, as `action={action}.{footer}` with the parent modal's input as JSON |
| [`action_form_state::<OrderResource, ShipWithCarrier>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.action_form_state) | A `TestFormState` for `POST /admin/orders/{key}/actions/ship-with-carrier/form-state`, a live field of the action's modal, authorized as the run, which runs nothing |
| [`action_options::<OrderResource, ChangeCustomer>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.action_options) | `GET /admin/orders/{key}/actions/change-customer/fields/{field}/options`, the options of a select of the action's modal, by a key of its input, with the query string's `search`, authorized as the run |
| [`call_resource_action::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_resource_action) | `POST /admin/{resource}/actions/{action}`, an action on no record, such as one of the list's header |
| [`resource_action_form_state::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.resource_action_form_state), [`resource_action_options::<R, A>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.resource_action_options) | A live field, or the options of a select, of that action's modal |
| [`call_bulk_action::<OrderResource, MarkSelectedAsShipped>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action) | `POST /admin/orders/bulk-actions/mark-selected-as-shipped`, with `{ "keys": [...], "input": {...} }` |
| [`call_bulk_action_on_matching::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action_on_matching) | The same, with `{ "all": true, "input": {...} }` over the query string's matches |
| [`call_bulk_action_on_matching_except::<R, A>(except, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_action_on_matching_except) | The same, with `{ "all": true, "except": [...], "input": {...} }` |
| [`call_bulk_collection_action::<R, A>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_bulk_collection_action) | A collection action's run, once on the whole selection |
| [`bulk_action_form_state::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.bulk_action_form_state), [`bulk_action_options::<R, A>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.bulk_action_options) | A live field, or the options of a select, of a bulk action's modal, whose request names no record |
| [`call_form_action::<R, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_form_action) | A [`TestFormAction`](#input-builders) for `POST /admin/{resource}/form-actions/{action}`, that answers a `FormStateResponse` |

## Requests to a page

The page helpers serve schema pages, custom pages, dashboards and record pages, under a cluster's path when the page joins one. See [page and widget tests](pages-and-widgets.md).

| Helper | Sends |
|---|---|
| [`page::<ShopDashboard>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page) | `GET /admin`, the home dashboard, or a schema page, a custom page or a dashboard at its slug |
| [`page_url::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_url) | Nothing: it returns the URL that `page` visits |
| [`submit::<ProfilePage>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.submit) | `PATCH /admin/profile`, with a `FormData` of the page's data |
| [`page_form_state::<ProfilePage>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_form_state) | A `TestFormState` for `POST /admin/profile/form-state`, a live field's change on the page's form |
| [`page_options::<ProfilePage>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_options) | `GET /admin/profile/fields/{field}/options`, a schema page select's options, with the query string's `search` |
| [`page_upload::<ProfilePage>(field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_upload) | `POST /admin/uploads?page=…&field=…`, the page's path and the file field, with a multipart form of the file |
| [`dashboard_options::<ShopDashboard>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.dashboard_options) | `GET /admin/fields/{field}/options`, the options of a dashboard's filter, by a key of its filters |
| [`call_page_action::<P, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_page_action) | `POST {page}/actions/{action}`, an action of the page's header |
| [`page_action_form_state::<P, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_action_form_state) | A `TestFormState` for a live field of that action's modal, `POST {page}/actions/{action}/form-state` |
| [`page_action_options::<P, A>(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_action_options) | The options of a select of that action's modal, `GET {page}/actions/{action}/fields/{field}/options` |
| [`call_page_form_action::<P, A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.call_page_form_action) | A `TestFormAction` for `POST {page}/form-actions/{action}` |
| [`record_page::<P>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.record_page) | `GET /admin/{resource}/{key}/{page}`, the record page `P` |
| [`submit_record_page::<P>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.submit_record_page) | `PATCH /admin/{resource}/{key}/{page}`, with a `FormData` of the page's data |
| [`record_page_options::<P>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.record_page_options) | `GET /admin/{resource}/{key}/{page}/fields/{field}/options`, a record page select's options, with the query string's `search` |
| [`record_page_upload::<P>(key, field, file)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.record_page_upload) | `POST /admin/uploads?page=…&field=…`, the record page's path on its record, `{resource}/{key}/{page}`, and the file field, with a multipart form of the file |
| [`relation_manager::<OrderResource, M>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.relation_manager) | A [`TestRelationManager`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html) for a manager under the record, with the [requests below](#relation-manager-requests) |

## Relation manager requests

Select `relation_manager::<R, M>(owner_key)` before these helpers. The owner's and the related resource's policies bound every request.

| Helper | Does |
|---|---|
| [`page()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.page) | Opens the owner's edit page with the manager's tab, or the manager's relation page |
| [`reload(version)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.reload) | Requests the manager's table prop again, with the Inertia asset version |
| [`store(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.store) | Creates a related record from a `FormData` of the related model |
| [`form_state(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.form_state) | A `TestFormState` for a live field of the create modal's form, or of the edit modal's with `record` |
| [`edit(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.edit), [`view(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.view) | Loads the related record's edit or View modal |
| [`update(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.update), [`update_raw(key, json)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.update_raw) | Saves the related record from its edit modal, typed or with any JSON |
| [`call_action::<A>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.call_action) | Runs a related record's action |
| [`call_bulk_action::<A>(keys, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.call_bulk_action) | Runs a bulk action on related records |
| [`action_form_state::<A>(key, input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.action_form_state), [`bulk_action_form_state::<A>(input)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.bulk_action_form_state) | A `TestFormState` for a live field of a related record's action's modal, or of a bulk action's |
| [`action_options::<A>(key, field, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.action_options), [`bulk_action_options::<A>(field, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.bulk_action_options) | Fetches the options of a select of either action's modal |
| [`link::<A>(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.link) | Attaches or associates the selected records with `AttachAction` or `AssociateAction` |
| [`attach(keys, join_row)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.attach) | Attaches the selected records with a `FormData` of the manager's join row form, written to each join row |
| [`linkable::<A>(search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.linkable), [`linkable_table::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.linkable_table) | Searches the records that may be attached or associated, or fetches the table that the action's picker opens |
| [`options(field, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.options), [`select_table(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.select_table) | Fetches the options of a relationship field of the related model, or the table that its `table_select` opens |
| [`export()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.export), [`export_with(choice)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.export_with) | Starts an export of the owner's related records that the manager's table selects |
| [`import(file, mapping)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.import) | Imports a file into the owner's related records |
| [`search(text)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.search), [`sort(column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.sort), [`filter(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.filter) | Sets the manager's search, sort or filter, by the related model's column |
| [`query(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.query) | Adds query pairs under the relation's name |
| [`page_url()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.page_url), [`prop()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestRelationManager.html#method.prop) | Returns the page's URL, or the path to the manager's table prop |

## Discussions and shared drafts

Discussion helpers use record route keys. Draft broadcast assertions use primary keys. See [collaboration tests](events-and-notifications.md#test-a-discussion).

| Helper | Sends |
|---|---|
| [`discussion::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.discussion) | `GET /admin/{resource}/{key}/discussion`, as JSON |
| [`post_message::<R>(key, message)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.post_message) | `POST /admin/{resource}/{key}/discussion`, with a [`MessageInput`](#input-builders) |
| [`mention_candidates::<R>(key, search)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.mention_candidates) | `GET /admin/{resource}/{key}/discussion/mentions?search=…` |
| [`page_discussion::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.page_discussion), [`post_page_message::<P>(message)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.post_page_message) | The same on a page's discussion |
| [`collaboration_draft::<R>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.collaboration_draft) | `GET /admin/{resource}/{key}/fields/{field}/collaboration` |
| [`start_draft::<R>(key, field, &update)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.start_draft), [`sync_draft::<R>(key, field, &update)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sync_draft) | `POST /admin/{resource}/{key}/fields/{field}/collaboration`, with the Yjs update |

## The query string, the panel and the tenant

Set the query and the context before choosing a request helper.

| Helper | Does |
|---|---|
| [`search(text)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.search) | `search=…` |
| [`sort(column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort), [`sort_relationship(relation, column, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort_relationship), [`sort_computed(name, direction)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.sort_computed) | `sort=…`, `-` for descending, with `halogen::table::SortDirection` |
| [`filter(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter), [`filter_relationship(relation, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_relationship), [`filter_named(name, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.filter_named) | `filter[…]=…` |
| [`query(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.query) | Any pairs, each encoded, such as `tab`, `group`, `page` and `per_page` |
| [`versions(pairs)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.versions) | The records' versions that the action runs and cell writes send |
| [`under::<Parent>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.under) | Puts the requests under a parent record, for a nested resource |
| [`lens(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.lens) | Sends the requests of a resource's list to one of its [lenses](../../resources/lenses.md) |
| [`in_cluster::<C>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.in_cluster) | Sends the requests of a resource or page that the panel files in the cluster `C`, but that names no cluster itself |
| [`panel::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.panel) | Sends the requests to the panel whose ID type is `P`, at its path and on its domain |
| [`tenant(&tenant)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.tenant) | Sends the requests under one of the panel's tenants |
| [`scope(callback).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.scope) | Runs the test's own code in the panel and under its tenant, as a request runs it, so a resource's methods and URLs reach the tenant's records |
| [`asset_version().await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.asset_version) | Returns the panel's Inertia asset version, which an Inertia visit sends as `x-inertia-version`. No request tells Rust the user's type, so name it: `app.halogen::<User>().asset_version().await` |

## Assertions on a page

`assert_halogen()` reads a full visit, and `assert_halogen_partial_reload()` a partial reload, such as a relation manager's `reload`. Both read a Halogen page's props into its props type, and with `contract-checks` they validate the props, the flash and the errors against the contract. `resource::<R>()` types the page, so its columns, fields and entries are those of `R`'s model.

| Assertion | Passes when |
|---|---|
| [`component(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.component) | The page's component is that one |
| [`resource::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.resource), [`resource_at::<R>(slug)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.resource_at) | The page belongs to the resource, at its own slug or at the `slug` that the panel registers it under, and types the page from then on |
| [`schema_page::<P>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.schema_page), [`schema_page_at::<P>(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.schema_page_at) | The page is the schema page `P`, at its own slug or at the `path` that a panel's `page_with` gives it, which types the page's form errors by `P`'s data from then on |
| [`load_table().await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.load_table) | Returns the page with its `records`, which a `lazy_loaded` list sends in a partial reload after its first paint. A list that holds its records already returns itself |
| [`assert_can_see_table_records(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_can_see_table_records), [`assert_can_not_see_table_records(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_can_not_see_table_records) | The rows include, or leave out, those route keys |
| [`assert_count_table_records(n)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_count_table_records) | The paginator has that total, or the page has that many rows for simple and cursor pagination |
| [`assert_table_column_exists(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_table_column_exists), [`assert_computed_column_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_computed_column_exists) | The table has the column, or the computed column. Both need `resource` |
| [`assert_table_filter_exists(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_table_filter_exists) | The table has the filter |
| [`assert_form_field_exists(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_exists), [`assert_form_field_does_not_exist(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_does_not_exist) | The form has the field, or lacks it. These and the other field assertions need `resource` |
| [`assert_form_field_hidden(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_hidden), [`assert_form_field_visible(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_visible) | The field starts hidden, or shown |
| [`assert_form_field_disabled(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_disabled), [`assert_form_field_enabled(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_enabled) | The field starts disabled, or enabled |
| [`assert_form_field_read_only(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_form_field_read_only) | The field is read-only |
| [`form_field(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.form_field) | Returns a field's props |
| [`submitted()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.submitted) | Returns what the form submits as the page opens, a `FormData` of the model with the record's version, for a save that changes a field or two. Needs `resource` |
| [`assert_has_form_errors(columns)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_has_form_errors), [`assert_has_no_form_errors()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_has_no_form_errors) | The page shows errors on those columns' fields, or none. The first needs `resource`, `schema_page` or `schema_page_at` |
| [`assert_infolist_entry_exists(entry)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_exists), [`assert_infolist_entry_hidden(entry)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_hidden), [`assert_infolist_entry_state(entry, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_infolist_entry_state) | The page has the entry, hides it, or shows that state in it. The entry is a column, an input's key or an [`EntryName`](#input-builders). Needs `resource` |
| [`assert_record_allowed(ability, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_allowed), [`assert_record_forbidden(ability, key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_forbidden) | The list lets the user view, update or delete the record, or doesn't |
| [`assert_record_action_visible::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_visible), [`assert_record_action_hidden::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_hidden) | The record shows the action, or hides it |
| [`assert_record_action_enabled::<A>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_enabled), [`assert_record_action_disabled::<A>(key, tooltip)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_disabled) | The record shows the action enabled, or disabled with that tooltip, an `Option<&str>` whose `None` asserts that it has none |
| [`assert_record_action_has_url(&action, key, url)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_record_action_has_url) | The record's URL action opens `url` |
| [`assert_bulk_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_bulk_action_visible), [`assert_bulk_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_bulk_action_hidden) | The selection bar offers the bulk action on a record of the page, or doesn't |
| [`assert_header_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_header_action_visible), [`assert_header_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_header_action_hidden) | The resource page's header shows the action, or hides it |
| [`assert_page_action_visible::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_visible), [`assert_page_action_hidden::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_hidden) | The header of a schema page, a custom page or a dashboard shows the action, or hides it |
| [`assert_page_action_enabled::<A>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_enabled), [`assert_page_action_disabled::<A>(tooltip)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_page_action_disabled) | That header shows the action enabled for the user, or disabled with that tooltip, or with none for `None` |
| [`assert_action_has_label::<A>(label)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_has_label), [`assert_action_has_color::<A>(color)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_has_color) | The action has that label or color, wherever the page shows it |
| [`assert_action_halted()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_action_halted) | The run that led to the page halted with a danger toast |
| [`assert_partial()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_partial) | The run did part of its work |
| [`assert_notified(status, title)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_notified), [`assert_notification(notification)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_notification), [`assert_not_notified()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_not_notified) | A toast has that status and title, or is that notification, or there is none |
| [`undo_url()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.undo_url), [`toast_action_url(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.toast_action_url), [`assert_no_toast_action(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_no_toast_action) | Returns the URL that a toast's **Undo** or named action posts to, or passes when no toast offers the action |
| [`saved_views()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.saved_views), [`saved_view(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.saved_view), [`assert_saved_view_missing(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_saved_view_missing) | Returns the views that the user may apply or one of them, or passes when none has that name |
| [`assert_widget_visible::<W>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_widget_visible), [`assert_widget_hidden::<W>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_widget_hidden), [`widget_data::<W>().await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.widget_data) | The page shows the widget under its name, or hides it. The last returns its data typed |
| [`ai_access()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.ai_access) | Returns the `AiAccessState` that a page placing `AiAccess`, or a user's View page, shows the viewer, or `None` |
| [`account_deletion()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.account_deletion) | Returns the `AccountDeletionState` that the profile of a panel with [account deletion](../../users-and-access/profile.md#delete-the-account) shows the user, with the policy's reason when it refuses them, or `None` |
| [`assert_render_hook_props(component, schema).await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.assert_render_hook_props) | The props that a render hook's `props_with` computes for this request are what the component's `.schema.json` describes, and returns them. Requires `contract-checks` |
| [`reload_only(props).await`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.reload_only) | Asks again for the props that it names, and returns the reloaded page |
| [`equals(path, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.equals), [`has(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.has), [`has_count(path, n)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.has_count), [`missing(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html#method.missing) | The props hold that value, a value, that many items, or nothing at the path |

## Global search assertions

Read a global search answer through `assert_global_search()`, then check the resources' groups by route key and the search providers' groups by ID.

| Method | Does |
|---|---|
| [`assert_global_search_result::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result), [`assert_global_search_result_missing::<R>(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result_missing) | Checks whether a resource's results include the route key |
| [`assert_global_search_result_url::<R, _>(key, page)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_result_url) | Checks the result's destination against a `ResourcePage`, such as `ResourcePage::Edit(&post.id)` |
| [`assert_global_search_group::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_group), [`assert_global_search_group_missing::<R>()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_group_missing) | Checks whether the response includes a resource's group |
| [`groups()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.groups), [`resources()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.resources) | Returns the result groups, or their resources' slugs |
| [`assert_global_search_provider_results(id, titles)`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.assert_global_search_provider_results) | Checks that a search provider's group holds those titles, in order |
| [`providers()`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableGlobalSearch.html#method.providers) | Returns the IDs of the search providers that have a group |

## JSON answers

[`AssertsHalogenJson`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html) comes with the prelude. Its assertions validate an endpoint's JSON under `contract-checks` and return typed values where the answer has them.

| Method | Reads |
|---|---|
| [`assert_options()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_options) | The `SelectOption`s that `options`, `filter_options`, `column_options`, `page_options`, `dashboard_options`, `record_page_options` and the options helpers of an action's modal answer |
| [`assert_option_page()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_option_page) | An [`OptionPage`](https://docs.rs/halogen/latest/halogen/testing/struct.OptionPage.html): the page of options that a select's **Load more** asks for with `page`, with `current_page`, `last_page`, `per_page` and the search's `total` |
| [`assert_option_form()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_option_form) | The `OptionForm` that `option_form` and `edit_option_form` answer |
| [`assert_select_table()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_select_table) | The `SelectTable` that `select_table` and a manager's `select_table` and `linkable_table` answer: the related resource's table, the page of its records and the option of each |
| [`assert_action_modal()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_action_modal) | What `action_modal` and `footer_action_modal` read: the modal's heading, description, content, `fill`, option labels and footer actions |
| [`assert_upload_token()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_upload_token) | The token that each upload helper answers, which a save submits in the file's place |
| [`assert_halogen_invalid(columns)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_halogen_invalid) | A `422` whose `ValidationErrorResponse` has an error on the field of each of `columns`, such as `[Customer::email]`, from a request that sends JSON, such as an option form's save or a cell's write |
| [`assert_upload_invalid()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html#tymethod.assert_upload_invalid) | A `422` whose `ValidationErrorResponse` has an error on the uploaded `file` |

## Form state responses

Live fields and form actions answer a [`FormStateResponse`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html): a patch that writes no record. It dereferences to the framework's `TestResponse` for the HTTP assertions, such as a `403`.

| Method | Does |
|---|---|
| [`assert_set(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.assert_set) | Passes when the change wrote that value |
| [`assert_not_set(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.assert_not_set) | Passes when the change left the field as the user set it |
| [`patch()`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html#method.patch) | Returns the whole change: the values written and each touched field's state |

## Input builders

Typed inputs keep a model's columns and their values paired. They serialize under the record's column names, and the query string follows the contract. A key type names what a column alone can't.

| Type | Methods |
|---|---|
| [`FormData<M>`](https://docs.rs/halogen/latest/halogen/form/struct.FormData.html) | `new()`, `set(column, value)`, `insert(column, value)` on borrowed data, `get(column)`, `set_relationship(relation, keys)` for a `belongs_to_many` field, `set_related(relation, values)` for a layout over a related record, as `set_related(Order::customer, FormData::new().set(Customer::email, ..))`, and `version(value)` |
| [`FieldPath<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html), a field that isn't a column of `M` | [`item(list, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html#method.item) for a field of a repeater's items, as `FieldPath::item(Customer::addresses, Address::city)`; [`block(list, block, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html#method.block) for one of a builder's blocks, as `FieldPath::block(Category::page, PageBlock::banner, BannerBlock::image)`; [`relationship(relation)`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html#method.relationship) for a relationship select, as `FieldPath::relationship(Product::tags)`; [`related(relation, field)`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html#method.related) for a field of a layout over a related record, as `FieldPath::related(Order::customer, Customer::email)`; [`related_value(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.FieldPath.html#method.related_value) for the field of a related value, as `FieldPath::related_value("reorder_below")` |
| [`EntryName<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.EntryName.html), an entry that isn't a column of `M` | [`relationship(relation, column)`](https://docs.rs/halogen/latest/halogen/testing/struct.EntryName.html#method.relationship), as `EntryName::relationship(Order::customer, Customer::name)`; [`computed(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.EntryName.html#method.computed) for the name that `TextEntry::computed` declares; [`related_value(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.EntryName.html#method.related_value) for the entry of a related value, which `TextEntry::related` or `CustomEntry::related` names after the form's field |
| [`TestFormState<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html) | [`record(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.record), [`set(column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.set), [`set_item(list, index, column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.set_item) for a repeater's item, [`set_block_item(list, index, block, column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.set_block_item) for a builder's block, [`set_related(relation, column, value)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.set_related) for a layout over a related record, [`acting_as(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.acting_as), [`acting_as_past_challenge(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormState.html#method.acting_as_past_challenge) |
| [`TestFormAction<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html) | [`record(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html#method.record), [`acting_as(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html#method.acting_as), [`acting_as_past_challenge(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.TestFormAction.html#method.acting_as_past_challenge) |
| [`ExportChoice`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html) | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.new), [`columns(names)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.columns), [`format(format)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.format), [`keys(keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.keys), [`options(options)`](https://docs.rs/halogen/latest/halogen/testing/struct.ExportChoice.html#method.options) for the input of the dialog's options |
| [`ImportMapping<M>`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html) | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html#method.new), [`column(column, header)`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html#method.column), [`options(options)`](https://docs.rs/halogen/latest/halogen/testing/struct.ImportMapping.html#method.options) for the input of the dialog's options |
| [`SavedViewChoice`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html) | [`new(name)`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.new), [`shared()`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.shared), [`as_default()`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.as_default), [`layout(layout)`](https://docs.rs/halogen/latest/halogen/testing/struct.SavedViewChoice.html#method.layout) |
| [`MessageInput`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html) | [`new(body)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.new), [`reply_to(id)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.reply_to), [`mention(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.mention), [`mention_key(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.MessageInput.html#method.mention_key), the last for a forged mention |
| [`StoreFixtures`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html) | [`new(&user, keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.new), [`search(term, keys)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.search), [`sort(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.sort), [`outside(key)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.outside), [`create(data)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.create), [`update(key, data)`](https://docs.rs/halogen/latest/halogen/testing/struct.StoreFixtures.html#method.update) |

## Rows without a request

These helpers run the resource's access and conversion directly, without a request, in the panel and under the tenant that the requests go to. See [export and import tests](exports-and-imports.md).

| Helper | Does |
|---|---|
| [`export_rows::<R>(&user).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_rows) | Reads the rows of `R`'s CSV export, its header first, for the records that the query string selects |
| [`export_rows_with::<R>(&user, choice).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.export_rows_with) | Reads them with the columns, records and options that an `ExportChoice` picks |
| [`import_row::<R>(&user, cells, mapping).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.import_row) | Writes one row of `R`'s import and answers an [`ImportOutcome`](https://docs.rs/halogen/latest/halogen/testing/enum.ImportOutcome.html), `Imported` or `Failed` with the reason that the file of failed rows gives |
| [`app.run_import_workflow::<R>(user, import)`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html#tymethod.run_import_workflow) | Runs a stored import's workflow step by step |

## Checks of a whole panel or extension

Boot checks cover declarations, smoke tests the basic requests and snapshots each role's visible schema. The conformance checks hold a plugin, a record store, a renderer, a theme or an icon set to its contract. See [extension tests](extensions.md).

| Function | Checks |
|---|---|
| [`assert_panel_boots(&panel)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_panel_boots.html) | The panel boots, with the boot check's report of every problem |
| [`assert_resource_smoke::<R>(&app, &user, denied, factory).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_resource_smoke.html) | `R` works end to end for `user`, and refuses each denied user what the policy denies them |
| [`assert_nested_resource_smoke::<N>(&app, &user, parent, denied, factory).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_nested_resource_smoke.html) | The nested resource `N` works end to end under the parent record whose route key is `parent`, as `assert_resource_smoke` checks a resource of its own |
| [`assert_schema_snapshot::<R>(&user, role).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_schema_snapshot.html) | The role's view of `R` matches `tests/snapshots/<slug>.<role>.json` |
| [`assert_tenant_isolation::<R, _>(&app, &user, &own, &record).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_tenant_isolation.html) | No request under `own` reaches `record`, a record of another tenant, or writes to it |
| [`assert_tenant_owns::<R, _>(&app, &user, &own, forged, foreign).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_tenant_owns.html) | A create belongs to `own`, and another tenant's relationship values are refused |
| [`assert_custom_props(&panel, component, schema)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_custom_props.html) | The props that the panel sets once on each use of `component` match its `.schema.json`. Requires `contract-checks` |
| [`dashboard_schema::<D>()`](https://docs.rs/halogen/latest/halogen/testing/fn.dashboard_schema.html) | Returns the dashboard's schema before a request fills it in: its title, columns, filters and header actions, without its URL or its widgets |
| [`assert_plugin_conforms::<U, R>(plugin)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_plugin_conforms.html) | `plugin`, as the panel would add it, meets the panel's contract with the renderer `R`, in an `Admin` panel of its own without tenants, whose database notifications are `FixtureNotification`s |
| [`assert_plugin_conforms_in::<P, R, _, _>(panel)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_plugin_conforms_in.html) | The same for the plugin `P` as `panel` adds it: a panel of any ID, with its tenant and the resources that a generic plugin takes |
| [`assert_store_conforms::<S, U>(&app, fixtures).await`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_store_conforms.html) | The record store `S` keeps the store contract |
| [`assert_renderer_conforms::<R>()`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_renderer_conforms.html) | The renderer `R` keeps the renderer contract: its ID, schema version, bundle files, shared modules, a manifest entry under `PAGES` for every page component, its stubs and its stylesheet |
| [`assert_theme_conforms::<T, R>()`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_theme_conforms.html) | The theme `T` loads only its own files, sets and selects only what its version of the [theme contract](../../extending/themes.md#the-theme-contract) holds, and over the renderer `R`'s stylesheet keeps core's contrast rules in light and dark mode and every density |
| [`assert_icon_set_conforms::<S>()`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_icon_set_conforms.html) | The [icon set](../../panels/branding.md#icon-sets) `S` keeps a set's rules, which the panel's boot checks too, and gives every `IconAlias` of this Halogen's contract a custom icon that it draws |

A plugin crate has no application of its own. [`plugin_app(env!("CARGO_MANIFEST_DIR"), panel)`](https://docs.rs/halogen/latest/halogen/testing/fn.plugin_app.html) builds its feature tests' application on an in-memory SQLite database, and migrates the table of [`FixtureNotification`](https://docs.rs/halogen/latest/halogen/testing/struct.FixtureNotification.html), the test kit's database notifications, which a panel with a queued action shows with `.database_notifications::<FixtureNotification>()`. [`FixtureUser`](https://docs.rs/halogen/latest/halogen/testing/struct.FixtureUser.html), built with `FixtureUser::new(id, name)`, is the user its requests act as. It serializes and deserializes, so a job that carries the user runs with it.

## Assertions on events and fakes

Start the framework's fake before the operation. An event fake keeps listeners from running, so a test of the activity log or an undo goes without one. See [event tests](events-and-notifications.md).

A queued action's run is one batch of the panel's notification store's jobs, whether it runs a record's action, a selection's, a list's header action or a page's. The queue fake holds the batch, and the test runs its jobs one at a time with `app.job(..)`, then its callback with `app.callback(..)`. See [Test a queued action](actions.md#test-a-queued-action).

| Function or trait | On | Asserts |
|---|---|---|
| [`assert_write_event::<E>(&events, matches)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_write_event.html) | The event fake | A write event: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `FilesNotDeleted`, `PageSaved`, or an action's run, `ActionRan`, `BulkActionRan`, `ResourceActionRan`, `PageActionRan` or `PanelActionRan` |
| [`assert_security_event::<E>(&events, matches)`](https://docs.rs/halogen/latest/halogen/testing/fn.assert_security_event.html) | The event fake | A security event, such as `LoginFailed` |
| [`AssertsDatabaseNotifications`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDatabaseNotifications.html) | The notification fake | [`assert_database_notification_sent::<T>(&user, matches)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDatabaseNotifications.html#tymethod.assert_database_notification_sent), [`assert_database_notification_not_sent::<T>(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDatabaseNotifications.html#tymethod.assert_database_notification_not_sent) |
| [`AssertsHalogenBroadcasts`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenBroadcasts.html) | The broadcast fake | [`assert_record_broadcast::<R, U>(key)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenBroadcasts.html#tymethod.assert_record_broadcast), [`assert_notification_broadcast(&user, title)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenBroadcasts.html#tymethod.assert_notification_broadcast) |
| [`AssertsQueuedActions`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html) | The queue fake | [`assert_action_queued::<A>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html#tymethod.assert_action_queued); [`assert_bulk_batch(jobs)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html#tymethod.assert_bulk_batch), a job for each 100 selected records, or one for a record action, a collection action or an action on no record; [`queued_run::<R, S, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html#tymethod.queued_run) for the jobs and callback of the last queued run of `R`'s own actions, the list's header among them, of `S`, the panel's notification store; [`queued_page_run::<P, S>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html#tymethod.queued_page_run) for the page `P`'s header actions, under its cluster's path too; [`queued_relation_manager_run::<R, M, S, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html#tymethod.queued_relation_manager_run) for a relation manager's |
| [`AssertsQueuedExports`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedExports.html) | The queue fake | [`queued_export_plan::<R, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedExports.html#tymethod.queued_export_plan) for the recorded plan job to run with `app.job(..)`, [`assert_export_queued::<R, _>(jobs)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedExports.html#tymethod.assert_export_queued) for a batch of that many range jobs, [`queued_export::<R, _>()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedExports.html#tymethod.queued_export) for the last batch's jobs and callback. Each panics when nothing was recorded |
| [`AssertsDiscussionNotifications`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html) | The notification fake | [`assert_discussion_notified(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html#tymethod.assert_discussion_notified), [`assert_discussion_notified_where(&user, matches)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html#tymethod.assert_discussion_notified_where), [`assert_not_notified(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html#tymethod.assert_not_notified), [`deliver_discussion_notification(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html#tymethod.deliver_discussion_notification) |
| [`AssertsDiscussionMail`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionMail.html) | The mail fake | [`assert_discussion_mailed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionMail.html#tymethod.assert_discussion_mailed), [`assert_discussion_not_mailed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionMail.html#tymethod.assert_discussion_not_mailed) |
| [`AssertsDiscussionBroadcasts`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionBroadcasts.html) | The broadcast fake | [`assert_discussion_broadcast::<R, U>(key)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionBroadcasts.html#tymethod.assert_discussion_broadcast) |
| [`AssertsCollaboration`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsCollaboration.html) | The broadcast fake | [`assert_draft_synced::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsCollaboration.html#tymethod.assert_draft_synced), [`assert_draft_not_synced::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsCollaboration.html#tymethod.assert_draft_not_synced), [`assert_attachments_settled::<R, U>(key, field)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsCollaboration.html#tymethod.assert_attachments_settled) |
| [`TestPanel`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html) | The panel's activity log | [`assert_activity_logged::<R>(key, matches).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.assert_activity_logged), whose predicate reads a [`LoggedActivity`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html) with [`changed(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html#method.changed) and [`change(field)`](https://docs.rs/halogen/latest/halogen/testing/struct.LoggedActivity.html#method.change), and [`assert_activity_not_logged::<R>(key).await`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.assert_activity_not_logged) |

## A screen's rules

`resolve_screen` resolves a screen of the assistant's `show-screen` as the tool does for a user, under the tenant that `tenant` names, with no conversation and no provider. A test of what a [screen](../../integrations/screens.md) refuses or shows reads its answer.

| Method | On | Gives and asserts |
|---|---|---|
| [`resolve_screen(&user, json!({..}))`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html#method.resolve_screen) | `app.halogen().tenant(&title)` | A [`ScreenResolution`](https://docs.rs/halogen/latest/halogen/testing/struct.ScreenResolution.html): the `view` as the user sees it, and each fault with its `path` and `message` |
| [`assert_resolved()`](https://docs.rs/halogen/latest/halogen/testing/struct.ScreenResolution.html#method.assert_resolved) | `ScreenResolution` | No fault refuses the screen |
| [`assert_fault(path, message)`](https://docs.rs/halogen/latest/halogen/testing/struct.ScreenResolution.html#method.assert_fault) | `ScreenResolution` | The screen is refused with `message` at `path`, such as `parts[0].stats[0].column` |

## Stand-ins for providers

A plugin that fills one of the panel's provider contracts tests it beside a stand-in, and an application tests a panel that a plugin's provider joins. A clone of a stand-in shares what it records, so a test keeps one for its assertions. See [extension tests](extensions.md).

| Stand-in | Builds with | Asserts |
|---|---|---|
| [`FakeExportFormat`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeExportFormat.html), an export format that writes a line of JSON for each row | [`new(id, extension)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeExportFormat.html#method.new), offered by `ExportAction::formats` and picked by `ExportChoice::format` | [`assert_wrote(columns, rows)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeExportFormat.html#method.assert_wrote), [`assert_nothing_written()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeExportFormat.html#method.assert_nothing_written) |
| [`FakeGlobalSearchProvider`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html), a search provider with fixed results | [`new(id, label)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html#method.new), [`result(title, url)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html#method.result) | [`assert_searched(search)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html#method.assert_searched), [`assert_nothing_searched()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html#method.assert_nothing_searched), [`searches()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeGlobalSearchProvider.html#method.searches) |
| [`FakeMultiFactorAuthenticationProvider<U>`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html), a second factor that sends nothing and accepts one code, `123456` by default | [`new(id)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.new), [`code(code)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.code), [`enable(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.enable) | [`assert_prepared_for(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.assert_prepared_for), [`assert_verified_for(&user)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.assert_verified_for), [`assert_nothing_prepared()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeMultiFactorAuthenticationProvider.html#method.assert_nothing_prepared) |
| [`FakeTranslations`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeTranslations.html), a [translation driver](../../forms/translatable-fields.md) over the JSON maps themselves, for a panel that installs no translations plugin | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeTranslations.html#method.new), [`translates(column)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeTranslations.html#method.translates), [`fallback(locale)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeTranslations.html#method.fallback), given to `Panel::translation_driver` | Nothing: a test reads the columns back |

Two more stand in for the parties whose keys sign what the panel verifies. They come with Halogen's [`testing` feature](../reference/optional-features.md#server-capabilities).

| Stand-in | Builds with | Gives |
|---|---|---|
| [`FakeIdentityProvider`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeIdentityProvider.html), an organization's identity provider for [enterprise-managed authorization](../../integrations/oauth.md#enterprise), with an ES256 key that it generates | [`new(issuer, kid)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeIdentityProvider.html#method.new) | [`jwk_set()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeIdentityProvider.html#method.jwk_set), which the framework's HTTP fake serves at the trusted JWK set URI, and [`id_jag(claims)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeIdentityProvider.html#method.id_jag), an ID-JAG signed with its key, whose `iss` is the issuer |
| [`FakeAuthenticator`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeAuthenticator.html), a device with one passkey that signs for `APP_URL`'s relying party, with the `passkeys` feature too | [`new()`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeAuthenticator.html#method.new), or [`with_id(id)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeAuthenticator.html#method.with_id) for a credential ID of your own | [`create(&options)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeAuthenticator.html#method.create), the credential for a registration's options, and [`get(&options, counter)`](https://docs.rs/halogen/latest/halogen/testing/struct.FakeAuthenticator.html#method.get), the assertion for a challenge's or a passkey login's, with a counter that grows with each use |

## Account helpers

These traits add session states, authentication codes and mail links to the framework's test objects. See [account-flow tests](accounts.md).

| Helper | Does |
|---|---|
| [`request.acting_as_past_challenge(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html#tymethod.acting_as_past_challenge) | Acts as the user with the session that a passed multi-factor challenge leaves. A `TestFormState` and a `TestFormAction` have it too |
| [`app_authentication_code(&user)`](https://docs.rs/halogen/latest/halogen/testing/fn.app_authentication_code.html) | The code that the user's authenticator app shows at `laravel::now()` |
| [`mail.email_authentication_code(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ReadsEmailAuthenticationCodes.html#tymethod.email_authentication_code) | The last code that the challenge mailed to the user |
| [`request.with_password_confirmed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html#tymethod.with_password_confirmed) | Seeds the session as the confirm page leaves it |
| [`request.impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html#tymethod.impersonated_by) | Seeds the session as an impersonation's link leaves it |
| [`response.impersonation_url()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.impersonation_url), [`assert_impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.assert_impersonated_by), [`assert_not_impersonating()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.assert_not_impersonating) | Read and check an impersonation |
| [`mail.email_change_verification_url(email)`](https://docs.rs/halogen/latest/halogen/testing/trait.ReadsEmailChangeLinks.html#tymethod.email_change_verification_url), [`mail.email_change_revert_url(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ReadsEmailChangeLinks.html#tymethod.email_change_revert_url) | The links that an email change mails |
| [`request.submitted_from(page)`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html#tymethod.submitted_from) | Sends the request as an Inertia form from `page`, so errors redirect back |

## HTTP conformance cases

A test target of the application runs the shared cases of `conformance/http` with [`HttpCases`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html) as its own harness, and reports each case as a test named by its path without `.json`, such as `lists/search`.

| Method | Does |
|---|---|
| [`HttpCases::read(directory)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.read) | Reads every case beneath the directory, and checks each against the format's `case.schema.json` when `contract-checks` is enabled |
| [`only(area)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.only), [`except(area)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.except) | Keeps, or leaves out, the cases of one directory, such as `smoke` |
| [`known_missing(path)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.known_missing) | Reads the cases that the application doesn't pass yet, each with the phase that passes it. A listed case that fails is ignored, and one that passes fails |
| [`acting_as_first(User::role)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.acting_as_first) | Signs a persona in as the user with the lowest key whose column holds it, past the multi-factor challenge |
| [`run(app)`](https://docs.rs/halogen/latest/halogen/testing/struct.HttpCases.html#method.run) | Runs each case on the application that `app` configures, with the case's `env` over its environment, and returns the exit code that `main` returns |

Declare the target without libtest's harness. Its `main` chains these methods and returns `run`'s exit code.

```toml {title="Cargo.toml"}
[[test]]
name = "conformance"
path = "tests/conformance.rs"
harness = false
```

The arguments are libtest's, so `cargo test --test conformance -- lists/` runs the cases under `lists/`. Each persona keeps its own cookies between steps. Expected objects match exactly unless `$etc: true` permits additional keys. `$any` matches any value, `$absent` a key that isn't there, and `{ "$contains": [..] }` a list that holds an item for each of its own. `{ "$capture": "token" }` keeps a header's text, or a text or a number of a JSON body or of a page's props or flash, which a later step sends as `{token}` in its path, a header or its JSON body. `"{token}"` alone in a body is the value itself, so a number stays one. A step's response accepts a difference on purpose in its `rust` field, with a note. A failure names the case, the step and each mismatch, and the expected values come from the contract and Halogen's rules.

## The development server

[`DevMcp`](https://docs.rs/halogen/latest/halogen/testing/struct.DevMcp.html) calls the tools of [`halogen:mcp`](../../getting-started/coding-agents.md) without its transport. It needs the `dev-mcp` feature in the dev-dependencies.

| Method | Does |
|---|---|
| [`DevMcp::new(&app).await`](https://docs.rs/halogen/latest/halogen/testing/struct.DevMcp.html#method.new) | Opens the application's server |
| [`tool_names()`](https://docs.rs/halogen/latest/halogen/testing/struct.DevMcp.html#method.tool_names) | The tools that it lists: none where `APP_ENV` is neither `local` nor `testing` |
| [`call(name, arguments).await`](https://docs.rs/halogen/latest/halogen/testing/struct.DevMcp.html#method.call) | Calls a tool with a JSON object, and returns its answer or the error that it tells the agent. With `contract-checks`, the answer is checked against what the tool says of it |
| [`assert_cases(path, User::role).await`](https://docs.rs/halogen/latest/halogen/testing/struct.DevMcp.html#method.assert_cases) | Runs the cases of a file such as `conformance/dev-mcp/cases.json`, each persona being the user with the lowest key whose column holds it |

## The prelude

Import `halogen::testing::prelude::*` beside `laravel::testing::prelude::*`. As the framework's prelude does, it holds the traits whose methods your tests call, and `FormData`. Import the types and functions on this page from `halogen::testing`, as `use halogen::testing::{ExportChoice, assert_resource_smoke};`.

| Trait | Extends | With |
|---|---|---|
| [`InteractsWithHalogen`](https://docs.rs/halogen/latest/halogen/testing/trait.InteractsWithHalogen.html) | `Application` | [`app.halogen()`](https://docs.rs/halogen/latest/halogen/testing/trait.InteractsWithHalogen.html#tymethod.halogen) |
| [`AssertsHalogenPages`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenPages.html) | `TestResponse` | [`assert_halogen()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenPages.html#tymethod.assert_halogen), [`assert_halogen_partial_reload()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenPages.html#tymethod.assert_halogen_partial_reload) |
| [`AssertsHalogenJson`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenJson.html) | `TestResponse` | The [JSON answers](#json-answers) |
| [`MakesPrecognitiveRequests`](https://docs.rs/halogen/latest/halogen/testing/trait.MakesPrecognitiveRequests.html) | `TestRequest` | `precognitive_only` |
| [`AssertsPrecognition`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsPrecognition.html) | `TestResponse` | `assert_precognition_invalid`, `assert_precognition_link_invalid` |
| [`SubmitsHalogenForms`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html) | `TestRequest` | [`submitted_from(page)`](https://docs.rs/halogen/latest/halogen/testing/trait.SubmitsHalogenForms.html#tymethod.submitted_from) |
| [`PassesMultiFactorChallenges`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html) | `TestRequest` | [`acting_as_past_challenge(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.PassesMultiFactorChallenges.html#tymethod.acting_as_past_challenge) |
| [`ConfirmsPasswords`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html) | `TestRequest` | [`with_password_confirmed(&user)`](https://docs.rs/halogen/latest/halogen/testing/trait.ConfirmsPasswords.html#tymethod.with_password_confirmed) |
| [`ImpersonatesUsers`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html) | `TestRequest` | [`impersonated_by(&admin)`](https://docs.rs/halogen/latest/halogen/testing/trait.ImpersonatesUsers.html#tymethod.impersonated_by) |
| [`AssertsImpersonation`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html) | `TestResponse` | [`impersonation_url()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsImpersonation.html#tymethod.impersonation_url), `assert_impersonated_by`, `assert_not_impersonating` |
| [`ReadsEmailAuthenticationCodes`](https://docs.rs/halogen/latest/halogen/testing/trait.ReadsEmailAuthenticationCodes.html), [`ReadsEmailChangeLinks`](https://docs.rs/halogen/latest/halogen/testing/trait.ReadsEmailChangeLinks.html) | The mail fake | The codes and links that the account flows mail |
| [`AssertsDatabaseNotifications`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDatabaseNotifications.html), [`AssertsHalogenBroadcasts`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsHalogenBroadcasts.html), [`AssertsQueuedActions`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedActions.html), [`AssertsQueuedExports`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsQueuedExports.html), [`AssertsDiscussionNotifications`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionNotifications.html), [`AssertsDiscussionMail`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionMail.html), [`AssertsDiscussionBroadcasts`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsDiscussionBroadcasts.html), [`AssertsCollaboration`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsCollaboration.html) | The notification, broadcast, queue and mail fakes | The [assertions on fakes](#assertions-on-events-and-fakes) |
| [`AssertsGlobalSearch`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsGlobalSearch.html) | `TestResponse` | [`assert_global_search()`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsGlobalSearch.html#tymethod.assert_global_search) |
| [`AssertsApi`](https://docs.rs/halogen/latest/halogen/testing/trait.AssertsApi.html) | `TestResponse` | The HTTP API's [problem assertions](http-api.md) |
| [`RunsImportWorkflows`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html) | `Application` | [`run_import_workflow::<R>(user, import)`](https://docs.rs/halogen/latest/halogen/testing/trait.RunsImportWorkflows.html#tymethod.run_import_workflow) |

## See also

- Explanation: [Testing a panel](index.md)
- Testing: [Test pages, dashboards and widgets](pages-and-widgets.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- How-to: [Test server extensions and stores](extensions.md)
