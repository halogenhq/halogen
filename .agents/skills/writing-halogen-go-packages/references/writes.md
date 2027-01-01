# Validation, writes and actions

Paths start at `go/` unless they name another directory.

## Validate one submission

Carry what the caller wants to check with the submission. One request can produce a check, a section save, a whole form and a cell edit. Each must keep its own fields and rules even when they share a context. Follow `TestWritesOfOneRequestSeeNothingOfEachOther` in `writes_test.go`.

### From the request to the value

In `precognition.go`, `handlePrecognitiveRequests` reads `Precognition-Validate-Only` and removes it before Laravel tries to match field names. It puts the parsed check on the request context for the handler. `precognitionOf(r)` returns a `*validate.Precognition` or nil. Only the request handler should use that context to decide what this submission checks.

- For a resource page, `sentWrite` in `write.go` puts the check in `write.check` alongside the kind, JSON values and upload session. `atVersion` in `versions.go` adds the version that the save's `If-Match` names, and refuses one that names none. Send that value to `store` or `update`. Preserve numbers with `map[string]jsontext.Value`.
- For an action modal, `sentRun` in `run.go` fills `actionRun.check` alongside the bound action, modal values and upload session. `versionToRun` in `action_runs.go` reads the version of a run on one record. For a bulk run it reads the modal's `input` separately from the selection.
- For a schema page, pass the check to its form at the handler. Keep request handling for account flows at their own boundary too. Programs and jobs can supply values directly. A nil check means an ordinary save or run, even when the context carried a check for another submission.

Use `writeKind` for differences between writers. `writeForm` and `writeReplica` cover the whole input. On update, `writeSection`, `writeCell`, `writeProgram`, `writeUndo` and `writeImport` write only the fields supplied. `isFormless` accounts for an import or replica that had no extra form to fill. Keep these choices on the value. Avoid synthesizing a page request for a program.

### One validator for every form

Call `validate.Check(ctx, form)` in `internal/validate` for resource forms, action modals, dialog options, schema pages, join rows, registration, account pages and rich-content blocks. Build a `validate.Form` with the bound inputs, operation, values and stored data. Set `Asked` from the write or run. The validator and related checks must never look up a submission's Precognition state on the context.

1. Clean the submitted values. Apply create defaults and use stored values when evaluating an edit. Resolve abilities and expressions to determine what submits. A forged value for a hidden, disabled or unwritten field must stay out.
2. Bind the input to a scratch struct of wire types. Rules on a named field can read other fields, so the binder sees the whole input. Laravel validates a request body, so keep `requestOf` inside the validator. Use `validate.Query` for query parameters. Use the check to select rules and filter failures, including those on nested paths.
3. Validate the fields and their items, then check choices against server options. A partial edit can invalidate a choice the client left untouched. See `EveryChoice` in `writes.go`. The panel supplies `validate.WithChosen` and `validate.WithOffers` on the request context because those rules apply to all its writes.
4. Return errors by field with a 422. On success `validate.Checked` keeps the cleaned values in `Sent` and the typed input in `Wire`. `Validated` indexes fields whose rules ran. `Written` indexes fields to copy. Keep the distinction when adding a rule.

For a typed destination, call `Checked.Into` with a pointer to a value of the probe's type. It copies only `Written` fields, runs each applicable `Dehydrate` and leaves the other destination fields intact. Propagate its error. Resource writes use `r.take` to distribute those same fields between the record and extra input.

In `writes.go` pass `w.check` through `validate.Form.Asked` and `checkRelated`. A check finishes at step validation before file storage, write hooks or persistence. Answer through `precognitionResponse`. It expects the successful stop, `errPrecognitionValid`, and treats a normal write result as an error. A successful check returns 204 with `Precognition-Success`.

## Apply the write

Follow the order in `writes.go` when placing a hook or a replacement. Return a hook error immediately.

- **Create.** Validate and store files. Apply `FillOnCreateFunc`, `MutateBeforeCreate` and `BeforeCreate`. Fill ownership and relation keys, and write a belongs-to layout's record, whose key the record takes. Insert the record or call `CreateRecordFunc`. Write the other related values, call `AfterCreate` and dispatch the event.
- **Edit.** Check `FormLockedFunc`. Validate the input and related values, then store files. Call `MutateBeforeSave` and `BeforeSave`. Write a belongs-to layout's record, then update the record or call `SaveRecordFunc`. Write the other related values, and touch `updated_at` when one whose change moves it changed alone, before `AfterSave` and the event.

A value beside the columns is a related value: a belongs-to-many field's links, a repeater's join rows, a has-many repeater's items, a layout's record, a relation manager's join row and a plugin's value. `related_values.go` gives each the `relatedValue` interface, through which the write path loads, narrows the access, checks, writes before or after the row, versions it and reports its change. Add a kind there, never as a branch of `writes.go`.
- **Delete.** Read the files that the record holds with `recordFiles`. Call `BeforeDelete`, delete the record or call `DeleteRecordFunc`, then call `AfterDelete`, queue the files with `deleteAfterCommit` and dispatch the event.

