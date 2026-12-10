# P2: `#[halogen::resource]` and builder validation

- **Milestone:** M1
- **Status:** done (2026-12-02)
- **Depends on:** P1, and the S4 decision
- **Effort:** 6–9 d
- **Branch:** `phase/P2`
- **Mode:** two lanes in parallel. The macro is the critical path.

## Goal

A resource is about 20 lines of Rust:

```rust
#[halogen::resource(model = Post, policy = PostPolicy)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Toggle::new(Post::published),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).searchable().sortable(),))
    }
}
```

## Wave 1

### T2.1 The macro (lane A): done

- **Owns:** `crates/halogen-macros/**`, `crates/halogen/src/resource.rs`, `crates/halogen/src/form/input.rs` (`FormValue`, `FormInput`), `crates/halogen/src/lib.rs` (re-export `halogen::resource`)
- **Do:** generate `impl Resource<U> for PostResource`, with `U` from D3, covering:
  - `slug` and labels: derived from the model name (`posts`, `post`, `Posts`), with attribute overrides;
  - `schema` from the builders;
  - `can_view_any` and `can_create`, mapped to the policy's `view_any` and `create`;
  - `index`: search, sort and filters whitelisted from the table builder;
  - `show`;
  - `store`, `update`, `destroy`: through the S4 write path (`roadmap/spike/s4-typed-writes.md`), which the macro generates in `crates/halogen-macros/src/resource.rs`:
    - `halogen` provides `FormValue` and `FormInput` (whitelist from the built `Form<M>`, decoding, `InvalidInput`);
    - the macro emits `take(&mut form, Model::field)` plus the model's generated setter for each field;
    - writes run hooks and events;
    - `update` and `delete` are policy-checked;
    - bulk writes go record by record.
  - key parsing through the route key's type (`RouteModel::Key`), which is `Model::Key` unless `#[model(route_key = "..")]` names another column.
- **Error messages:** cover missing `form` or `table`, a policy without the needed methods, and a model that isn't a `#[model]`, using `trybuild` tests.
- **Acceptance:**
  - `examples/demo` replaces the hand-written `UserResource` with the macro.
  - It adds a `Post` model, migration, factory, policy and `PostResource` (belongs to `User`).
  - The admin tests cover both resources.
- **Verify:** the P1 checks, plus `cargo test -p halogen-macros`.

### T2.2 Validation declared on builders (lane B): done

- **Owns:** `crates/halogen/src/form/rules.rs`, plus the rule modifiers in the field modules (`required`, `max_length`, `min_length`, `email`, `unique`, `regex`, `numeric` and friends)
- **Do:**
  - Each field contributes `laravel::validation::Rule`s for its column.
  - `unique()` ignores the current record on update.
  - The schema carries client hints (`required`, `maxLength`, `minLength`, `pattern`, `inputMode`) because `Rules` can't be serialized (upstream #369).
- **Acceptance:**
  - A non-nullable column without a default must be `required` on create, or it is a schema error at boot (S4 limitation 9).
  - Validation errors for a resource built only from builders redirect back with the error bag (Inertia) and return 422 for JSON.
  - The client hints show up in the schema.

## Integration checks

The P1 checks, plus an E2E run on the demo app covering CRUD for both `Users` and `Posts`.
