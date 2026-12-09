# S4: typed write path (2026-12-02)

- **Task:** P0/T0.2
- **Question:** how can code generated for `#[halogen::resource]` create and update a model from validated form input, so that model hooks and events still run, without `#[doc(hidden)]` APIs?
- **Tested against:** laravel-rust 0.1.2 and 0.1.3, rustc 1.100.1, PostgreSQL. `laravel-rust-database` and `laravel-rust-model-macros` have identical sources in 0.1.2 and 0.1.3. The `0.x` branch was not tested.
- **Result:** GO. Options 2 and 3 together work, using only public API. **U1 is not required.**

## Decision

For each `XField::make(Model::field)` in `fn form()`, `#[halogen::resource]` generates one statement in a create and one in an update. The statement calls the setter that `#[model]` generates for that field. It finds the setter's name from the last segment of the path:

```rust
if let Some(value) = take(&mut form, Post::title) {
    create = create.title(value); // Post::create() -> PostCreate, a public generated setter
}
```

- **The setters run hooks and events.** `Post::create()` and `post.update()` are instance writes. Their setters take `impl FillValue<T>` and `impl UpdateValue<T>`. Awaiting them runs `creating`/`updating` and dispatches `Created`/`Updated` (models.md, "Which writes run hooks and events").
- **The column fixes the type.** `take` is a small generic function in the generated code: `fn take<M, T: FormValue>(form: &mut FormInput, column: Column<M, T>) -> Option<T::Input>`. Passing it `Post::title` makes the compiler infer `T = String`, so the macro never has to write a type.
- **`FormValue` maps a column type to the type its JSON input decodes into.** It lives in the `halogen` crate. For example, `PasswordHash` decodes as `Password`, which the setter hashes, and `Option<T>` decodes `null` as `None`. A password longer than `laravel::hash::MAX_PASSWORD_BYTES` (72) doesn't decode, so it is a field error. Otherwise `hash::make` would fail with a 422 that names no field. The macro-generated call site checks that the decoded input satisfies `FillValue<T>`.
- **The runtime picks the fields, the macro does the typing.** `FormInput::new(input, writable)` keeps only the fields that the built `Form<M>` lets this operation write: visible on this page, and not disabled. Every other key is dropped, including `id`, `slug`, and fields the form doesn't have. This is the same whitelist that a fill struct gives.
- **A value that doesn't decode is a field error, not a 500.** `FormInput` gathers `InvalidInput` errors and fails before the write. Laravel turns that into the usual redirect back with the error bag, or a 422 for JSON.
- **A missing field is left alone and `null` clears the column,** like `Sometimes<T>`. On update the column keeps its value. On create the column gets its database default, or the value a `creating` hook sets. A non-nullable column with neither must be required before the write, or the INSERT fails with a 500 (limitation 9).

Everything the generated code names is public. That includes `Model::create()`, `model.update()`, the per-column setters, `laravel::model::Column` and `Column::name`, and `laravel::validation::InvalidInput`. Nothing from `CreateBuilder`, `UpdateBuilder`, `Assignments`, `Fill::__fill`, `Column::get` or other `__` items is used.

## The options

| # | Option | Verdict | Evidence |
|---|---|---|---|
| 1 | The macro generates a `#[laravel::input(fills = Model)]` struct from the `form()` fields | **Refuted** | A struct field needs a written type, and Rust can't name the type of the constant `Post::title`: there is no `typeof`, and `_` isn't allowed in item signatures. Making the struct generic so that inference fills in the types fails: `#[derive(Fill)] struct PostForm<A, B>` → ``error: `Fill` requires a struct without generic parameters`` (model-macros `fill.rs:7`, reproduced during the spike). A helper trait on `Column<M, T>` gives an associated type, but only once you already have the column's type, so it doesn't help a struct definition. The only way out is for users to repeat each type (`TextInput::<String>::make`), which defeats the point. |
| 2 | Typed public assignments | **Partly. Instance writes work, query writes don't** | `Post::create()` → `PostCreate` and `post.update()` → `PostUpdate<'_>` have a public setter per column (model-macros `model.rs:329-343`, `1139-1290`). They run hooks and events (tests 1 and 2). `Post::query().update()` → `PostMassUpdate` also has typed setters but runs **no** hooks and **no** events (test 7). No generic `set(Column, value)` is public: `CreateBuilder::set` exists but `CreateBuilder` is `#[doc(hidden)]`. |
| 3 | Closures that capture `Column<M, T>`, decode JSON into `T`, and write through a public typed API | **Proven, combined with 2** | The capture is the generic `take(&mut form, Post::title)`: `T` comes from the column, and `FormValue` decodes. The write is option 2's setter. The macro can emit this inline, as `write` in `crates/halogen-macros/src/resource.rs` now does, or as one closure per field keyed by column name. The two are the same thing at compile time. |
| 4 | Upstream U1: public `create().set(Column, value)` | **Not required** | Option 2's setters already take the column's value type, and the macro always knows the field name. U1 wouldn't even let the `halogen` crate write models itself, because `halogen` can't name `Column` or `FillValue` (next section). The PR text is drafted below in case it becomes useful anyway. |

