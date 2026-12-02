# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust) (crate `laravel-rust`), in the spirit of FilamentPHP: "Filament, but type-safe and a real SPA". Resources are declared in Rust with fluent builders. The builders produce a versioned JSON schema, sent as Inertia props, and a prebuilt React bundle embedded in the crate renders it.

## Layout

- `crates/halogen-schema`: the versioned serde types that make up the schema, and their TypeScript generation.
- `crates/halogen-macros`: `#[halogen::resource]` and other proc macros.
- `crates/halogen`:
  - `panel.rs`: `Panel<U>` builder and `ServiceProvider`
  - `resource.rs`: `Resource` trait, `TableQuery`, `BoxAbility`
  - `routes.rs`
  - `http/handlers/`, `http/middleware/`
  - `resources/views/app.html`
  - `dist/`: the generated bundle, committed
- `packages/react`: `@halogenhq/react`, the renderer.
  - `src/pages/`
  - `src/components/` (`ui/` is shadcn)
  - `src/layouts/`, `src/hooks/`, `src/types/`
  - Builds into `crates/halogen/dist`.
- `examples/demo`: the Laravel for Rust host app used for integration and E2E tests.
- `docs/roadmap/`: the roadmap. Each `phases/P*.md` file is a spec that agents implement.

## Commands

| Area | Command |
|---|---|
| Rust | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` |
| Frontend | `npm --prefix packages/react run types:check`, `npm --prefix packages/react run build` |
| Host integration | `cargo test` in `examples/demo` (Postgres at `DATABASE_URL`). Each test gets its own database through `refresh_database`. |

Rebuild and commit `crates/halogen/dist` whenever `packages/react` changes. CI fails when they drift apart.

## Framework rules

- Never guess Laravel for Rust APIs from Laravel PHP. Get the docs for the resolved version with `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` (`documentation.md` is the TOC). Source and rustdoc are under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-0.1.*/`.
- Latest reference repos are cloned in `.claude/references/` (gitignored): Filament 5.x, 6.x and `feat/inertia-pages`, laravel-rust-framework 0.x, the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin. Read and grep them before designing a feature. Refresh them with `git -C <dir> pull --depth 1`.
- Never rely on remembered facts about external tools. Before using a version, API or feature of any dependency or reference project (Filament, npm packages, crates), verify it from primary sources: registries, GitHub, and the official docs for the latest version.
- Never use `#[doc(hidden)]` or `__`-prefixed framework items.
- `laravel-rust` is a caret dependency (`0.1.2`). CI tests the minimum version, the latest release and the `0.x` branch.
- Panel routes go through `routing().routes()` with Halogen's own middleware stack, never `web()`. Nesting two Inertia middlewares causes 409 loops.
- The `halogen` crate must build without a database driver. Database code belongs in macro-generated code in the host crate. Driver-free `sqlx` types are allowed (for example `sqlx::types::Json`, which is laravel-rust's JSON column type), on the same `sqlx` version laravel-rust uses.
- Verified constraints are in `docs/spike/week0/`.

## Skills

Load the relevant skill from `.agents/skills/` before working in its area. Claude Code discovers them through `.claude/skills`, which is a symlink to that directory.

| Skill | Use for |
|---|---|
| `writing-laravel-rust-packages` | Package code in `crates/halogen`: provider, routes, middleware, Inertia, assets, auth, gotchas |
| `halogen-components` | Adding or changing fields, columns, filters, actions and resources end to end |
| `halogen-frontend` | `packages/react`: Inertia v3, shadcn on Base UI, TanStack Table v9, building `dist` |
| `testing-halogen` | Unit, trybuild, demo feature tests, E2E, and safety around the maintainer's dev app |
| `writing-laravel-rust-apps` | Laravel for Rust docs lookup (`scripts/docs-path.sh` downloads the docs for the resolved version) and application patterns, for `examples/demo` |
| `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend`, `queues-and-workflows`, `testing-laravel-rust-apps` | Framework topics, vendored from the Laravel for Rust skeleton (MIT). Only a header note and the docs location were changed. |

## Naming conventions (decided; do not invent alternatives)

`docs/roadmap/decisions.md` → **D6** is the full table, with the sources it was checked against. The essentials:

- **Rust:** Filament supplies the vocabulary, Rust and Laravel for Rust the form (D7). snake_case modules, fns and files. UpperCamelCase types named after Filament concepts (`Panel`, `Resource`, `TextInput`). Constructors are `new` (`TextInput::new(Post::title)`), never `make`. Use typed arguments, not Filament strings (`hidden_on(Operation::Edit)`). Builder modifiers are Filament method names in snake_case (`max_length`, `hidden_on`). Predicates start with `is_`, `has_`, `can_` or `should_`. Opt-outs start with `without_`. Boxed trait objects start with `Box`.
- **Laravel for Rust:** handler actions `index`, `show`, `create`, `store`, `edit`, `update`, `destroy` (auth: `show_login`, `login`, `logout`). Framework middleware names (`HandleInertiaRequests`, `Authenticate`, `RedirectIfAuthenticated`). Package commands `make:halogen-*` and `halogen:*`. Laravel resource URLs with kebab-case segments.
- **JSON:** Halogen's schema and props use camelCase with Filament property names (`modelLabel`, `recordTitleAttribute`, `recordRouteKeyName`, `canCreate`). Record attributes keep their column names. Framework JSON (the paginator) is left as is. The query string is snake_case: `search`, `sort=-col`, `filter[x]`, `page`, `per_page`.
- **Frontend:** Inertia components and page files are PascalCase (`Halogen/Resources/Index` → `pages/Resources/Index.tsx`). Components, layouts, hooks and lib files are kebab-case (`app-sidebar.tsx`, `use-flash-toast.ts`). Use named exports, except for pages and layouts. Types live in `types/*.ts`, with `types/global.d.ts` and the generated `types/schema.gen.ts`. Flash uses `inertia::flash("toast", { type, message })`.
- **Repo:** Markdown files are lowercase kebab-case, except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE` and `SKILL`. Branches are lowercase (`phase/p1-t1.2`). Commit subjects are imperative.

## Code style

- Idiomatic, lean Rust with `max_width = 120`. Comments are rare: write one only for a non-obvious *why*.
- No speculative abstractions. Keep files cohesive and ordered top-down.
- Tests are HTTP feature tests in the host app, plus unit tests for pure logic. Don't test the framework itself.

## Git rules for agents

- Work on the branch the task names (`phase/<p>-<task-id>`, lowercase). Never commit to `main`. Never push.
- Never modify `~/Workspaces/laravel-rust`, run servers from it, or use port 8000 or its `laravel` database: the maintainer uses them. Reading or copying it is fine. Run E2E servers on a free port such as 8001+.
- One logical change per commit, with an imperative subject line.
