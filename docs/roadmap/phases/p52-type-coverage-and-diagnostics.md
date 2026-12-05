# P52: Type coverage, diagnostics and API ergonomics

- **Status:** in progress
- **Effort:** about 10 d (estimate)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 5, DX-01, DX-02, DX-11–DX-28)

- **Milestone:** M5
- **Depends on:** P2, P22, P10 (trybuild fixtures)
- **Priority:** must-v1
- **Goal:** keep the type-safety promise everywhere a newcomer touches. Today the generator's own output doesn't compile on the current skeleton (`u64` keys), a misspelled hook or a string rule key silently drops a scope or an ownership rule, and a single mistake can produce 17 errors that name macro internals.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T52.1 | **Every laravel-rust column type (DX-01, DX-02).** `FormValue`, `TextInputValue`, `Numeric`, `Summable` and the filter and sort decoders for `i8`, `u8`, `u16`, `u32`, `u64` and `usize`, with values past 2^53 sent as strings (D1); `laravel::numeric::Decimal` with exact string transport, `money()` and Decimal sums and averages in `Stat` and `Trend`; `Uuid` and `Ulid` keys in relationship selects and filters; `civil::DateTime` in pickers; `IpAddr` in `TextInput::ip()`. CI builds the current `laravel/rust` skeleton, with its `u64` user, against Halogen. Demo: none in the domain (its keys are `i64`); crate tests and the skeleton build cover it, and the coverage map lists Decimal as "Not placed" unless the magazine sells in a currency with cents. | `crates/halogen/src/form/input.rs`, `crates/halogen/src/model_column.rs`, `crates/halogen/src/widgets/aggregate.rs`, `crates/halogen/src/table/filters/**`, `.github/workflows/tests.yml` (the skeleton job) | done: Decimal averages are `f64`, as laravel-rust's `avg` reads them, until U44 |
| T52.2 | **A typed resource API (DX-12–DX-17).** The macro rejects a function whose name is close to a hook ("did you mean `rules`?"), or hooks move to a trait with default methods so a typo is an unknown method; `Rules::<Post>::new().field(Post::user_id, [Rule::one_of([user.id])])`, typed by the column's value, with a boot failure on a rule for a column the form lacks; `Select::relationship(Post::user, User::name)` through `HasRelation`, the foreign key and its type taken from the relation, replacing the foreign-key form (D36); `record_title_attribute = Post::title`; the boot fails on a required column with no field, default or `fill_on_create` (from `Model::META` once U3 lands, from the macro's own column list until then); builders that a deployment configures take `impl Into<Cow<'static, str>>`. Demo: the post's author rule and select; the brand name from `APP_NAME`. | `crates/halogen-macros/src/{args,resource}.rs`, `crates/halogen/src/form/{rules,fields/relation}.rs`, `crates/halogen/src/{panel,navigation,branding,plugin}.rs`, `crates/halogen/tests/ui/**` | blocked: `Select::relationship` through the relation waits for U42 (D38's first case: the select keeps its foreign-key column, typed and checked at boot); the rest is done |
| T52.3 | **Diagnostics (DX-18–DX-23).** A rejected impl still emits the struct and its items with the error, so imports resolve and bodies keep type checking; generated setters guarded or spanned so a column typo gives one error; one assertion at the `model =` span with `on_unimplemented` naming `halogen::columns!`; a Halogen trait bound on the four policy abilities with its own `on_unimplemented`; per-element checks so a component of another model points at that element; tuple lists raised to 32 elements (or a variadic macro), with "call `.columns(..)` again" in the diagnostic. Each has a trybuild fixture with its expected message. Demo: none (trybuild). | `crates/halogen-macros/src/**`, `crates/halogen/src/form/mod.rs` (`tuples!`), `crates/halogen/tests/ui/**` | done |
| T52.4 | **Ergonomics (DX-11, DX-24–DX-28).** A documented `halogen::macro_support` module (not `doc(hidden)`) for what the macros need, out of the crate root and the 1.0 API surface; `ActionResult::success(..)`, `danger(..)`, `.redirect(..)` and `none()`; one registration style for resources, pages, dashboards and plugins and one generic action-list type per place; with `APP_DEBUG`, a failed write's message and location in the toast or a dev overlay; `#[derive(HasColor, HasIcon, HasDescription)]` that badges, icon columns, entries, ToggleButtons and Radio pick up; default-on cargo features for XLSX, custom components and generators. Demo: Post stage with one enum for labels, colors and icons; Publish returns `ActionResult::success(..)`. | `crates/halogen/src/{lib,options}.rs`, `crates/halogen/src/action/mod.rs`, `crates/halogen/src/panel.rs`, `crates/halogen-macros/src/options.rs`, `crates/halogen/Cargo.toml` | done |

**Design notes**
- **Breaking changes are free now:** nothing is published (D36), so the string forms (`Rules::field("..")`, the foreign-key `Select::relationship`, `record_title_attribute = ".."`) go rather than gaining typed twins.
- **The skeleton is the reference newcomer:** its `u64` user id broke the generator's output and the guide (DX-01, DX-03), so CI builds it on every change.
- **T52.4, as built:**
  - `halogen::macro_support` re-exports what generated code names (`BoxFuture`, `RecordPage`, `HasKey`, `Trace`, the bulk and input helpers, `Inspection`, ..) from crate-private modules, so the crate root and the builder modules hold only what an application names.
  - Resources, pages, dashboards and plugins register by type (`.resource::<PostResource>()`, `.plugin::<Redirects>()`); a plugin implements `Default` and takes its settings from its config section. A relation manager's lists are `HeaderActions<Self>` and `RecordActions<Self>`, typed by the manager as `Actions<Self>` is.
  - `ActionResult` keeps its fields private: `success`, `danger`, `notify` and `none` build it, and `.redirect(url)` adds the page. On a schema page's `submit`, `none()` keeps the "Saved." toast.
  - The `APP_DEBUG` detail is on the toast of a save's server error, from `laravel::Error::location()`; no dev overlay.
  - `HasColor`, `HasIcon` and `HasDescription` give `Stage::colors()`, `icons()` and `descriptions()` lists, which the existing `colors(..)`, `icons(..)` and `descriptions(..)` builders take: without specialization, a builder can't read the traits of an enum that may not implement them.
  - The `xlsx`, `custom-components` and `generators` features gate `rust_xlsxwriter`, `ts-rs` and `syn`; CI runs clippy on the crate with `--no-default-features`.

**Acceptance**
- `make:halogen-resource --generate` output compiles and its tests pass on the current skeleton with a `u64` user (CI).
- `fn rule(..)` in a resource fails to compile with a suggestion (trybuild).
- `Rules::field(Post::usr_id, ..)` fails to compile, and an author can't post as someone else (feature test).
- `Select::relationship(Post::title, User::name)` fails to compile (trybuild).
- A resource without a field for a required column fails at boot, naming it.
- A column typo produces one error (trybuild with the expected stderr).
