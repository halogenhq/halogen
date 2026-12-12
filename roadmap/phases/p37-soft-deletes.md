# P37: Soft deletes and undo

- **Status:** in progress
- **Effort:** 4 d (+1 d for the v1 audit additions, +3 d for undoing updates, the maintainer's decision of 2026-12-04)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** P8, P22
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T37.1 | Opt-in `#[halogen::resource(soft_deletes = Post::deleted_at)]` on `Column<M, Option<Timestamp>>`. Destroy sets the column, and the generated `query` excludes trashed rows unless `TrashedFilter` says with or only. `RestoreAction`, `ForceDeleteAction` and their bulk forms, under `restore`/`force_delete` policies. File upstream ask U6 for model-level soft deletes (none found in `LR`). | `rust/halogen-macros/src/resource.rs`, `rust/halogen/src/table/filters/trashed_filter.rs`, `rust/halogen/src/actions/{restore,force_delete}.rs` | done: laravel-rust's `Blueprint::soft_deletes()` adds the column but its models have no soft deletes, and upstream closed the pull requests that added them (U6), so the macro sets and clears the column through the model's typed `update()` and filters it with `is_null`, all public API, as Halogen's own (D19, D38) |
| T37.2 | **Restore toasts and undo (NTF-03).** Delete and bulk delete on a soft-deleting resource flash a persistent, announced toast with a typed Restore action (P13 T13.6) under the `restore` policy; `ActionResult::undo::<A>()` makes it the documented pattern for host actions. T37.3 undoes updates (D40). Demo: the Comments queue: delete, then Restore from the toast. | `rust/halogen/src/action/{mod,result}.rs`, `rust/halogen/src/actions/restore.rs` | done |
| T37.3 | **Undo for updates (NTF-03, D40).** See the notes below. | `rust/halogen/src/action/undo.rs` (new), `rust/halogen/src/action/definition.rs`, `rust/halogen/src/http/handlers/undo.rs` (new), `rust/halogen/src/routes.rs`, `packages/core/src/undo.ts` (new), `packages/core/src/toast.ts`, `packages/react/src/lib/toast.ts` | done |
| T37.4 | **The trash in relationship reads.** A relationship's count, sum, average and existence columns, `RepeatableEntry::relationship` and a relationship select's options read the related model's table straight through laravel-rust's relations, so they count and list the related records in the trash. They should leave them out when the related model's resource soft-deletes them. Demo: the posts list's Comments count and the post View's Comments entries, which count a deleted comment until then. | `rust/halogen-macros/src/resource.rs`, `rust/halogen/src/table/column.rs`, `rust/halogen/src/entries/repeatable_entry.rs` | done |
| T37.5 | **Undo and Restore in a relation manager.** A manager's runs offer no Undo (`relation_managers.rs` passes `None` to `bulk_response`), and its built-in delete, which puts the related record in the trash, offers no Restore. Offer both through `action/undo.rs` under the related resource's full slug. Demo: a post's Comments relation manager and its Comments page, where a moderator approves or deletes a comment. | `rust/halogen/src/http/handlers/relation_managers.rs`, `rust/halogen/src/action/undo.rs` | done: a manager's bulk Undo and Restore have no place in The Forge, whose comments' manager offers row actions alone |
| T37.6 | **The trash in a relationship column's records.** `TextColumn::relationship` over a to-many relation loads the related records through laravel-rust's relation, which knows no trash, so its cell lists the related records in the trash, where T37.4's counts and entries leave them out. It should leave them out when the related model's resource soft-deletes them. Demo: none yet, since no list of The Forge shows the records of a soft-deleting resource's to-many relation; the coverage map's Not placed list takes it when it lands. | `rust/halogen-macros/src/resource/relations.rs` | done: a to-many relation's column loads its records through the relation's query without those in the trash; Not placed in the coverage map |

**T37.3 notes**
- **Opt-in:** `ActionDefinition::undoable()` on an action that updates records, alone or in bulk. The built-in delete actions are undoable on a soft-deleting resource (T37.2) and skip their confirmation modal there, as React-Admin's undoable delete does (`RA/docs/Edit.md:416`).
- **Optimistic:** an action declares what it writes, `optimistic(RowPatch)` with the same values on every record, and the rows that it runs on show it at once through an Inertia optimistic visit (D33), a bulk run's selected rows included, rolled back when the request fails. The browser can't know what a server action writes, so an action that declares nothing shows its outcome on the server's answer. The Undo applies on the server's answer: only the server holds the previous values.
- **The inverse patch** is built on the server from the run's write events (D25): per record, the previous values of the columns that changed, and the record's version after the write (D24). It is kept on the server, under an ID that the toast's Undo action carries, until the toast closes or it expires.
- **Undo:** `POST {panel}/{resource}/undo/{id}` authorizes `update` again for each record, then, in one transaction, writes each record's previous values where its version still matches. It leaves the others and reports them in its toast ("2 comments changed since and were kept"). The undo dispatches `RecordUpdated`, so P53's activity log records it, and P35's live region announces the result.
- **What it covers:** the write events record projected columns only, so `undoable()` states that the action changes nothing else; the docs say so.
- **Demo:** Comments: a bulk Approve undone from its toast; a moderator's undo after an editor changed one of the comments keeps the editor's change.

**Acceptance:** on the demo's comments, moderators delete, editors restore and admins force-delete, each under its policy; trashed comments are absent by default.

**Acceptance of the v1 audit additions**
- Restore from a delete toast brings the comment back, and a moderator without `restore` sees no Restore (E2E).
- Undoing a bulk Approve of ten comments restores their status, and a comment edited in between keeps the edit and is reported (feature test).
- Another user's undo ID, or an expired one, is a `404` and changes nothing (feature test).
- Approve, then Undo: the rows change at once and change back (E2E).
