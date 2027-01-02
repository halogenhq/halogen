---
name: writing-halogen-php-packages
description: Use when working on Halogen's PHP package in php/, from builders, model columns and boot checks to scoped reads, policies, tenants, writes, files, actions, relation managers, pages, widgets, record stores and wire types. Holds the class that each read and write must go through and where each part lives. Pair with halogen-components for builders or wire changes.
---

# Write Halogen's PHP package

Follow a host's declaration from its `PanelProvider` to the request that uses it. The boot check knows only what the declaration says. Each request asks for the tenant, the scope and the policy again.

Work in `php/`. Short paths below start at `php/src/`. [Layout](references/layout.md) says what each directory holds. The [PHP guide](../../../php/AGENTS.md) has the commands, the names and the rules for the whole package. Read Laravel's own docs and the source in `vendor/laravel/framework` for the version in `composer.lock`.

Each rule names the one class that does a job. Go through it from every page, program, job and command, since the checks are inside it.

## Records and lists

- **Start each read and each write of a record from `Resource::scopedQuery()`,** then ask the policy through `ResourceAccess`. A write asks again on the locked row, in its transaction.
- **Read a list through `ListTables` and `ListQuery`,** which leave out what the user doesn't see. A search, a sort, a filter or a tab over it would tell its values. Read a searched text through `ListSearch`. Run a host's query closure in a nested `where()`, and keep related records to the tenant with `TenantOwnership::scopeRelated()`.
- **Keep each read to the tenant.** `scopedQuery()` does, and reaches nothing where no tenant is known. Read a related model through its resource's too, as `RelatedRecords` does, and never through its own `newQuery()`. A write calls `TenantOwnership::check()` last in its transaction.
- **Find a record in the trash with `reachedQuery()`** only where an action or a filter says so. Every other read uses `scopedQuery()`, which leaves the trash out.
- **Write a record of a store through `StoredRecord`.** Its connection keeps what waits for a commit and refuses a query, so code that reads the model's table fails in place of finding nothing. A resource over a store starts from `scopedQuery()` too.
- **Feed a table that no model stores through `TableSource`.** `SourceResource` gives it the checks of a resource, with the page's abilities.

## Nested and related records

- **Reach a nested record through its parent.** `NestedResources::under()` finds the parent in its own scope and asks for `view`, and `Resource::under()` keeps the scope to it. `RecordWriter::hold()` asks again on the locked parent. A route of a nested resource goes through `BindParent`.
- **Reach a related record through its owner.** `BindRelationManager` finds the owner in its own scope and asks its policy first. A related record outside the relation is a 404. `RelationLinks` attaches and associates: it asks the policies of both sides, in one transaction over locked rows.
- **Read a choice through `FormChoices` and `RelatedRecords`.** The first refuses a field that the user can't choose in, and the second asks the related resource's `viewAny` and query. `RelatedRecords::rule()` checks each key that a write adds.
- **Read and write the records of a repeater, of a layout over one related record and of a join row through `RelatedItems`.** It scopes them to their own resource, asks its policy before each write and checks the tenant after it.

## Writes

- **Run a host's own write inside `RecordWriter`,** which asks the policy on the locked row before it, and counts the version and checks the tenant after it. Never call `saveRecord()`, `deleteRecord()` or a button's write from a controller.
- **Read the version that a write goes over through `RecordVersion::seen()`,** which refuses a request that names none. `RecordWriter` compares it on the locked row. `EntityTag` writes and reads the tag for the pages and the HTTP API.
- **Write a cell, a card's move or an order through `RecordWriter`,** with what `CellWrite` says of the column. The answers come from the locked row and the form's field, never from what the list showed.
- **Validate and authorize a write in `RecordSave`, in `OptionSave` for an option form, or in `ActionRequest` and `BulkActionRequest` for an action,** which the container resolves before the controller. A Precognition request ends there, so whatever writes or counts stays out of it.
- **Refuse a locked record's save through `authorizeSave()`,** which every write, upload and live field of a record asks. A relation manager's record is locked as its own resource locks it.

## Actions

- **Run an action through `ActionRunner`,** which asks for its visibility and its ability again on the locked row. Look one up through `ResourceActions`, which finds only what a page places. Mark a parameter that holds what a user typed as `#[SensitiveParameter]`, and keep it out of events.
- **Read an action's modal through `ActionForm`.** `RecordForm` checks its fields as it does a page's. A run tries the current password before its transaction, and the action never gets it.

## Forms

