# Decisions

Each entry gives the context, the options, the choice and the reason. Supersede an entry with a new one; never edit a decision after the fact.

## D1: TypeScript generation (`ts-rs` or `specta`)

- **Status:** pending. P0/T0.3 evaluates both and records the choice here.

## D2: Component model

- **Status:** decided 2026-12-02
- **Context:** plugins and third-party fields must be able to add components without forking the schema crate.
- **Options:** a closed `enum Component`, or an open `{ component: string, ...props }` object.
- **Choice:** the open model. Built-in components are typed structs that convert into `Component { component, props }`. On the TypeScript side, built-ins form a discriminated union, plus an `UnknownComponent` fallback for plugins.
- **Reason:** extensibility is a core promise, "plugins must not break across majors".

## D3: User type in `#[halogen::resource]`

- **Status:** decided 2026-12-02
- **Choice:** `#[halogen::resource(model = Post, policy = PostPolicy, user = User)]`, where `user` defaults to `crate::models::User`.
- **Reason:** that default matches the Laravel for Rust skeleton, where the user model is `src/models/user.rs`, and an app with a different user type can still override it.

## D4: Frontend lint and format

- **Status:** decided 2026-12-02
- **Options:** Prettier with ESLint, or Oxc (`oxlint` and `oxfmt`, which the Laravel for Rust skeleton runs through `vp check`).
- **Choice:** Oxc. `packages/react` uses `oxlint` and `oxfmt` directly, with npm scripts `lint`, `format` and `check`. Generated shadcn files in `src/components/ui` are formatted too.
- **Reason:** it matches the framework's own tooling and is fast. `packages/react` uses stock Vite, so it calls the Oxc tools directly rather than through vite-plus.

## D5: v0.1.0 release date

- **Status:** decided 2026-12-02
- **Choice:** target **2027-01-12**, with 2027-01-05 as a stretch date. Scope is fixed to M1 (lean); cut from the bottom rather than slip.
