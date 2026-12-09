# S5: Typed relations spike

- **Status:** done
- **Effort:** 0.5 d
- **Source:** `roadmap/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R2
- **Runs:** alongside R3 and R4, because it touches only `roadmap/spike/**`. It must finish before wave C, where P24 is the first relation-typed consumer.
- **Priority:** must-v1 (freeze-critical)
- **Goal:** decide D21 before P24, P9, P25, P28 and P32 ship their relationship APIs, so the roadmap never ships two forms.

| Task | Scope | Owns | Status |
|---|---|---|---|
| S5.1 | Name `laravel::model::Relation<M>` and `R::Related` in generic, driver-free Halogen code (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), using only public items: no `__relation` (`relation.rs:205`) and no `#[doc(hidden)]` item (AGENTS.md). Prototype three forms:<br>- `TextColumn::count(Post::comments)`;<br>- `RelationManager::new(User::posts)`;<br>- `SelectFilter::relationship(Post::user, User::name)`, where `User::name` must be a column of `R::Related`.<br>Look up the related resource by the related model, not by the foreign-key string. The foreign-key name isn't public, so the foreign-key form stays wherever a column is written (`Select::relationship`). Record the result in the write-up. | `roadmap/spike/s5-typed-relations.md` (new), `roadmap/spike/s5/**` (throwaway crate) | done |

**Acceptance**
- A trybuild pass case compiles each of the three forms against the demo models.
- A fail case, a title column on the wrong model, gives a spanned error.
- If the spike fails, the write-up says why, D21 is rewritten so the foreign-key form applies everywhere, and T24.1, T25.2, T32.2 and T33.2 are rewritten to it.
