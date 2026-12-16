# Halogen’s wire contract

Both Laravel editions use the [v1 definitions](v1) for the schemas, records and props they send to a renderer. The contract also covers requests outside page visits and events sent over broadcast channels. Derive the expected values in conformance cases from these definitions and the rules below.

## Load the definitions

Register each JSON Schema 2020-12 document offline under its filename. The documents have no `$id`. Resolve a `$ref` such as `./records.schema.json#/$defs/RecordKey` relative to the file that contains it. A description beside a `$ref` applies to that use of the definition.

| File | What it defines |
|---|---|
| [schema](v1/schema.schema.json) | Resources, pages, forms, infolists, tables, columns, filters, actions, widgets, components and expressions |
| [pages](v1/pages.schema.json) | Inertia pages, props for each page component, host pages and the `widget:{name}` and `relationManager:{relation}` props |
| [shared](v1/shared.schema.json) | Panel props that pages share |
| [records](v1/records.schema.json) | Record values, keys, versions and allowed actions |
| [paginator](v1/paginator.schema.json) | Length-aware, simple and cursor pagination for records and numbered pages for relationship options |
| [flash](v1/flash.schema.json) | Data a request flashes to the next page |
| [errors](v1/errors.schema.json) | Validation errors, Precognition headers and JSON errors |
| [query](v1/query.schema.json) | Table state in URLs, page props and saved views |
| [uploads](v1/uploads.schema.json) | Upload requests, tokens and file field values |
| [broadcast](v1/broadcast.schema.json) | Channels, events and their payloads |
| [catalog](v1/catalog.schema.json) | The message catalog |
| [icons](v1/icons.schema.json) | The Lucide version, built-in icon names and custom icons |

## Describe a value

Write schema keys and page props in camelCase. Records keep their model’s column names. Paginators keep Laravel’s snake_case keys. Integers range from `-9007199254740991` through `9007199254740991`. Send larger identifiers as strings where the definition permits them.

Name a schema flag after its setter in camelCase (D70). Both `open_url_in_new_tab()` and `OpenURLInNewTab()` give `openUrlInNewTab`. Drop the predicate prefixes `is`, `has` and `should`. Page props that report state keep predicates such as `canCreate`.

Omit a flag to keep the default. Use `withoutX` to turn off a default. For example, a repeater allows reordering unless it sends `"withoutReordering": true`. A table enables reordering with `"reorderable": true`.

For `firstDayOfWeek`, count from Sunday at 0 through Saturday at 6. Hour steps range from 1 to 23. Minute and second steps range from 1 to 59. Grid counts, numeric spans, `lineClamp` and one-time code lengths start at 1.

Close objects with `additionalProperties: false`. Where several schemas contribute properties, leave the parts open and close the result with `unevaluatedProperties: false`. Shared parts include `FieldBase`, `ColumnBase`, `FilterBase`, `TextFormat` and `SharedProps`.

A built-in component, column or filter is one branch of its union, `BuiltinComponent`, `BuiltinColumn` or `BuiltinFilter`, told apart by its `component`. Each union closes its branches, so a built-in carries only the props its definition names.

Allow extra data where the contract gives the host or Inertia control.

- `OpenComponent`, `OpenColumn` and `OpenFilter` accept registered plugin names and props. Built-in component and column names are reserved across custom fields, entries, layouts and columns, and built-in filter names across custom and plugin filters.
- The host defines the props of each custom field, entry, layout, column or filter in `<name>.schema.json`. Custom pages supply their own props.
- `ResourceRecord` carries model attributes. The host supplies stat values, option form records, block preview configuration and values in `renderHookProps`.
- Inertia can add properties alongside `component`, `props` and `url` on the page object.

### Distinguish omission from null

Use `required` to say whether a property must arrive. Its type says whether it can be `null`. For example, a guest’s `{"user":null}` satisfies the requirement to send `user`. Permit omission where a partial reload or a deferred prop can leave a value out. Allow `null` explicitly when the sender can clear it.

| JSON | Rust `Option<Option<T>>` | Go `schema.Nullable[T]` |
|---|---|---|
| Absent | `None` | Zero value with `omitzero` |
| Null | `Some(None)` | `schema.Null[T]()` |
| Value | `Some(Some(value))` | `schema.NewNullable(value)` |

In Rust, combine serde’s `default`, `skip_serializing_if = "Option::is_none"` and `with = "serde_with::rust::double_option"`.

