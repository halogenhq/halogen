# R5: Clean-tree sweep

- **Milestone:** M2 (redo)
- **Status:** done
- **Depends on:** R1
- **Effort:** 1–2 d

A one-time sweep of the whole repository under D36. It deletes everything that is dead, unused, redundant, incorrect or superseded. The leftovers that R2–R4 replace are out of scope here, because they are still in use until those phases land and those phases delete them: `NumberInput`, `Password`, `Placeholder`, `BadgeColumn`, `BooleanColumn` and `DateColumn`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| R5.1 | **Rust.** Remove:<br>- unused or unreachable items (`pub` items nothing uses, helpers kept "for later");<br>- compatibility aliases, overlapping constructors and sugar that duplicates another public API;<br>- `#[allow(dead_code)]` and `#[allow(unused)]` escapes;<br>- crate dependencies and features no code uses;<br>- tests that assert removed or duplicate behaviour;<br>- stale macro paths. | `crates/**`, `examples/demo/**`, `Cargo.toml` files | done |
| R5.2 | **Frontend.** Remove:<br>- shadcn components, hooks, types, CSS and npm dependencies that nothing imports;<br>- duplicated helpers;<br>- dead branches for schema keys that no longer exist.<br>Rebuild `dist`. | `packages/react/**`, `crates/halogen/dist/**` | done |
| R5.3 | **Docs and skills.** Rewrite or remove every statement that no longer matches the code or the decisions. Remove scripts and files nothing references.<br>Remove the S4 spike workspace (`roadmap/spike/s4/`), which the resource macro now supersedes. Keep `roadmap/spike/s4-typed-writes.md` as the decision record, and rewrite its pointers to the workspace and the links from the P0–P2 specs so they point at the macro (`crates/halogen-macros/src/resource.rs`). | `README.md`, `docs/**` (except `roadmap/research` and `roadmap/decisions.md`), `crates/*/README.md`, `.agents/skills/**`, `examples/demo/README.md` | done |

## Acceptance

- `cargo clippy --workspace --all-targets -- -D warnings` passes with no `allow(dead_code)` or `allow(unused*)` left in Halogen's own code.
- Every dependency in each `Cargo.toml` and in `packages/react/package.json` is used. Verify by removing each one and rebuilding, or with `cargo machete` or `knip` run from a scratch install.
- `oxlint` reports no unused imports or exports in `packages/react`.
- The README and the getting-started guide examples compile against the current API, as doctests or a demo build.
- The full checks pass.
