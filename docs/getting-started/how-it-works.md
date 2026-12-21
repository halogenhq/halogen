---
title: How a panel works
description: Follow an order from its URL to the Edit form, then through authorization, validation, storage and events.
type: explanation
related:
  - panels
  - resources/definition
  - resources/lifecycle-hooks
  - users-and-access/authorization
  - shared/schema
---

A [panel](../panels/index.md) owns a URL prefix, an access rule, a renderer and a set of pages. Registering a [resource](../resources/definition.md) gives the team a way to work with records. The same order can appear in a table, an Edit form, a read-only [infolist](../infolists/index.md) and a dashboard total.

Shop declares those views on the server. That keeps model queries and access decisions together. The browser can then handle interactions such as switching tabs or showing a conditional field without knowing how to query orders.

## A request [#request-lifecycle]

### Routes and the panel stack

Consider `GET /admin/orders/10263/edit`. The panel mounts its own routes through :rust[`routing().routes()`]:go[`app.Bare`]. Its middleware handles cookies, sessions, Inertia and CSRF protection. Running the host's entire web group here could give the same visit two Inertia asset versions.

Add common middleware with :rust[`Panel::middleware`]:go[`Panel.Middleware`]. Use :rust[`auth_middleware`]:go[`AuthMiddleware`] for work that needs an admitted user.

