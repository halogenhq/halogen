# P37: Soft deletes

- **Status:** todo
- **Effort:** 4 d (+1 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** P8, P22
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T37.1 | Opt-in `#[halogen::resource(soft_deletes = Post::deleted_at)]` on `Column<M, Option<Timestamp>>`. Destroy sets the column, and the generated `query` excludes trashed rows unless `TrashedFilter` says with or only. `RestoreAction`, `ForceDeleteAction` and their bulk forms, under `restore`/`force_delete` policies. File upstream ask U6 for model-level soft deletes (none found in `LR`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/filters/trashed_filter.rs`, `crates/halogen/src/actions/{restore,force_delete}.rs` | todo |
| T37.2 | **Restore toasts and undo (NTF-03).** Delete and bulk delete on a soft-deleting resource flash a persistent, announced toast with a typed Restore action (P13 T13.6) under the `restore` policy; `ActionResult::undo::<A>()` makes it the documented pattern for host actions. Undo for other bulk updates (inverse patches) is an open decision. Demo: the Comments queue: delete, then Restore from the toast. | `crates/halogen/src/action/{mod,result}.rs`, `crates/halogen/src/actions/restore.rs` | todo |

**Acceptance:** on the demo's comments, moderators delete, editors restore and admins force-delete, each under its policy; trashed comments are absent by default.

**Acceptance of the v1 audit additions**
- Restore from a delete toast brings the comment back, and a moderator without `restore` sees no Restore (E2E).