## Where the code lives

`halogen` must build without laravel-rust's `database` feature, because `database` without a driver doesn't compile. So `halogen` can name neither `laravel::model::Column` nor `FillValue`. The split that compiles is:

| `halogen` crate (no database) | Macro output in the host crate |
|---|---|
| `FormValue` impls for core types: `String`, `bool`, integers, floats, `Timestamp`, `Option<T>`, and `PasswordHash` → `Password` | `fn take<M, T: FormValue>(.., Column<M, T>)`: names `Column`, and infers `T` |
| `FormInput`: whitelist, decoding, `InvalidInput` | `Model::create()` / `record.update()` and one setter call per field |
| The `writable` field list computed from the built `Form<M>` | `impl Resource<U>` calling the two |

To keep two resources in one module from clashing over `take`, the macro can put its helpers inside the generated `impl` or inside a `const _: () = { .. };` block.

**Note for P1, which binds builders to `Column<M, T>`.** `TextInput::make(Post::title)` lives in `halogen`, so its signature can't mention `Column` either. A bridge trait does compile: `halogen` defines `trait ModelColumn<M> { type Value; fn name(&self) -> &'static str; }`, and the host implements `impl<T: 'static> ModelColumn<Post> for Column<Post, T>`. The orphan rule allows that impl because `Post` is local to the host. `TextInput::make<M, C: ModelColumn<M, Value = String>>(column: C)` then rejects `Post::published` with ``type mismatch resolving `<Column<Post, bool> as ModelColumn<Post>>::Value == String` ``, as shown during the spike. The impl can exist only once per model, so `#[halogen::resource]` can't emit it when two resources share a model. P1 settled it with one `halogen::columns!(Post)` line per model (`crates/halogen/src/model_column.rs`). The write path above doesn't need the bridge.

## Minimal compiling example

The spike's code below is kept as the record of what was proven. It used a standalone workspace with two crates: one standing in for `crates/halogen`, with laravel-rust's default features and no `database`, and a Laravel for Rust host app holding the hand-expanded output of `#[halogen::resource]`. R5 removed that workspace, because the macro supersedes it: `write` and the generated `take` in [`crates/halogen-macros/src/resource.rs`](../../crates/halogen-macros/src/resource.rs) emit this write path, and [`crates/halogen/src/form/input.rs`](../../crates/halogen/src/form/input.rs) holds `FormValue` and `FormInput`. The spike wrote constructors as `make`, which D7 later renamed to `new`.

### `halogen` side

```rust
use laravel::hash::{MAX_PASSWORD_BYTES, Password, PasswordHash};
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// A column type that a form field can write, and how its JSON input decodes.
pub trait FormValue: Send + 'static {
    type Input: Send + 'static;

    /// `None` when the value isn't a valid input.
    fn decode(value: Value) -> Option<Self::Input>;
}

fn deserialize<T: DeserializeOwned>(value: Value) -> Option<T> {
    serde_json::from_value(value).ok()
}

macro_rules! decodes_as_itself {
    ($($ty:ty),* $(,)?) => {
        $(impl FormValue for $ty {
            type Input = $ty;

            fn decode(value: Value) -> Option<$ty> {
                deserialize(value)
            }
        })*
    };
}

decodes_as_itself!(String, bool, i16, i32, i64, f32, f64, Timestamp);

/// `PasswordHash` has no `Deserialize`, so a missing impl fails to compile rather than storing
/// plaintext. `Password` deserializes from a string, and the column's setter hashes it. A
/// password bcrypt can't hash is a field error here, because the setter's 422 names no field.
impl FormValue for PasswordHash {
    type Input = Password;

    fn decode(value: Value) -> Option<Password> {
        deserialize::<Password>(value).filter(|password| password.as_str().len() <= MAX_PASSWORD_BYTES)
    }
}

impl<T: FormValue> FormValue for Option<T> {
    type Input = Option<T::Input>;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Null => Some(None),
            value => T::decode(value).map(Some),
        }
    }
}

#[derive(Debug)]
pub struct FormInput {
    values: Map<String, Value>,
    errors: InvalidInput,
}

impl FormInput {
    /// Keeps only the fields that the built form lets this operation write.
    pub fn new(mut values: Map<String, Value>, writable: &[&str]) -> Self {
        values.retain(|field, _| writable.contains(&field.as_str()));
        Self { values, errors: InvalidInput::new() }
    }

    /// `None` when the field wasn't sent, or when it doesn't decode, which records a field error.
    pub fn take<T: FormValue>(&mut self, field: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(field)?);
        if input.is_none() {
            self.errors.add(field, format!("The {field} field is invalid."));
        }
        input
    }

    pub fn finish(self) -> laravel::Result<()> {
        if self.errors.is_empty() { Ok(()) } else { Err(self.errors.into()) }
    }
}
```