- **Declare a model's column through `Columns`.** A builder states the values that it takes in its `@param`, as `Column<Model, bool>`, and in `accepts()` for the boot check.
- **Clean a value in `Field::clean()`,** which runs before conditions, rules and `unique`. `hydrate()` and `dehydrate()` convert between the model's value and the wire's. The host's closures of `HasState` run around them, and read and return JSON's values.
- **Read a submitted form through `SubmittedForm`** in a rule that compares fields. A message may show another field's value only where the user sees that field.
- **Read a form's texts as they were typed.** `TakesText` trims them, and Laravel's `TrimStrings` skips the routes that take a form, which `HalogenServiceProvider` names. Otherwise `withoutTrim()` would do nothing.
- **Read a form's fields from `Form::$fields`,** which holds those inside its layouts. Each has its layouts' conditions and abilities already, so a check of a field needs no look at what holds it.
- **Give each reader a `ShownForm`** from `ResourceAccess::form()`. It leaves out a field or a layout that the user may not see.

## Pages, widgets and what a reader sees

- **Build a page's URL with `PanelResources::url()`,** which adds the tenant and opens a simple resource's modal.
- **Send only what the page declares.** `RecordValues` writes a record's values, and never what the model hides.
- **Read an infolist's values through `RecordEntries`,** on every surface that shows one. It leaves out what the reader may not see, with its label and its icon.
- **Treat a page as `PageResource` does.** A `FormPage` goes through the resource's forms, options, live fields and actions, with no record. A record's own page saves through `RecordWriter::submit()`, on the locked record.
- **Send a page's widgets through `WidgetProps`,** which leaves out the name and the data of one that the user may not see, on every reload. A widget reads records through `Context::scope()`, which keeps them to the tenant and the resource.
- **Read a dashboard's filters through `DashboardFilters`,** which checks them as a form's values and takes them from the URL's query alone.
- **Send each icon's drawing** with what names it, through `IconDrawings::in()`. The browser draws no other.
- **Flash an answer through Inertia or the validator.** `TabAnswers` keeps both for the tab that sent the write, while another tab's request saves the session.
- **Refuse with an exception.** `Failure` answers it with the error page, or with a toast on the page that sent the write.
- **Inject into a controller only what its route fixes.** Laravel keeps the controller on its route, so read a record from the request.
- **Take the page's zone from `Timezone::current()`,** and a message of Halogen's from `Catalog::current()`. The panel leaves the application's own locale as it was once the request ends.

## A user's own data

- **Reach a stored notification through `UserNotifications`,** which starts from the user's own.
- **Reach a discussion through `DiscussionAccess`,** which asks the record's policy, or the page's ability, on each request and in each job.
- **Join a collaborative document through `DocumentAccess`,** which admits whoever the Edit page would let write the field. A save never reads the draft: it checks what the form sent.

- **Ask `PanelGuard::isSession()` before a method of `SessionGuard`,** since a panel may name a guard of any driver. End a login with its `logOut()`, and let `AccountProblems` refuse a feature that needs the session guard.

## Files

- **Get a stored file's URL from `RecordFiles`,** on every page and in every answer. It signs a private file's only for a user who may view the record, and only for a path that the same answer shows. `FileLinks` checks nobody.
- **Take a file from a request as a token of `Uploads`,** which its user, panel, session and field bind, or as a path that the record holds in the field. `FileSaves` checks both, on the locked row.
- **Read what a file is from its content.** The browser's name and type are the sender's to choose. `FileController` shows only the types of `FileType` and downloads the rest, so an SVG or a page never runs in the panel's origin.
- **Delete a file after the commit,** through `FileSaves`, which keeps one that another record holds.

## Wire types

- **Write a wire type by hand** as a `final readonly class` that extends `WireObject`, with the definition's name and the wire's property names. `tests/Contract` compares each with its definition. Add one when code builds or reads it, since a definition needs none.
  - A property that may be absent takes `Absent`. An object whose keys are data is a `Map`.
  - `TAGS` holds the constants that every value writes, such as `component`. `SPREADS` names the properties whose own properties the wire holds in their place, such as a field's `fieldBase`.
  - A union of objects is an interface. A member that the contract describes in place is named after both, as `ExprAnd` is.

## Before you finish

- Add a boot check for a setting that a host can get wrong, in the area's class of problems, and let the message say how to fix it.
- Put behaviour that every language shares in `conformance/http`, and what is PHP's alone in The Forge or a fixture panel of `tests/Fixtures`. `testing-halogen` has the suites.
- When a guard changes, look for each surface that reaches the same data: the pages, the API, the AI tools, an export, a queued job and the assistant's screens.