Cover all three states of each such field in the [presence suite](../conformance/contract/v1). Start with a valid `document` and a `ref` to its definition. Each entry in `cases` sets one `field` to a `state` of `absent`, `null` or `value`. Include the `value` for that last state.

## Send an icon’s drawing

A value names an icon, and the prop that carries the value carries the icon’s drawing beside it. The drawings sit in a map by name, `IconNodes`, so a prop that names an icon fifty times holds its drawing once. A renderer draws a name from the maps it has read and needs no request of its own.

Name a property that holds an icon `icon`, or end its name in `Icon`, as in `modalIcon`. A map whose values are icons is `icons`. Backends and tests find the icons of a value by these names.

| Drawings | The icons they cover |
|---|---|
| The page’s `iconNodes` | Those of the page’s own props, such as `headerActions`, `actionStates` and `subNavigation` |
| `iconNodes` in `panel`, a navigation group, the user menu, the tenant menu, `resource`, a widget’s data, a page of notifications or a JSON answer | Those of the object that holds it |
| `recordIconNodes` beside `records` | Those that closures give a page of records, in its cells and its record actions |
| `iconNodes` beside the flashed `toasts` | Those of the toasts |

Each map belongs to the prop that loads with it. Inertia keeps a once prop across visits, loads a deferred prop after the page and merges a partial reload into it, so a map for the whole page could miss a drawing that one of these names later. Two props on a page may both carry the drawing of an icon that both name.

Omit the map or send an empty one when nothing in its scope names an icon. Leave out a custom icon, whose drawing the host’s asset module registers. A renderer loads Lucide’s own module for a name that no map covers, such as one that a host’s component names in the browser.

## Serve a locale’s messages

`panel.catalogUrl` names an ES module on the panel’s own path, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. Its default export is the `Catalog` of `panel.locale`: the English messages with the host’s overrides and the locale’s own on top. Sort the keys, so that every instance of a deploy writes the same content and gives it the same hash.

| Request | Answer |
|---|---|
| The hash of the current content as `id` | `200` with `public, max-age=31536000, immutable` |
| Another `id`, or none | `200` with the current content and `no-cache` |
| A locale without messages | `404` |

Send a weak `ETag` and `Vary: Accept-Encoding` with both `200` answers, and a `304` to a matching `If-None-Match`. Answer without a session, since the login page needs the module too. Link it in the document as the first `modulepreload`, with the request’s nonce. A renderer waits for it before it draws the page.

## Encode a table query

Write keys in snake_case and nest them with brackets. For a widget or relation manager, prefix the keys with the table name, as in `posts[search]` and `posts[filter][status]`. The examples show the keys before URL encoding.

| Key | How the table reads it |
|---|---|
| `search`, `search_columns[email]` | Search all searchable columns or one named column |
| `sort=-published_at,title` | Apply the first five sorts in order. A leading `-` sorts that column in descending order. |
| `group` | Group before sorting. Prefix the name with `-` to reverse the groups or send an empty value to clear the default. |
| `page`, `per_page`, `cursor` | Set the page number, page size or cursor |
| `total` | Reuse the record count on another page |
| `tab` | Open a list tab. The page’s `TableQuery` carries the open tab as its `tab`, apart from the filters, and a filter may take the name `tab`. |
| `filter[name]`, `filter[name][]`, `filter[name][key]` | Pass a single value, a list or named fields. Each filter accepts up to 1,000 values nested at most 16 levels deep. |
| `filter[]=` | Clear all filters. Omit the filter keys to use the defaults. |
| `filter[builder][i][constraint]` | Set `constraint`, `operator` and `value` under rule `i`. Use `filter[builder][or][g][i]` for group `g`. A builder accepts up to 100 rules nested at most five levels deep. |

## Derive wire IDs

Start with the declared name and leave out package and module paths. Go uses the name on the declaration. Rust uses the action or widget type, the resource model or the row type of a page table. For a page or cluster, strip the `Page` or `Cluster` suffix from the type name.

Split the name at every character outside letters and digits. Within each run, start a word before a capital that follows a lowercase letter or a digit. When a run of capitals precedes a lowercase letter, split before the last capital. Lowercase each word.

Both `HttpLog` and `HTTPLog` give `http log`. The words in `OAuthClient` give `o auth client`, and those in `Top10Post` give `top10 post`.