### Model with hooks (host)

`slug` is never a form field. The hooks keep it in sync with the title, as the demo's `Post` still does (`examples/demo/src/models/post.rs`):

```rust
use laravel::model::{Changes, Draft, Hooks, model};
use laravel::str::Str; // `.slug()`
use laravel::time::Timestamp;

#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub body: Option<String>,
    #[default]
    pub published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(slug) = post.get(Post::title).map(|title| title.slug()) {
            post.set(Post::slug, slug);
        }
        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Post::title) {
            self.slug = self.title.slug();
        }
        Ok(())
    }
}
```

### Generated code (host)

This is the output for `form.components([TextInput::make(Post::title), Textarea::make(Post::body), Toggle::make(Post::published), DateTimePicker::make(Post::published_at)])`:

```rust
use halogen::{FormInput, FormValue};
use laravel::model::Column;
use serde_json::{Map, Value};

use crate::models::Post;

fn take<M, T: FormValue>(form: &mut FormInput, column: Column<M, T>) -> Option<T::Input> {
    form.take::<T>(column.name())
}

impl PostResource {
    pub async fn store(input: Map<String, Value>, writable: &[&str]) -> laravel::Result<Post> {
        let mut form = FormInput::new(input, writable);
        let mut create = Post::create();
        if let Some(value) = take(&mut form, Post::title) {
            create = create.title(value);
        }
        if let Some(value) = take(&mut form, Post::body) {
            create = create.body(value);
        }
        if let Some(value) = take(&mut form, Post::published) {
            create = create.published(value);
        }
        if let Some(value) = take(&mut form, Post::published_at) {
            create = create.published_at(value);
        }
        form.finish()?;

        create.await // `creating` hook, then `Created`
    }

    pub async fn update(post: &mut Post, input: Map<String, Value>, writable: &[&str]) -> laravel::Result<()> {
        let mut form = FormInput::new(input, writable);
        let mut update = post.update();
        if let Some(value) = take(&mut form, Post::title) {
            update = update.title(value);
        }
        if let Some(value) = take(&mut form, Post::body) {
            update = update.body(value);
        }
        if let Some(value) = take(&mut form, Post::published) {
            update = update.published(value);
        }
        if let Some(value) = take(&mut form, Post::published_at) {
            update = update.published_at(value);
        }
        form.finish()?;

        update.await // `updating` hook, then `Updated`
    }
}
```

A `UserResource` with `TextInput::make(User::password)` generates `create.password(value)` with `value: Password`, and the setter stores the bcrypt hash.

### Tests

The spike's `cargo test --workspace`: **12 passed**, on both 0.1.2 and 0.1.3. `cargo clippy --workspace --all-targets -- -D warnings` was clean, and the stand-in crate built alone, without `database`.

Tests 1 and 2 are the evidence that the generated write keeps hooks and events:

