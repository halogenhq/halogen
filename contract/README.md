# Halogen’s wire contract

A backend sends the renderer a schema, records and page props. Both Laravel editions use the [same definitions](v1) for that exchange, for requests outside a page visit and for broadcasts. Use the contract and the rules below to derive expected values for conformance cases.

## Load the definitions

Register the JSON Schema 2020-12 documents offline by filename. They have no `$id`. Resolve each `$ref` relative to its file, including references such as `./records.schema.json#/$defs/RecordKey`. A description beside a reference applies at that use.

| File | Contents |
|---|---|
| [schema](v1/schema.schema.json) | Resources, pages, forms, infolists, tables, columns, filters, actions, widgets, components and expressions |
| [pages](v1/pages.schema.json) | Inertia pages, props per page component, host pages, `widget:{name}` and `relationManager:{relation}` |
| [shared](v1/shared.schema.json) | Panel props shared by pages |
| [records](v1/records.schema.json) | Values, keys, versions and allowed actions |
| [paginator](v1/paginator.schema.json) | Length-aware, simple and cursor pagination for records, numbered pages for relationship options |
| [flash](v1/flash.schema.json) | Data flashed to the next page |
| [errors](v1/errors.schema.json) | Validation, Precognition headers and JSON errors |
| [query](v1/query.schema.json) | URL, page and saved view representations of table state |
| [uploads](v1/uploads.schema.json) | Requests, tokens and file field values |
| [broadcast](v1/broadcast.schema.json) | Channels, events and payloads |
| [catalog](v1/catalog.schema.json) | Message catalog |
| [icons](v1/icons.schema.json) | Lucide version, built-in names and custom icons |

## Describe a value

Use camelCase for schema keys and props. Keep model column names on records and Laravel’s snake_case keys on paginators. Integers must fit from `-9007199254740991` to `9007199254740991`. Encode larger identifiers as strings where the definition allows strings.

A schema boolean takes its setter’s word in camelCase (D70). Write `openUrlInNewTab` for `open_url_in_new_tab()` or `OpenURLInNewTab()`. Write an opt-out as `withoutX` and omit the property for the default. For example, a repeater permits reordering unless it sends `"withoutReordering": true`. A table opts into ordering with `"reorderable": true`. Drop `is`, `has` and `should` prefixes. Page props that report state keep their predicates, including `canCreate`.

Count Sunday as 0 and Saturday as 6 for `firstDayOfWeek`. Hour steps take 1 through 23, minute and second steps 1 through 59. Grid counts, numeric spans, `lineClamp` and one-time code lengths start at 1.

Close an object with `additionalProperties: false`. When schemas contribute properties through composition, close the result with `unevaluatedProperties: false`. Leave parts such as `FieldBase`, `TextFormat` and `SharedProps` open for composition. Allow host data where the contract delegates it.

- `OpenComponent` and `OpenColumn` accept registered plugin names and props. Built-in component and column names are reserved across custom fields, entries, layouts and columns. Custom filters must avoid built-in filter names.
- A host describes the props of a custom field, entry, layout, column or filter in `<name>.schema.json`. Custom pages supply their own props too.
- `ResourceRecord` includes model attributes. Filters may carry extra props. Hosts provide stat values, option form records, block preview configuration and `renderHookProps` values.
- Inertia may extend the page object beside `component`, `props` and `url`.

### Distinguish omission from null

List a property in `required` whenever it must arrive, even if it can be null, as in `{"user":null}` for a guest. Permit omission for partial reloads and deferred props where applicable. Allow `null` explicitly in the type when a sender may clear the value.

| JSON | Rust `Option<Option<T>>` | Go `schema.Nullable[T]` |
|---|---|---|
| Absent | `None` | Zero value with `omitzero` |
| Null | `Some(None)` | `schema.Null[T]()` |
| Value | `Some(Some(value))` | `schema.NewNullable(value)` |

Use serde’s `default`, `skip_serializing_if = "Option::is_none"` and `with = "serde_with::rust::double_option"` together in Rust. For each three-state field, exercise all three cases in the [presence suite](../conformance/contract/v1). Give a valid `document` and its definition’s `ref`. Each entry of `cases` changes one `field` to the `state` named `absent`, `null` or `value`. Supply a `value` for the last state.

## Encode a table query

Use snake_case and brackets. These examples precede URL encoding. Prefix a widget or relation manager query with its table name, as in `posts[search]` and `posts[filter][status]`.