A hook can change a stored column through `FormData.Set` only when a field writes that column. `FormWithExtra` adds a second probe through `Probe.WithExtra`. Fields marked `Extra` use their JSON names. Keep their values separate in `written` and expose them to hooks through `written.hooked` and `form.Extra`. Skip them when walking model columns.

For a version comparison or a form lock, follow `updateRecord` into the transaction. Read the scoped row again with `LockForUpdate`. Authorize that record and check the lock again. A version can come from the `Version` column, `updated_at` or a hash of edit attributes. A related value whose `hashed` says so, as a has-many repeater's items and a manager's join row, adds its rows to the edit page's version. Lock those rows with the parent. Return `*conflictError` for a stale save so each caller can choose its response.

Dispatch through `dispatchWrite`. Outside a transaction, a listener can fail after the database saved the record. Report that failure without losing the successful write. A relation manager uses its own form, rules, hooks and toasts. Check both paths when the same rule must apply on the related resource's own pages.

### Settle uploads

Use `uploadTarget` on the `uploads` route to locate the field in a resource form, page or modal. Authorize the target and apply the field's rules before issuing a token. Files wait in the user's directory under `halogen-tmp` for up to 24 hours. Pass the upload session through the write or run. Consume form tokens with `upload.StoreForm`.

An insert or save with file fields uses `db.Transaction` even when panel-wide transactions are off. Defer `stored.Settle(ctx, err)` in a closure that sees the final error. Call `stored.Hold(ctx)` when a write could start referring to the stored files. Follow the enclosing transaction until its outcome is known.

- On commit remove temporary uploads, replaced files and, through `record_files.go`, the files of a deleted record that no other row holds.
- On rollback remove the copies.
- Keep all files if the outcome is uncertain or an operation outside a transaction fails after `Hold`.

Use a private `FilesDisk`. Boot checks the configured upload, export and import disks. Reject a missing disk. A visibly public disk needs the host's explicit `AllowPublicFilesDisk`. The panel can't determine a remote bucket's policy.

## Prepare and run an action

A host implements `action.Record` with `Definition`, `Authorize` and `Handle`. Pass that value to `action.NewRecordAction` for each placement. The returned builder satisfies `action.Item` through its binding and lets that placement configure a trigger and modal. The host's implementation by itself lacks the binding.

### Modal input

The builder sets `bind.Action.NewInput` to a function returning a pointer to a fresh value of the modal input type. Keep validation in `pg.prepare`. Its `modalInput` helper calls the factory and, for a modal with fields, passes `run.check` to `validate.Check` as `Asked` with `schema.OperationCreate`. `Checked.Into` fills the pointer. Return the value to the run and apply `pg.withSelection`. A nil factory means there is no typed input.

Authorize the caller before answering a question about the modal. `pg.asked` handles live state at `{action URL}/form-state` and choices at `{action URL}/fields/{field}/options`. For Precognition it builds the run, calls `pg.prepare` and answers with `prepared`. Stop there. See `TestARunsModalValidatesAsTheRunAsks` in `run_test.go` for a check that differs from the request's.

Resolve a relationship select with its query and the related resource's scope and policy. Check submitted choices with `validate.Choices`. At boot `modalProblems` catches a relationship whose model lacks a resource.

### One execution path

Pages, programs, queued jobs and download links call `pg.run`. Put the target in `actionRun.on` before calling it. The run carries its input, versions, upload session and check together. Dispatch by the target so rules shared by callers live in one place.

| Call                                   | What it runs on                                                                                                                                                                          |
| -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pg.run(r, run.at(place))`             | No record. The `runPlace` identifies the resource, page or panel and supplies its scope. There is no record lock. Use a transaction in `Handle` if several writes must succeed together. |
| `pg.run(r, run.onRecord(key, record))` | One record. Read the current row again and compare the version under lock for `RequiresVersion`, and for a Delete that names one.                                                         |
| `pg.run(r, run.onKeys(keys))`          | A selection. A collection handler receives the records together. Otherwise `Atomic` selects one transaction for the batch and `runEach` handles records independently.                   |

Store the modal's files before running the handler and settle them with its outcome. Return the action result or per-record outcomes in `runAnswer`. The HTTP API's `unlinkEach` calls `runEach` directly so a refusal to detach or dissociate one record leaves the others eligible.

For an all-matching selection, start `matchingKeys` with the scoped list query. Allow for excluded keys and read one extra to detect overflow. Check `MaxSelectableRecords` and the queue's separate `maxQueuedRecords` limit. Use explicit keys for a store.

### Work that crosses a queue

Capture the panel, tenant, resource, parent or relation, user key, locale and time zone in `origin` in `origin.go`. A job, workflow or listener has to recover that context without the page request. `registeredPanel` finds the panel in the application's registry. `restoreRequest` recreates the request and `admitAgain` checks panel and tenant access. A user can lose either before execution.

Use `jobError` and `stepError` to end retries for missing records and denials. Exercise a change in access between dispatch and execution with the framework's fakes.
