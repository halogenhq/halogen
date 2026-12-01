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
- `examples/demo`: the Laravel for Rust host app used for integration and E2E tests (planned in P0).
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
- Never use `#[doc(hidden)]` or `__`-prefixed framework items.
- `laravel-rust` is a caret dependency (`0.1.2`). CI tests the minimum version, the latest release and the `0.x` branch.
- Panel routes go through `routing().routes()` with Halogen's own middleware stack, never `web()`. Nesting two Inertia middlewares causes 409 loops.
- The `halogen` crate must build without a database driver feature. Database code belongs in macro-generated code in the host crate.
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

| Area | Convention |
|---|---|
| Handler modules | Resource-oriented. Actions are named `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`. Auth handlers are `show_login`, `login`, `logout`. An operation that doesn't fit becomes a new resource module, not a custom verb. |
| Middleware | Framework names: `HandleInertiaRequests`, `Authenticate`, `RedirectIfAuthenticated`. File names are snake_case. |
| Rust API | Filament concepts with Rust casing: `Resource`, `Panel`, `TextInput::make(Post::title)`, `can_view_any`, `can_create`. Predicates start with `is_`, `has_`, `can_` or `should_`. Boxed trait objects get a `Box*` prefix (`BoxAbility`). Opt-outs use a `without_*` prefix (`without_login`). |
| Policies | Panel access is a required `#[policy]` method, for example `Panel::new(AdminPolicy::view_panel)`. |
| Schema JSON keys | camelCase, using Filament's names: `modelLabel`, `pluralModelLabel`, `navigationLabel`, `navigationIcon`, `recordTitleAttribute`, `toggleable`, `searchable`, `sortable`, `hiddenOn`, `visibleWhen`. |
| Query string | `search`, `sort=-column`, `filter[name]=value`, `page`, `per_page`. |
| Inertia pages | PascalCase under `Halogen/`, for example `Halogen/Resources/Index`, `Halogen/Auth/Login`, `Halogen/Error`. |
| React files | Pages are PascalCase (`pages/Resources/Index.tsx`). Components, layouts and hooks are kebab-case, as in shadcn and the Laravel React starter kit (`app-sidebar.tsx`, `app-layout.tsx`, `use-flash-toast.ts`). Prefer Inertia's `<Form>`. |
| Flash | `inertia::flash("toast", { type: "success" | "error", message })`. |

## Code style

- Idiomatic, lean Rust with `max_width = 120`. Comments are rare: write one only for a non-obvious *why*.
- No speculative abstractions. Keep files cohesive and ordered top-down.
- Tests are HTTP feature tests in the host app, plus unit tests for pure logic. Don't test the framework itself.

## Git rules for agents

- Work on the branch the task names (`phase/<P>/<task-id>`). Never commit to `main`. Never push.
- Never modify `~/Workspaces/laravel-rust`, run servers from it, or use port 8000 or its `laravel` database: the maintainer uses them. Reading or copying it is fine. Run E2E servers on a free port such as 8001+.
- One logical change per commit, with an imperative subject line.