| Target | Rule | Result for `BlogPost` |
|---|---|---|
| Action ID, widget name, page or cluster slug | Join words with single dashes | `blog-post` |
| Page or cluster title, relation manager tab | Capitalize each word and join with spaces | `Blog Post` |
| Resource slug | Pluralize the last word of the ID | `blog-posts` |
| Model label | Join words with spaces | `blog post` |
| Plural model label | Pluralize the last word of the label | `blog posts` |
| Navigation label | Capitalize the words of the plural label | `Blog Posts` |

Follow the English rules of `pluralize` as ported by `pluralizer` 0.6. They give `people`, `categories` and `report2024s` and leave `sheep`, `media` and `staff` unchanged. In navigation labels, capitalize the first letter and each letter after a character other than a letter, digit or apostrophe.

Hosts can set IDs, slugs, widget names, titles and labels explicitly. For example, set the label to `HTTP log` to keep the capitals. An ID consists of words of lowercase ASCII letters and digits separated by single dashes. Supply an explicit ID if the derived one falls outside that grammar.

Reject invalid IDs and collisions in the same scope at boot. For duplicate panel slugs or resource action IDs, report both declarations.

A tab, wizard step, lazy section or relation group can take its key from its label. The same rule applies to URL, client and notification actions declared by label. Join the label’s words with dashes and keep non-ASCII letters. Changing the label changes the key. In the [naming vectors](../conformance/vectors/names.json), `Editor's notes` gives `editor-s-notes` and `Bài viết` gives `bài-viết`.

## Change a version

Resources and pages carry `"v": 1`, which the schema enforces with `const`. Schema versions are independent of product releases. If a sender violates the intended wire format, correct the sender. If a definition describes that format incorrectly, correct the definition.

Until P18 T18.6 freezes v1, apply a reviewed rename to the contract, both package copies, both backends, core, the renderer and the affected cases together. Freeze the [corpus](../conformance/corpus/v1) again in the same commit.

After the freeze, v1 can add optional properties, definitions, built-ins and values in open sets. Add corpus files with their checksums and parity declarations. Preserve existing files and hashes. Removing or renaming a property, requiring an optional key, narrowing a type or changing its meaning requires a major version. Copy `v1/` to `v2/`, set `v` to 2 and keep the renderer able to read the preceding version.

Each published package carries only its own directory. When you change `contract/v1`, refresh both embedded copies before generating the Go constants and TypeScript types. Run these commands from the repository root.

```sh
for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do
    rm -rf "$copy" && cp -R contract/v1 "$copy"
done
(cd go && go generate ./schema)
npm run contract:types --workspace @halogenhq/core
```

The `//go:generate go run gen_icons.go` directive in [scalars.go](../go/schema/scalars.go) runs [gen_icons.go](../go/schema/gen_icons.go). It reads the Go copy of `icons.schema.json` and writes one `schema.Icon` constant per Lucide name to [icons.go](../go/schema/icons.go). For example, `schema.IconEye` has the value `"eye"`.

Before the freeze, regenerate the checksums when you change the corpus.

```sh
(cd conformance/corpus/v1 && shasum -a 256 *.json > ../v1.sha256)
```

Commit both contract copies, `go/schema/icons.go` and `packages/core/src/contract.gen.ts` with the source change. In CI, `npm run copies:check` compares both copies with `contract/v1`. Core regenerates the types and compares them with the index. The `go-lint` job runs `go generate ./schema` in `go/` and fails if anything under `go/` changes.

## Verify the contract

```sh
(cd conformance/corpus/v1 && shasum -a 256 -c ../v1.sha256)
npm test --workspace @halogenhq/conformance
(cd rust && cargo test -p halogen-schema && cargo test -p halogen --test parity)
(cd go && go test ./schema/... ./halogentest/parity)
```

All three suites read the same corpus and presence cases offline. Ajv 2020 compiles the definitions in strict mode and checks that each built-in union reserves exactly its names. Rust validates with `jsonschema` and round-trips values through serde. Go validates with `santhosh-tekuri/jsonschema` and round-trips values through `encoding/json/v2`.

Parity tests compare each builder declaration with its corpus file. Every renderer draws those files. The shared [vectors](../conformance/vectors) also cover expressions, field state and the rounding of a decimal average.

Run the [HTTP cases](../conformance/http) against each edition’s Forge. Rust’s `halogen::testing` with `contract-checks` and Go’s `halogentest` validate the full pages, partial reloads, flash data, errors and JSON responses they read.