1. The panel sends a guest to login and remembers the intended page. It checks [panel access](../users-and-access/index.md#panel-access) for the signed-in user. A denial normally returns `403`.
2. Configured gates can require verification, a second factor or password confirmation.
3. A [tenant panel](../users-and-access/tenancy.md) configured with :rust[`tenant`]:go[`Tenant`] resolves the tenant before finding the order. A missing or inaccessible tenant returns `404`.
4. Shop looks up the order by number within the [resource scope](../users-and-access/authorization.md#reachable-records). Narrow that query with :rust[`query`]:go[`QueryFunc`]. A key outside the scope returns `404`. The policy checks :rust[`update`]:go[`Update`] on the reachable order.
5. The server supplies the allowed values, schema, actions and breadcrumbs. Shared props carry the navigation, branding and user. Resource navigation follows :rust[`view_any`]:go[`ViewAny`].

The first visit returns HTML containing the Inertia page. Later visits can return page JSON. A partial reload asks for named props, so refreshing a widget can skip the list query. Each request still checks access.

## Schema and renderers [#schema-and-renderers]

Shop's product editor needs a short SKU and a category chosen by name.

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/schema-and-renderers-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/schema-and-renderers/admin/products.go#getting-started/how-it-works/schema-and-renderers-1]{meta='title="admin/products.go"'}

### Schema and request values

The [schema](../shared/schema.md) describes the controls, labels and rules. Record props supply the selected key and SKU. The renderer can reuse a declaration through an Inertia `once` prop while displaying another record's values.

Both languages produce version `1` of the same contract. The panel checks compatibility with its renderer and plugins at boot. The embedded renderer draws `Halogen/Resources/Edit` from the page props. The contract distinguishes an absent prop from an explicit `null`. A partial response can leave a value alone by omitting it.

Register code for a [custom component](../extending/custom-components.md) with :rust[`asset_module`]:go[`AssetModules`] and a stylesheet with :rust[`theme`]:go[`Theme`]. Use [language catalogs](../panels/languages.md) to override labels. The panel ships English and Vietnamese.

## Compiler, boot and request checks [#type-safety]

:rust[Each typed column identifies its model and value type.]:go[The form receives a probe, a model value whose field pointers identify columns. The compiler can check the pointer's type.] Use text for the SKU, a numeric constraint for stock and a switch for the featured flag.

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/type-safety-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/type-safety/admin/products.go#getting-started/how-it-works/type-safety-1]{meta='title="admin/products.go"'}

:::rust
A toggle over the product name fails because the column holds a string.
:::

::include[../../rust/examples/shop/tests/compile_fail/getting_started/how_it_works/compiler_catches.rs#getting-started/how-it-works/type-safety-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

:::rust
```text
error[E0277]: a boolean component can't show a column of type `String`
```

The resource trait also catches a misspelled hook. Use `before_save`.
:::

::include[../../rust/examples/shop/tests/compile_fail/getting_started/how_it_works/compiler_catches_2.rs#getting-started/how-it-works/type-safety-5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

:::rust
```text
error[E0407]: method `before_safe` is not a member of trait `halogen::ResourceHooks`
```
:::

:::go
`form.NewToggle` requires a `*bool`, so `&p.Name` fails to compile. A text input can accept text or numbers. Applying `MinValue` to a name compiles, but registration rejects the combination. Use `MinLength` for text.
:::

### What the boot check catches

Two resources can compile separately and claim the same slug. The [boot check](../rust/reference/boot-errors.md) sees all registrations together. It checks names, required Create values, relationship targets and tenant ownership.:go[ `Register` resolves pointers against the probe using `db.Fields` and joins the errors. A pointer to a different product's field fails here.]

If Create could omit a required SKU, keep the field visible and enabled. Require it with :rust[`required_on(Operation::Create)`]:go[`RequiredOn(schema.OperationCreate)`], supply a default or fill a hidden field with :rust[`Hidden::fill_on_create`]:go[`FillOnCreateFunc`].

::include[../../rust/examples/shop/tests/panel_boots.rs#getting-started/how-it-works/type-safety-8]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/type-safety/tests/panel_test.go#getting-started/how-it-works/type-safety-8]{meta='title="tests/panel_test.go"'}

After migrations, run [the doctor](../rust/deployment/doctor.md) to check the database. Only a request supplies the viewer, current record and submitted values. Test access as each role, including a direct visit to a page the menu omits.

### What a list accepts

The table accepts declared filters, tabs, searches and sorts. :rust[`paginated`]:go[`Paginated`] sets the allowed sizes, normally 10, 25, 50 and 100. An unknown `per_page` falls back to the first size or :rust[`default_pagination_page_option`]:go[`DefaultPaginationPageOption`]. :rust[`max_selectable_records`]:go[`MaxSelectableRecords`] limits a selection to 1,000 records by default.

## A write [#writes]

Saving sends `PATCH /admin/orders/10263`. The server repeats the lookup and authorization. It evaluates field access and expressions, decodes participating values and checks validation rules and related keys. Invalid input returns field errors before persistence.

Use :rust[`visible_for`]:go[`VisibleFor`] to omit a protected field and its value. With :rust[`editable_for`]:go[`EditableFor`] a denied user can read the field but can't change it. Add resource validation with :rust[`rules`]:go[`RulesFunc`].:go[ Hooks can read extra inputs through `form.Extra`.]

An expired CSRF token sends an ordinary Inertia submission back to the form. An ended session returns `401` and the form waits for sign-in.

| Option | Rust | Go | Does |
|---|---|---|---|
| Prepare | `mutate_before_create`, `mutate_before_save` | `MutateBeforeCreate`, `MutateBeforeSave` | Adjusts submitted values. |
| Check | `before_create`, `before_save` | `BeforeCreate`, `BeforeSave` | Can stop the write. |
| Replace persistence | `create_record`, `save_record` | `CreateRecordFunc`, `SaveRecordFunc` | Supplies your own write. |
| Follow up | `after_create`, `after_save` | `AfterCreate`, `AfterSave` | Receives the saved record. |
| Delete check | `before_delete` | `BeforeDelete` | Can refuse deletion. |
| Replace deletion | `delete_record` | `DeleteRecordFunc` | Changes how the record is removed. |
| Form lock | `form_locked` | `FormLockedFunc` | Prevents editing when the record is locked. |
| Version counter | `version` | `Version` | Names the column that tracks edits. |
| Panel transactions | `database_transactions` | `DatabaseTransactions` | Wraps writes and hooks in a transaction. |
| Resource opt-out | `database_transactions = false` | `WithoutDatabaseTransactions` | Overrides the panel default. |

[Lifecycle hooks](../resources/lifecycle-hooks.md) run around the write. Related data can include links, repeater rows and a [related record](../forms/sections.md#edit-one-related-record) that must exist before the form's record can reference it.

### Transaction boundaries

Some operations require a transaction even with the opt-out. These include version checks, related repeater writes and [file uploads](../forms/file-upload.md#keep-or-remove-stored-files). A rollback removes stored copies and leaves temporary uploads available. If the commit outcome is unknown, Halogen keeps the files.

[Versioned saves](../resources/lifecycle-hooks.md#stale-saves) compare the submitted version with the locked record. A mismatch leaves the record intact and redirects with conflict data. Autosave makes the same check. Without a counter the version uses `updated_at` when available, then a hash of the edit fields. A bulk action can report different outcomes per record. With :rust[`atomic`]:go[`Atomic`], a handler failure rolls back the whole selection. A skip still affects only that record.

### Hooks and write events

This delete hook returns `409` unless the order is pending or processing. Keep the other required fields in your application's Create form.

::include[../../rust/examples/shop/docs/getting-started/src/how_it_works.rs#getting-started/how-it-works/writes-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/writes/admin/orders.go#getting-started/how-it-works/writes-1]{meta='title="admin/orders.go"'}

Listen for `RecordCreated`, `RecordUpdated` or `RecordDeleted` to react to [writes](../rust/reference/events.md#write-events). `ActionRan` and `BulkActionRan` report actions. On cancellation, use the event's primary key to find the order's lines and restore stock.

::include[../../rust/examples/shop/docs/getting-started/tests/samples/how_it_works.rs#getting-started/how-it-works/writes-2]{meta='title="src/listeners.rs"'}

::include[../../go/examples/shop/docs/getting-started/how-it-works/writes/listeners/restock_cancelled_order.go#getting-started/how-it-works/writes-2]{meta='title="listeners/restock_cancelled_order.go"'}

:rust[`#[listener(at_dispatch)]` runs]:go[Register the listener with `laravel.ListenAtDispatch` to run] inside the write's transaction. An error there can roll back both changes. Schedule external work such as email after commit. A later listener failure can't undo the saved order.
