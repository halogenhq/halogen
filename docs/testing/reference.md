---
title: halogen::testing
description: Every request helper, assertion and check of halogen::testing, grouped by what it tests, with the request each helper sends and links to docs.rs.
type: reference
related:
  - testing/set-up
  - testing/resources
  - testing/actions
  - testing/smoke-tests
---

`halogen::testing` holds the panel's half of your feature tests: requests typed by your resources, assertions on Halogen's pages, checks of a whole resource or panel, and assertions on the framework's fakes. Signatures are on [docs.rs](https://docs.rs/halogen/latest/halogen/testing/index.html).

## Requests to a resource

`app.halogen()` returns a [`TestPanel`](https://docs.rs/halogen/latest/halogen/testing/struct.TestPanel.html) for the panel at `/admin`, whose helpers return the framework's `TestRequest`. Each row gives the request it sends to Shop's panel; a record goes by its route key.

| Helper | Sends |
|---|---|
| `index::<OrderResource>()` | `GET /admin/orders` |
| `create::<OrderResource>()` | `GET /admin/orders/create`, or for a simple resource `GET /admin/categories?create=1`, its list with the create modal open |
| `show::<OrderResource>(key)` | `GET /admin/orders/{key}`, the View page |
| `edit::<OrderResource>(key)` | `GET /admin/orders/{key}/edit`, or for a simple resource `GET /admin/categories?edit={key}` |
| `options::<OrderResource>(field)` | `GET /admin/orders/fields/{field}/options`, a relationship select's options |
| `filter_options::<ProductResource>(filter)` | `GET /admin/products/filters/{filter}/options`, a relationship filter's options |
| `option_form::<OrderResource>(field)` | `GET /admin/orders/fields/{field}/option-form`, the select's create form |
| `edit_option_form::<OrderResource>(field, key)` | `GET /admin/orders/fields/{field}/option-form/{key}`, the select's edit form |
| `global_search(search)` | `GET /admin/global-search?search=…` |

Guides: [Test resource pages and writes](resources.md), [Test forms](forms.md#fetch-a-relationship-selects-options).

## Writes

| Helper | Sends |
|---|---|
| `store::<CustomerResource>(input)` | `POST /admin/customers`, with a `FormData<Customer>` as JSON |
| `store_raw::<CustomerResource>(json)` | `POST /admin/customers`, with any JSON |
| `update::<CustomerResource>(key, input)` | `PATCH /admin/customers/{key}`, with a `FormData<Customer>` as JSON |
| `update_raw::<CustomerResource>(key, json)` | `PATCH /admin/customers/{key}`, with any JSON |
| `autosave::<OrderResource>(key, input)` | `PATCH /admin/orders/{key}?_autosave=1` |
| `update_column::<OrderResource, _>(key, column, value)` | `PATCH /admin/orders/{key}/columns/{name}`, an editable cell's write, with the row's version when `versions` gives it |
| `create_option::<OrderResource, Customer>(field, input)` | `POST /admin/orders/fields/{field}/option-form`, with a `FormData<Customer>` |
| `update_option::<OrderResource, Customer>(field, key, input)` | `PATCH /admin/orders/fields/{field}/option-form/{key}` |
| `form_state::<CustomerResource>(input)` | A `TestFormState` for `POST /admin/customers/form-state`, built with `set`, `record` and `acting_as`, that answers a `FormStateResponse` |
| `export::<OrderResource>()` | `POST /admin/orders/exports`, with the query string in the body |
| `export_with::<OrderResource>(choice)` | `POST /admin/orders/exports`, with the `columns`, `format` and `keys` an `ExportChoice` picks |
| `import::<CustomerResource>(file, mapping)` | `POST /admin/customers/import`, a multipart form of the file, named `import.xlsx` or `import.csv` by its bytes, and an `ImportMapping<Customer>` |
| `save_view::<OrderResource>(choice)` | `POST /admin/orders/saved-views`, with the query string and what a `SavedViewChoice` picks |
| `update_view::<OrderResource>(&id, changes)` | `PATCH /admin/orders/saved-views/{id}`, with what a `SavedViewChanges` sets |
| `delete_view::<OrderResource>(&id)` | `DELETE /admin/orders/saved-views/{id}` |

`FormData::<M>::new()` is a form's input typed by the model's columns: `set(column, value)` takes the type the field writes, `set_relationship(relation, keys)` a `#[belongs_to_many]` field's keys, and `version(value)` the record's version for a [stale-save](resources.md#catch-a-stale-save) check. Guides: [Test resource pages and writes](resources.md#create-save-and-delete-a-record), [Test tables](tables.md#test-saved-views), [Test exports and imports](exports-and-imports.md).

## Actions

| Helper | Sends |
|---|---|
| `call_action::<OrderResource, MarkAsShipped>(key, input)` | `POST /admin/orders/{key}/actions/mark-as-shipped`, with the input as JSON and the record's version when `versions` gives it |
| `call_resource_action::<R, A>(input)` | `POST /admin/{resource}/actions/{action}`, an action on no record |
| `call_bulk_action::<OrderResource, MarkSelectedAsShipped>(keys, input)` | `POST /admin/orders/bulk-actions/mark-selected-as-shipped`, with `{ "keys": [...], "input": {...} }` |
| `call_bulk_action_on_matching::<R, A>(input)` | The same, with `{ "all": true, "input": {...} }` over the query string's matches |
| `call_bulk_action_on_matching_except::<R, A>(except, input)` | The same, with `{ "all": true, "except": [...], "input": {...} }` |
| `call_bulk_collection_action::<R, A>(keys, input)` | A collection action's run, once on the whole selection |
| `call_form_action::<R, A>(input)` | A `TestFormAction` for `POST /admin/{resource}/form-actions/{action}`, built with `record` and `acting_as`, that answers a `FormStateResponse` |

Guide: [Test actions](actions.md).

## Requests to a page

| Helper | Sends |
|---|---|
| `page::<ShopDashboard>()` | `GET /admin`, the home dashboard; a schema page, a custom page or a dashboard at its slug, under its cluster's path when it joins one |
| `submit::<P>(input)` | `PATCH` to the schema page's URL, with a `FormData` of the page's data |
| `call_page_action::<P, A>(input)` | `POST {page}/actions/{action}`, an action of the page's header |
| `call_page_form_action::<P, A>(input)` | A `TestFormAction` for `POST {page}/form-actions/{action}` |
| `page_options::<ShopDashboard>(field)` | `GET /admin/fields/{field}/options`, a dashboard filter's options |
| `record_page::<P>(key)` | `GET /admin/{resource}/{key}/{slug}`, a record page |
| `submit_record_page::<P>(key, input)` | `PATCH /admin/{resource}/{key}/{slug}` |
| `relation_manager::<OrderResource, M>(key)` | A `TestRelationManager` for a manager under the record, with `page()`, `reload(version)`, `store`, `edit`, `update`, `view`, `call_action`, `call_bulk_action`, `link`, `linkable`, `options`, `search`, `sort`, `filter`, `query`, `page_url()` and `prop()` |

Guides: [Test pages, dashboards and widgets](pages-and-widgets.md), [Test resource pages and writes](resources.md#test-a-relation-manager).

## Discussions and shared drafts

| Helper | Sends |
|---|---|
| `discussion::<R>(key)` | `GET /admin/{resource}/{key}/discussion`, as JSON |
| `post_message::<R>(key, message)` | `POST /admin/{resource}/{key}/discussion`, with a `MessageInput` |
| `mention_candidates::<R>(key, search)` | `GET /admin/{resource}/{key}/discussion/mentions?search=…` |
| `page_discussion::<P>()`, `post_page_message::<P>(message)` | The same on a page's discussion |
| `collaboration_draft::<R>(key, field)` | `GET /admin/{resource}/{key}/fields/{field}/collaboration` |
| `start_draft::<R>(key, field, &update)`, `sync_draft::<R>(key, field, &update)` | `POST /admin/{resource}/{key}/fields/{field}/collaboration`, with the Yjs update |

Guide: [Test events, notifications and realtime](events-and-notifications.md#test-a-discussion).

## The query string, the panel and the tenant

These return a `TestPanel` whose requests that follow carry them:

| Helper | Does |
|---|---|
| `search(text)` | `search=…` |
| `sort(column, direction)`, `sort_relationship(relation, column, direction)`, `sort_computed(name, direction)` | `sort=…`, `-` for descending |
| `filter(column, value)`, `filter_relationship(relation, key)`, `filter_named(name, value)` | `filter[…]=…` |
| `query(pairs)` | Any pairs, each encoded, such as `tab`, `group`, `page` and `per_page` |
| `versions(pairs)` | The records' versions that the action runs and cell writes send |
| `under::<Parent>(key)` | Puts the requests under a parent record, for a nested resource |
| `panel::<P>()` | Sends the requests to the panel whose ID type is `P`, at its path and on its domain |
| `tenant(&tenant)` | Sends the requests under one of the panel's tenants |

`index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the pages' URLs. `scope(async || ..)` runs the test's own code in the panel and under the tenant, as a request of the panel runs its code, and returns what it returns. Guides: [Test tables](tables.md), [Test tenant isolation](tenancy.md#run-your-own-code-under-a-tenant).

## Assertions on a page

`response.assert_halogen()` returns an [`AssertableHalogenPage`](https://docs.rs/halogen/latest/halogen/testing/struct.AssertableHalogenPage.html), whose assertions chain:

| Assertion | Passes when |
|---|---|
| `component(name)` | The page's component is that one |
| `resource::<R>()` | The page belongs to the resource, which types the page from then on |
| `assert_can_see_table_records(keys)`, `assert_can_not_see_table_records(keys)` | The rows include, or leave out, those route keys |
| `assert_count_table_records(n)` | The table matches that many records |
| `assert_table_column_exists(column)` | The table has the column; needs `resource` |
| `assert_computed_column_exists(name)` | The table has the computed column; needs `resource` |
| `assert_table_filter_exists(name)` | The table has the filter |
| `assert_form_field_exists(name)`, `assert_form_field_does_not_exist(name)` | The form has the field, or lacks it |
| `assert_form_field_hidden(name)`, `assert_form_field_visible(name)` | The field starts hidden, or shown |
| `assert_form_field_disabled(name)`, `assert_form_field_enabled(name)` | The field starts disabled, or enabled |
| `assert_form_field_read_only(name)` | The field is read-only |
| `assert_has_form_errors(columns)`, `assert_has_no_form_errors()` | The page shows errors on those columns' fields, or none; the first needs `resource` |
| `assert_infolist_entry_exists(name)`, `assert_infolist_entry_hidden(name)`, `assert_infolist_entry_state(name, value)` | The page has the entry, hides it, or shows that state in it |
| `assert_record_allowed(ability, key)`, `assert_record_forbidden(ability, key)` | The list lets the user view, update or delete the record, or doesn't |
| `assert_record_action_visible::<A>(key)`, `assert_record_action_hidden::<A>(key)` | The record shows the action, or hides it |
| `assert_record_action_enabled::<A>(key)`, `assert_record_action_disabled::<A>(key, tooltip)` | The record shows the action enabled, or disabled with that tooltip |
| `assert_record_action_has_url(&action, key, url)` | The record's URL action opens `url` |
| `assert_bulk_action_visible::<A>()`, `assert_bulk_action_hidden::<A>()` | The selection bar offers the bulk action, or doesn't |
| `assert_header_action_visible::<A>()`, `assert_header_action_hidden::<A>()` | The resource page's header shows the action, or hides it |
| `assert_page_action_visible::<A>()`, `assert_page_action_hidden::<A>()` | The header of a schema page, a custom page or a dashboard shows the action, or hides it |
| `assert_action_has_label::<A>(label)`, `assert_action_has_color::<A>(color)` | The action has that label or color, in the page's locale |
| `assert_action_halted()` | The run that led to the page halted with a danger toast |
| `assert_outcome(key, outcome)`, `bulk_outcome()` | The bulk run did that with the record; the second returns every record's outcome |
| `assert_partial()` | The run did part of its work |
| `assert_notified(status, title)`, `assert_notification(notification)`, `assert_not_notified()` | A toast has that status and title, or is that notification, or there is none |
| `undo_url()`, `toast_action_url(name)`, `assert_no_toast_action(name)` | The URL a toast's **Undo** or named action posts to; or no toast offers the action |
| `saved_views()`, `saved_view(name)`, `assert_saved_view_missing(name)` | The views the user may apply, one of them, or none of that name |
| `assert_widget_visible::<W>()`, `assert_widget_hidden::<W>()`, `widget_data::<W>().await` | The page shows the widget, or hides it; the last returns its data typed |
| `form_field(name)` | Returns a field's props |
| `reload_only(props).await` | Asks again for the props it names, and returns the reloaded page |
| `equals(path, value)`, `has(path)`, `has_count(path, n)`, `missing(path)` | The props hold that value, a value, that many items, or nothing at the path |

The page dereferences to the framework's `AssertablePage` for the rest, such as `prop` and `flash`. `response.assert_global_search()` reads a global search's answer, with `assert_global_search_result`, `assert_global_search_result_missing`, `assert_global_search_result_url`, `assert_global_search_group` and `assert_global_search_group_missing`.

## Form state responses

A live field's change and a form action's run answer a [`FormStateResponse`](https://docs.rs/halogen/latest/halogen/testing/struct.FormStateResponse.html), which dereferences to the framework's `TestResponse`:

| Method | Does |
|---|---|
| `assert_set(column, value)` | Passes when the change wrote that value |
| `assert_not_set(column)` | Passes when the change left the field as the user set it |
| `patch()` | Returns the whole change: the values written and each touched field's state |

## Rows without a request

| Helper | Does |
|---|---|
| `export_rows::<R>(&user).await` | Reads the rows of `R`'s CSV export, for the records the query string selects |
| `export_rows_with::<R>(&user, choice).await` | Reads them with the columns and records an `ExportChoice` picks |
| `import_row::<R>(&user, cells, mapping).await` | Writes one row of `R`'s import and answers an `ImportOutcome` |
| `app.run_import_workflow::<R>(user, import)` | Runs a stored import's workflow step by step |

Each runs in the panel and under the tenant of its `TestPanel`. Guide: [Test exports and imports](exports-and-imports.md).

## Checks of a whole resource or panel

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

Guides: [Smoke-test every resource](smoke-tests.md), [Test authorization](authorization.md), [Test tenant isolation](tenancy.md), [Test plugins, stores and renderers](extensions.md).

## Assertions on events and fakes

| Function or trait | On | Asserts |
|---|---|---|
| `assert_write_event::<E>(&events, matches)` | the event fake | A write event: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan` |
| `assert_security_event::<E>(&events, matches)` | the event fake | A security event, such as `LoginFailed` |
| `DatabaseNotificationAssertions` | the notification fake | `assert_database_notification_sent::<T>(&user, matches)`, `assert_database_notification_not_sent::<T>(&user)` |
| `BroadcastAssertions` | the broadcast fake | `assert_record_broadcast::<R, U>(key)`, `assert_notification_broadcast(&user, title)` |
| `QueueAssertions` | the queue fake | `assert_action_queued::<A>()`, `assert_bulk_batch(jobs)`, `queued_run::<R, _>()` |
| `BatchAssertions` | the queue fake | `assert_export_queued::<R, _>(jobs)`, `queued_export::<R, _>()` |
| `DiscussionNotificationAssertions` | the notification fake | `assert_discussion_notified(&user)`, `assert_discussion_notified_where(&user, matches)`, `assert_not_notified(&user)`, `deliver_discussion_notification(&user)` |
| `DiscussionMailAssertions` | the mail fake | `assert_discussion_mailed(&user)`, `assert_discussion_not_mailed(&user)` |
| `DiscussionBroadcastAssertions` | the broadcast fake | `assert_discussion_broadcast::<R, U>(key)` |
| `CollaborationAssertions` | the broadcast fake | `assert_draft_synced::<R, U>(key, field)`, `assert_draft_not_synced::<R, U>(key, field)`, `assert_attachments_settled::<R, U>(key, field)` |
| `ActivityLogAssertions` | a `TestPanel` | `assert_activity_logged::<R>(key, matches)`, `assert_activity_not_logged::<R>(key)` |

Guide: [Test events, notifications and realtime](events-and-notifications.md).

## Account helpers

| Helper | Does |
|---|---|
| `request.with_multi_factor_challenge_passed(&user)` | Seeds the session as the multi-factor challenge leaves it |
| `app_authentication_code(&user)` | The code the user's authenticator app shows at `laravel::now()` |
| `mail.email_authentication_code(&user)` | The last code the challenge mailed to the user |
| `request.with_password_confirmed(&user)` | Seeds the session as the confirm page leaves it |
| `request.impersonated_by(&admin)` | Seeds the session as an impersonation's link leaves it |
| `response.impersonation_url()`, `assert_impersonated_by(&admin)`, `assert_not_impersonating()` | Read and check an impersonation |
| `mail.email_change_verification_url(email)`, `mail.email_change_revert_url(&user)` | The links an email change mails |
| `request.submitted_from(page)` | Sends the request as an Inertia form from `page`, so errors redirect back |

Guide: [Test account flows](accounts.md).

## AI clients, the API and the assistant

| Helper | Does |
|---|---|
| `app.halogen().access_token(&user)` | Creates a personal access token with `scopes`, `only::<R>()` and `expires_in`, and returns its plain text |
| `app.halogen().mcp(&user).scopes(..)` | A client over the panel's MCP server, with `tool`, `tools`, `accept` and `decline` |
| `app.halogen().api(&user).scopes(..)` | A client over the panel's HTTP API, with `get`, `patch` and `action` |
| `fake_assistant()` | Scripts the assistant's provider with no network |

Guide: [Test the MCP server, the API and the assistant](ai-and-api.md).

## The prelude

`use halogen::testing::prelude::*;` brings the traits that give the framework's types their Halogen methods, and the types and functions above:

| Trait | Extends | With |
|---|---|---|
| `InteractsWithHalogen` | `Application` | `app.halogen()` |
| `AssertsHalogenPages` | `TestResponse` | `assert_halogen()` |
| `SubmitsHalogenForms` | `TestRequest` | `submitted_from(page)` |
| `PassesMultiFactorChallenges` | `TestRequest` | `with_multi_factor_challenge_passed(&user)` |
| `ConfirmsPasswords` | `TestRequest` | `with_password_confirmed(&user)` |
| `ImpersonatesUsers` | `TestRequest` | `impersonated_by(&admin)` |
| `AssertsImpersonation` | `TestResponse` | `impersonation_url()`, `assert_impersonated_by`, `assert_not_impersonating` |
| `EmailAuthenticationCodes`, `EmailChangeLinks` | the mail fake | The codes and links the account flows mail |
| `AssertsGlobalSearch` | `TestResponse` | `assert_global_search()` |
| `RunsImportWorkflows` | `Application` | `run_import_workflow::<R>(user, import)` |

With them come the types `TestPanel`, `TestRelationManager`, `TestFormState`, `TestFormAction`, `FormStateResponse`, `AssertableHalogenPage`, `FormData`, `ExportChoice`, `ImportMapping`, `ImportOutcome`, `SavedViewChoice`, `MessageInput`, `StoreFixtures`, `ActivityEvent`, `SortDirection` and `Outcome`, the assertion traits of the table above, and every check function but `assert_renderer_conforms`. The rest of `halogen::testing` is `IntoInput`, the values `FormData::set` takes; `WidgetData`, which types `widget_data` by a widget's content; and `TableOf` and `Of`, which tie a `TestPanel` to the model whose table its query string names.

## See also

- Guide: [Set up tests](set-up.md)
- Concept: [Testing](index.md)
- Laravel for Rust: [Testing](https://laravel.com/rust/docs/0.x/testing.md)