| Key | Effect |
|---|---|
| `search`, `search_columns[email]` | Search across searchable columns or within one |
| `sort=-published_at,title` | Apply up to five sorts in order, descending for a leading `-` |
| `group` | Group before sorting, reverse with `-` or clear the default with an empty value |
| `page`, `per_page`, `cursor` | Choose page, size and cursor |
| `total` | Reuse a count on another page |
| `tab` | Choose a list tab |
| `filter[name]`, `filter[name][]`, `filter[name][key]` | Supply a value, a list or named fields, up to 1,000 values and 16 levels per filter |
| `filter[]=` | Clear all filters. Omit filters to use defaults |
| `filter[builder][i][constraint]` | Give rule `i` its `constraint`, `operator` and `value`. Use `filter[builder][or][g][i]` for group `g`. Limit a builder to 100 rules and five levels |

## Derive wire IDs

Start with a declared name, excluding package and module paths. Rust takes the action or widget type, the page or cluster type without its `Page` or `Cluster` suffix, the resource model or the page table’s row type. Go takes the declaration’s name.

Split at each character outside letters and digits. Within a run, start a word before a capital following a lowercase letter or digit. Split a run of capitals before its last capital if a lowercase letter follows. Lowercase the words. `HttpLog` and `HTTPLog` both give `http log`, `OAuthClient` gives `o auth client` and `Top10Post` gives `top10 post`.

| Target | Rule | From `BlogPost` |
|---|---|---|
| Action ID, widget name, page or cluster slug | Join with single dashes | `blog-post` |
| Page or cluster title, relation manager tab | Capitalize each word and join with spaces | `Blog Post` |
| Resource slug | Pluralize the last word of the ID | `blog-posts` |
| Model label | Join with spaces | `blog post` |
| Plural model label | Pluralize the last word of the label | `blog posts` |
| Navigation label | Capitalize the plural label’s words | `Blog Posts` |

Use the English rules of `pluralize` as ported by `pluralizer` 0.6. Examples include `people`, `categories` and `report2024s`. Leave `sheep`, `media` and `staff` unchanged. For navigation, capitalize the first letter and letters after characters other than letters, digits and apostrophes.

Hosts can specify IDs, slugs, widget names, titles and labels. Declare `HTTP log` to retain the capitals. IDs consist of lowercase ASCII letters and digits in words separated by single dashes. Supply an explicit ID if derivation falls outside that grammar. Reject invalid IDs and collisions within a scope at boot. Report both declarations for duplicate panel slugs or resource action IDs.

For a tab, wizard step, lazy section, relation group or URL, client or notification action declared by label, join the label’s words with dashes. Those keys follow changes to the label and retain non-ASCII letters. `Editor's notes` gives `editor-s-notes` and `Bài viết` gives `bài-viết`. See the [naming vectors](../conformance/vectors/names.json).

## Change a version

Resources and pages carry `"v": 1`, enforced by `const`. Product releases and schema versions are independent. Until P18 T18.6 freezes v1, make a reviewed rename in the contract, both package copies, both backends, core, the renderer and the affected cases together. Re-freeze the [corpus](../conformance/corpus/v1) in that commit. Correct the sender if it violates the intended wire, and correct a definition if it describes the wire incorrectly.

After the freeze, extend v1 with optional properties, definitions, built-ins and values in open sets. Add corpus files with their checksums and parity declarations. Preserve existing files and hashes. Removing or renaming properties, making optional keys required, narrowing types or changing meanings requires a major version. Copy `v1/` to `v2/`, set `v` to 2 and keep renderer support for the preceding version.

Run these commands from the repository root. The checksum generation step applies to the pre-freeze corpus.

```sh
for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do
    rm -rf "$copy" && cp -R contract/v1 "$copy"
done
npm run contract:types --workspace @halogenhq/core
(cd conformance/corpus/v1 && shasum -a 256 *.json > ../v1.sha256)
```

Commit both copies and `packages/core/src/contract.gen.ts`. A published package carries only its directory. CI compares the embedded files with the source and core checks generated types against the index.

## Verify the contract

```sh
(cd conformance/corpus/v1 && shasum -a 256 -c ../v1.sha256)
npm test --workspace @halogenhq/conformance
(cd rust && cargo test -p halogen-schema && cargo test -p halogen --test parity)
(cd go && go test ./schema/... ./halogentest/parity)
```

Ajv 2020 compiles the definitions in strict mode and checks reserved names. Rust validates with `jsonschema` and round-trips through serde. Go validates with `santhosh-tekuri/jsonschema` and round-trips through `encoding/json/v2`. All three read the same cases offline. Parity tests compare each builder declaration with its corpus file. Every renderer draws those files.

The [vectors](../conformance/vectors) also cover expressions and field state. In each Forge, run the [HTTP cases](../conformance/http). Rust’s `halogen::testing` with `contract-checks` and Go’s `halogentest` validate the full pages, partial reloads, flash, errors and JSON responses they read.