```rust
use app::admin::PostResource;
use app::models::Post;
use laravel::event;
use laravel::model::{Created, Updated};
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

const POST_FIELDS: &[&str] = &["title", "body", "published", "published_at"];

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!("input is a JSON object"),
    }
}

async fn post(title: &str) -> laravel::Result<Post> {
    PostResource::store(input(json!({ "title": title, "body": "Body" })), POST_FIELDS).await
}

#[laravel::test]
async fn store_runs_the_creating_hook_and_dispatches_created(app: Application) -> laravel::Result<()> {
    let events = event::fake();

    let post = PostResource::store(
        input(json!({
            "title": "Hello World",
            "body": "First",
            "published": true,
            "published_at": "2026-12-02T10:00:00Z",
        })),
        POST_FIELDS,
    )
    .await?;

    assert_eq!(post.slug, "hello-world");
    assert!(post.published);
    assert!(post.published_at.is_some());
    events.assert_dispatched_where::<Created<Post>>(|event| event.model.id == post.id);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "slug": "hello-world", "body": "First" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn update_runs_the_updating_hook_and_dispatches_updated(_app: Application) -> laravel::Result<()> {
    let mut post = post("Old Title").await?;
    let events = event::fake();

    PostResource::update(&mut post, input(json!({ "title": "New Title" })), POST_FIELDS).await?;

    assert_eq!(post.slug, "new-title");
    assert_eq!(post.body.as_deref(), Some("Body"));
    events.assert_dispatched_where::<Updated<Post>>(|event| event.changes.has(Post::title));
    let fresh = Post::find_or_fail(post.id).await?;
    assert_eq!((fresh.title.as_str(), fresh.slug.as_str()), ("New Title", "new-title"));

    Ok(())
}
```

| # | Test | Shows |
|---|---|---|
| 1 | `store_runs_the_creating_hook_and_dispatches_created` | The `creating` hook sets `slug = "hello-world"`, `event::fake()` records `Created<Post>` for the new id, the row is in the database, and an RFC 3339 `published_at` decodes |
| 2 | `update_runs_the_updating_hook_and_dispatches_updated` | The `updating` hook rewrites the slug, and `Updated<Post>` is dispatched with `changes.has(Post::title)`. `body` isn't sent and keeps its value |
| 3 | `a_missing_field_is_untouched_and_null_clears_a_nullable_column` | `{"body": null}` clears `body` and leaves `title` alone |
| 4 | `a_value_of_the_wrong_type_is_a_field_error_and_writes_nothing` | `{"title": null, "published": "yes"}` returns `InvalidInput` `{title: [..], published: [..]}`. No event, no row |
| 5 | `only_writable_form_fields_are_written` | `id`, `slug` and the non-writable `published` are ignored |
| 6 | `a_password_is_hashed_through_the_typed_setter` | The stored hash isn't the plaintext, and `hash::check` passes |
| 7 | `a_query_update_skips_hooks_and_events` | For contrast, `Post::query().filter(..).update().title(..)` leaves the slug stale and dispatches nothing |
| 8 | `a_missing_required_column_fails_at_the_insert_not_as_a_field_error` | The gap in limitation 9: `{"body": ..}` without `title` fails at the INSERT with a 500, not `InvalidInput`. No row |
| 9–12 | Unit tests of the stand-in crate | The whitelist, `null` only for nullable columns, a password over 72 bytes is a field error, and the accepted timestamp formats |

## How it fits P1 and P2

- **Order in `store`/`update` (P2):**
  1. The policy check.
  2. Runtime `Rules` validation of the raw `Map` (T2.2), whose errors take precedence.
  3. `FormInput` decoding.
  4. The typed write.
  5. Serializing the model to JSON for the response.
  Decoding errors only show up when the rules let a wrongly typed value through, so they use a generic message.
- **P2 acceptance must include a missing required field on create:** a form that omits a non-nullable column without a default, or hides it on create, gets a field error on that column and writes no row (limitation 9).
- **What the macro parses:** every call of the shape `<Path>::make(<Model>::<ident>)` (and later `relationship(..)`) anywhere in the body of `form()`, including inside layout components such as `Section::make(..).schema([..])`. `<Model>` must be the resource's `model =`. A column given any other way, such as a variable, a helper function or a loop, has no setter the macro can name. Make that a compile error saying "write the column as `Post::field`", or treat the field as read-only.
- **`writable` comes from the built form at runtime:** visible for this operation (`hidden_on`), and not `disabled`. The macro can't tell either from the syntax. The generated code only maps names to setters.
- **Generic code over `M: Model` can't write.** `Model::Create` is public, but its setters are inherent methods and there is no trait to call them through. So the writes have to be generated per model, which is why they belong in the macro.

## Limitations

