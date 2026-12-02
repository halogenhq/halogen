# P32: Repeater and Builder

- **Status:** todo
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R4, P27; T32.2 also depends on P22 and S5
- **Priority:** must-v1 (Repeater on a JSON column); should-v1 (has-many Repeater, Builder)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T32.1 | A struct-columns macro `halogen::columns!(Member)` for serde structs, so `Form<Member>` binds typed fields. `Repeater::new(Post::members).schema(\|item: Form<Member>\| ..)` on `Json<Vec<Member>>` with per-item validation on nested paths (`LR/docs/validation.md:1474-1560`), `min_items`/`max_items`, and `max_items_for_processing(500)` by default, returning 413 before deserializing (6.x: `F6/docs/14-upgrade-guide.md:155`). Add, delete, reorder, collapse and clone. | `crates/halogen/src/form/fields/repeater.rs`, `crates/halogen-macros/src/columns.rs`, `packages/react/src/components/fields/repeater.tsx` | todo |
| T32.2 | `Repeater::has_many(Post::comments)` with `Form<Comment>`, relation-typed (D21); if S5 fails, the form is `Repeater::has_many(Comment::post_id)`. Children are written in the P22 transaction, each against its own policy, with an optional `order_column`. Document when to choose a relation manager instead. | `crates/halogen/src/form/fields/repeater_relationship.rs`, `crates/halogen-macros/src/resource.rs` | todo |
| T32.3 | `Builder::new(Page::content).block("heading", \|b: Form<HeadingBlock>\| ..)` over `#[serde(tag = "type", content = "data")]` enums, sharing the repeater runtime. | `crates/halogen/src/form/fields/builder.rs`, `packages/react/src/components/fields/builder.tsx` | todo |

**Acceptance:** 501 items return 413; a per-item error highlights the right item; has-many children roll back together.
