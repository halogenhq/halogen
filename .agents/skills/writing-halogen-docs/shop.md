# Shop samples

Use the same store throughout the guide. The [tutorial](../../../docs/getting-started/tutorial.md) builds its catalog, orders, shipping action and dashboard. The [example apps](../../../docs/getting-started/index.md#example-apps) show where to try the finished workflows. Use The Forge for framework feature tests.

## Choose a record

Start with the panel in `rust/examples/shop/src/admin/mod.rs` and `go/examples/shop/admin/panel.go`. Read the models, policies and seed before choosing values. The [Rust Shop](../../../rust/examples/shop/README.md) and [Go Shop](../../../go/examples/shop/README.md) describe their registrations and how to run them.

| Example | Use |
|---|---|
| Search, status, shipping and bulk actions | Orders 10001 through 10320. Each belongs to a customer. Edit lines through the order's items. |
| A form with a list of values, addresses or an import | Customers. Match an import by email. Customer tags are strings. |
| Editable stock, prices, photos or related records | Products. Product tags are records. The Stock alerts plugin stores the reorder point separately. |
| A parent picker or a modal | Categories form a two-level tree. Tags have a name and slug. |
| A policy denial | Olivia Martin is an admin. Sam Rivera is staff. Both can ship orders. Only Olivia can change the catalog. |
| A comparison over time | The dashboard shows revenue, orders, customers and order values. Check the date range and cancelled orders. |

Each seed gives you eight categories, eighteen products, sixty customers and 320 orders. Filter for records you create in tests or compare counts before and after. Avoid assertions that require an empty list.

Use an isolated declaration when a page needs a different form or policy. Add data only for a store task. Change shared migrations, factories and seeds together. Cover a registered resource in `conformance/http/smoke`. Put database examples that both Shops must answer alike in `conformance/http/samples`.

## Sample files

Keep real code in the application. Put reusable definitions in a module that other examples can import. Mark only what the reader writes, including necessary imports and trailing commas. Leave setup for the example outside its region.

| Sample | Under `rust/examples/shop/` | Under `go/examples/shop/` |
|---|---|---|
| Application | `src/`, `database/` or `tests/` | `admin/`, `bootstrap/`, `models/`, `database/` or the relevant package |
| Alternative declaration | `docs/<group>/src/<page>.rs` | `docs/<section>/<page>/<package>/` |
| Test shown on a page | `docs/<group>/tests/samples/<page>.rs` or an app test | A `_test.go` file alongside the example |
| Test of a sample the page leaves out | A test target in the owning crate | `tests/samples/` |
| Shared database cases | `tests/samples.rs` | `tests/samplecases/` |
| Preview comparisons | `docs/previews/tests/` | `tests/scenes/` |

### Rust

Read a neighbouring include to find the crate. For example, `forms/select` uses `forms-fields`, `forms/repeater` uses `forms-rich-fields` and `forms/sections` uses `layouts`. Resources and tables also span crates. Use snake case for module names. Declare library modules in `src/lib.rs` and test modules in `tests/samples/main.rs`. Split large targets at about 20 resource expansions to fit CI.

Use `crate::models` in the library and `app::models` in tests. Keep tests and declarations that Laravel discovers, such as jobs and listeners, in test targets unless they belong to the running store. Start from `src/testing.rs` for seeded tests. Use `app::testing::create_with(panel)` when a test needs its own panel.

Put rejected programs under `tests/compile_fail/` beside their `.stderr` files. Verify the intended diagnostic on the pinned toolchain. Review the output of `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail` before rerunning without the override. Upgrade examples can preserve release-specific code outside the build, as in `samples/upgrade/0-4.rs`.

### Go

Match the package name the reader uses. Give incompatible declarations separate directories and put setup in a neighbouring file. Use the seeded client from `tests/tests.go`. Check errors at the point where the compiler, registration or request reports them.

## Regions

Put `//#region widgets/stats/2` and `//#endregion widgets/stats/2` on lines of their own around the sample in each Shop. [Include both files](SKILL.md#samples-and-previews) by this ID. Use `<section>/<page>/<name>` with a descriptive kebab-case name. Keep existing numbers stable and include `index` for a landing page.

Every Rust region needs an include of that file and ID. Go can use a subset of the Rust page's IDs. Numbered upgrade guides can give each language its own IDs. Remove unused markers and check the boundaries after formatting.

When an ID changes, update both markers, the includes, the scene filename, both scene maps and every consumer of that path. Search the whole repository, including `packages/react/src/previews.test.tsx`.

## Live previews

Write `conformance/previews/<region>.json` by hand from the contract and the intended state. The [scene schema](../../../conformance/corpus/case.schema.json) and a neighbouring example show the shape. The docs test allows previews in forms, layouts, tables, infolists, actions, widgets, resources and panels. Layout samples appear under Forms and notifications under Panels.

1. Pair the ID with its builder in the Rust target's `scenes()` and the corresponding Go map in `tests/scenes`. The [preview tests](../testing-halogen/references/samples-and-previews.md#frozen-previews) list what each comparison covers.
2. Supply the surrounding data. For a select, match the record value to its option label. For a table, match rows, groups and counts to the filters and sort. Open the intended modal for an action.
3. Check differences against the contract. Never copy a builder's output over a frozen scene. Inspect the [preview frame](../halogen-frontend/references/preview-frame.md) in both themes and at narrow and wide widths. Compare the visible labels and state with the alt text.

## Checks

Run `npm run test:docs` from the root. Choose the focused check for the change and leave full suites to CI.

| From | Check |
|---|---|
| `rust/` | `cargo fmt --all --check` and `cargo test -p halogen-shop-docs-<group>` for the sample crate |
| `rust/` | `cargo test -p halogen-shop --test compile_fail` for compiler errors |
| `rust/` | `cargo test -p halogen-shop-docs-previews --test forms` for form scenes, substituting the owning target |
| `go/examples/shop/` | `gofmt -l .`, `go vet` and `go test` on the affected packages. Use `go test ./tests/scenes` for previews. |
| Repository root | `npm test --workspace @halogenhq/react -- previews` for the rendered scenes |