1. **Columns as literal paths.** See "What the macro parses". `#[column("x")]` renames are fine: the setter and the `Post::field` constant both use the field name, and the JSON key is `Column::name()`.
2. **`FormValue` coverage.** The spike covers `String`, `bool`, integers, floats, `Timestamp`, `PasswordHash` and `Option` of these. `Decimal`, `Encrypted<T>`, `#[derive(Enum)]` types, newtypes, JSON columns and `Vec<u8>` need impls (P3 and P6). For a type local to the app, the host writes `impl halogen::FormValue for Status`, which the orphan rule allows, or a derive provides it. A missing impl is a compile error at the field, not a runtime failure.
3. **Timestamps need an offset.** `Timestamp` decodes `2026-12-02T10:00:00Z` and `+07:00`, but not `2026-12-02T10:00` (what `<input type="datetime-local">` sends) or `2026-12-02 10:00:00`. Either the `DateTimePicker` renderer sends RFC 3339, or Halogen's `FormValue for Timestamp` decodes local times in the app's timezone. `decode` is the hook for that.
4. **Nullable password columns don't compile.** laravel-rust has `FillValue<Option<PasswordHash>> for Password`, but not for `Option<Password>`, so `Option<PasswordHash>` falls through to the generic `Option<T>` impl and the setter call fails to compile. Password fields should be "write when filled": treat a blank or `null` value as missing, which is also what "leave blank to keep the current password" needs. That belongs to the password field (P3).
5. **Relations and embeds.** `Select::relationship(Post::user)` must write the foreign-key column (`Post::user_id`, `i64`) through its setter. `#[embed]` multi-column values have no `Column<M, T>` constant, so v0.1 doesn't support them.
6. **Error messages from decoding are generic** ("The title field is invalid."). Labels and translations come from the rules layer (T2.2).
7. **Unchanged updates are no-ops.** When no value changes, laravel-rust skips the query, the hook and `Updated`. That is the framework's behaviour, not a bug.
8. **Mass actions.** Bulk actions (P8) must load each record and call `record.update()` to keep hooks and events. `query().update()` skips both (test 7).
9. **A missing non-nullable column fails at the INSERT.** On create, `FormInput` drops a missing key and no setter is called. For a column that is not `Option`, has no database default and no `creating` hook sets it, such as `Post::title`, the INSERT then fails with a NOT NULL violation: a 500, not a field error (test 8). This happens when the field has no `.required()`, or is hidden on create. Owner: T2.2. The Rules layer must make every such column required on create. P2 may add a backstop in which `FormInput` reports a missing non-`Option` column as a field error before the write, since `FormValue` can tell `Option<T>` apart. Halogen can't see database defaults, though, so the Rules layer stays the primary owner.

## U1: not required

Halogen doesn't need U1 for v0.1: the generated per-field setters cover it. Drop U1 from the upstream track or mark it "won't do". If it is ever wanted, for example so that a closure table can be built generically from a `Column<M, T>` without the macro naming a setter, this is the PR text:

> **Make `Model::create()` and `model.update()` settable by column**
>
> Generated `PostCreate`/`PostUpdate` builders expose one setter per field, which is ideal for hand-written code but hard to target from code that receives a `Column<M, T>`, such as admin panels or importers. `CreateBuilder::set` already does this but is `#[doc(hidden)]`.
>
> This PR adds `pub fn set<T>(self, column: Column<Self::Model, T>, value: impl FillValue<T>) -> Self` to the generated create, update and mass-update builders. It delegates to the existing internal `set`, so hooks, events, hashing and encryption behave exactly as with the named setters. There are no new types and no behaviour changes. Tests cover the `creating`/`updating` hooks and the `Created`/`Updated` events through `set`, and a `PasswordHash` column hashed through `set`.

## Where it lives now

The workspace that reproduced these results was removed in R5. Its evidence lives on in the code that replaced it:

- `#[halogen::resource]` generates the write path in [`crates/halogen-macros/src/resource.rs`](../../crates/halogen-macros/src/resource.rs): `take`, `create_record`, `update_record` and `write`.
- `FormValue` and `FormInput` are in [`crates/halogen/src/form/input.rs`](../../crates/halogen/src/form/input.rs), with the unit tests of tests 9–12. `FormInput::new` is private now: `FormInput::validate` validates the form's rules and builds the `FormInput` in one step.
- The demo's feature tests cover tests 1–6 through the panel's routes: `posts_are_created_through_the_model_hooks_and_events` and `posts_are_updated_through_the_model_hooks_under_policy` in `examples/demo/tests/admin.rs`, among others.
- Limitation 9 is closed: the panel checks at boot that a create can't leave out a column the model requires (`crates/halogen/src/form/rules.rs`).
