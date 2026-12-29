# Shop samples

Use the same store throughout the guide. The [tutorial](../../../docs/tutorial/catalog.md) builds its catalog, orders, shipping action and dashboard. The [example apps](../../../docs/getting-started/index.md#example-apps) show where to try the finished workflows. Use The Forge for framework feature tests.

## Choose a record

Start with the panel in `rust/examples/shop/src/admin/mod.rs`, `go/examples/shop/admin/panel.go` and `php/examples/shop/app/Providers/AdminPanelProvider.php`. Read the models, policies and seed before choosing values. The READMEs of [Rust Shop](../../../rust/examples/shop/README.md), [Go Shop](../../../go/examples/shop/README.md) and [PHP Shop](../../../php/examples/shop/README.md) describe their registrations and how to run them.

| Example | Use |
|---|---|
| Search, status, shipping and bulk actions | Orders 10001 through 10320. Each belongs to a customer. Edit lines through the order's items. |
| A form with a list of values, addresses or an import | Customers. Match an import by email. Customer tags are strings. |
| Editable stock, prices, photos or related records | Products. Product tags are records. The Stock alerts plugin stores the reorder point separately. |
| A parent picker or a modal | Categories form a two-level tree. Tags have a name and slug. |
| A policy denial | Olivia Martin is an admin. Sam Rivera is staff. Both can ship orders. Only Olivia can change the catalog. |
| A comparison over time | The dashboard shows revenue, orders, customers and order values. Check the date range and cancelled orders. |

Each seed gives you eight categories, eighteen products, sixty customers and 320 orders. Filter for records you create in tests or compare counts before and after. Avoid assertions that require an empty list.

Use an isolated declaration when a page needs a different form or policy. Add data only for a store task. Change shared migrations, factories and seeds together. Cover a registered resource in `conformance/http/smoke`. Put database examples that every Shop must answer alike in `conformance/http/samples`.

## Sample files

Keep real code in the application. Put reusable definitions in a module that other examples can import. Mark only what the reader writes, including necessary imports and trailing commas. In a chain on the panel, open the region after the line that picks the renderer, and after `accessFor('open-admin')` in PHP. Leave setup for the example outside its region.

A reader pastes what the page shows. Show the whole file with its imports for a page's first sample, and a whole method or statement after it. No sample names a class or a package that only the Shop has, such as `Docs\Tables` or `shop/docs`. Leave its import above the region, or give the class the name that it has in the reader's application. The docs add [a PHP sample's imports](#php). In Go, a file beside the sample may name the Shop's `MarkAsShipped` or `Panel` for it, as the reader's package does. Where that isn't enough, open a later sample's region below the imports, which goimports keeps in one block. The docs test checks this, and that a PHP class is in the file that the title names. Its `withoutImports` lists each first sample that has no imports, with the reason.

| Sample | Under `rust/examples/shop/` | Under `go/examples/shop/` | Under `php/examples/shop/` |
|---|---|---|---|
| Application | `src/`, `database/` or `tests/` | `admin/`, `bootstrap/`, `models/`, `database/` or the relevant package | `app/`, `database/` or `tests/` |
| Alternative declaration | `docs/<group>/src/<page>.rs` | `docs/<section>/<page>/<package>/` | `docs/<section>/<page>.php` for a field, a column, an entry, a widget or a list of actions, `docs/app/` for a class |
| Test shown on a page | `docs/<group>/tests/samples/<page>.rs` or an app test | A `_test.go` file alongside the example | `tests/Samples/` |
| Test of a sample the page leaves out | A test target in the owning crate | `tests/samples/` | `tests/DocsTest.php`, or a test of the section such as `tests/ActionSamplesTest.php` |
| Shared database cases | `tests/samples.rs` | `tests/samplecases/` | `tests/ConformanceTest.php` |
| Preview comparisons | `docs/previews/tests/` | `tests/scenes/` | `tests/SamplesTest.php`, `tests/ActionSamplesTest.php` and `tests/WidgetSamplesTest.php` |

### Rust

Read a neighbouring include to find the crate. For example, `forms/select` uses `forms-fields`, `forms/repeater` uses `forms-rich-fields` and `forms/sections` uses `layouts`. Resources and tables also span crates. Use snake case for module names. Declare library modules in `src/lib.rs` and test modules in `tests/samples/main.rs`. Split large targets at about 20 resource expansions to fit CI.

Use `crate::models` in the library and `app::models` in tests. Keep tests and declarations that Laravel discovers, such as jobs and listeners, in test targets unless they belong to the running store. Start from `src/testing.rs` for seeded tests. Use `app::testing::create_with(panel)` when a test needs its own panel.

Put rejected programs under `tests/compile_fail/` beside their `.stderr` files. Verify the intended diagnostic on the pinned toolchain. Review the output of `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail` before rerunning without the override. Upgrade examples can preserve release-specific code outside the build, as in `samples/upgrade/0-4.rs`.

### Go

Match the package name the reader uses. Give incompatible declarations separate directories and put setup in a neighbouring file. Use the seeded client from `tests/tests.go`. Check errors at the point where the compiler, registration or request reports them.

### PHP

A file of `docs/forms`, `docs/tables`, `docs/infolists` or `docs/actions` is a page's. It returns the form, the table, the infolist or the actions of each sample by its region's ID, and `SamplesTest` or `ActionSamplesTest` compares each with its scene. A sample that is a class goes under `docs/app`, in a namespace of its own, so that two pages may each have a `CustomerResource`. The file of a page returns such a resource's form or table too, as in `(new CustomerResource)->form($customer)`. A class that another sample imports goes in `docs/admin`, which autoloads as `App\Admin`. Laravel finds a model's table and policy by the class's short name. Add the class to `DocsTest` or to its section's test, which boots it and checks what the page says of it. `ServesPanel` serves it in Shop's panel.

Take a model, a table or a mail that only the samples need from `docs/models`, `docs/database` and `docs/mail`. Put the marker above the first `use`, since Pint sorts the imports below it.

`remarkPhpImports` in `scripts/docs-pages.mjs` gives each sample the `use` lines that it needs from its file, so never open a region above an import only to show it. A sample with a class or an import of its own is a whole file and gets every import. Any other gets the ones that its H2 section hasn't shown yet. A class of the namespace `Docs` takes the name that the reader has: the one in the `title` of the sample that shows the class. If no page shows it, put the class in a folder that autoloads as `App`, such as `docs/admin/Actions`, `docs/jobs` or `docs/services`.

## Regions

Put `//#region forms/select/grouping` and `//#endregion forms/select/grouping` on lines of their own around the sample in each Shop. Pint writes them as `// #region` in PHP. [Include the files](SKILL.md#samples) by this ID, which reads `<section>/<page>/<name>` with a descriptive kebab-case name. An ID keeps its name when its sample moves to another page, so it may name an older page.

A page of any section can include any region. Each Rust region needs a page that includes it, and the Go and PHP samples beside it take the same ID. An upgrade guide can give each language its own IDs. Remove a sample that no page includes, with its region, its scene and its mappings.

When an ID changes, update every marker, the includes, the scene's filename and both scene maps. Search the whole repository, including `packages/react/src/previews.test.tsx`.

## Live previews

A demo is a frozen scene, `conformance/previews/<region>.json`. Write its records and states by hand, from what the page describes, and the builders' part with [the command](../testing-halogen/references/samples-and-previews.md#change-a-scene). The [scene schema](../../../conformance/corpus/case.schema.json) and a neighbouring file show the shape.

1. Pair the ID with its builder in the Rust target's `scenes()` and in the Go map in `tests/scenes`. PHP Shop pairs them by the ID alone. The [preview tests](../testing-halogen/references/samples-and-previews.md#frozen-previews) list what each comparison covers.
2. Keep the sample to the field, column or widget in question, and give it a record that shows the effect. Match a select's value to its option, and a table's rows, groups and counts to its filters and sort.
3. Open what the reader needs to see. In a form scene, `open` names the field whose list opens. In any scene with `props`, `press` lists the accessible names of the buttons to press in order, such as `["Filters"]` or `["Open actions"]`. An action's scene opens its own modal.
4. Read the scene's diff against the contract before you commit it.
5. Look at the [preview frame](../halogen-frontend/references/preview-frame.md) in both themes, narrow and wide. Compare what it shows with the alt text.

## Checks

Run `npm run test:docs` from the root. Choose the focused check for the change and leave full suites to CI.

| From | Check |
|---|---|
| `rust/` | `cargo fmt --all --check` and `cargo test -p halogen-shop-docs-<group>` for the sample crate |
| `rust/` | `cargo test -p halogen-shop --test compile_fail` for compiler errors |
| `rust/` | `cargo test -p halogen-shop-docs-previews --test forms` for form scenes, substituting the owning target |
| `go/examples/shop/` | `gofmt -l .`, `go vet` and `go test` on the affected packages. Use `go test ./tests/scenes` for previews. |
| `php/examples/shop/` | `vendor/bin/pint --test`, `vendor/bin/phpstan analyse` and `vendor/bin/pest` |
| Repository root | `npm test --workspace @halogenhq/react -- previews` for the rendered scenes |
