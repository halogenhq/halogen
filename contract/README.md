# Halogen's contract

A Halogen backend sends a page's schema, props and records to a renderer. The JSON Schema files in [v1](v1) define what both Laravel editions send and what a renderer can read. The same contract covers requests, responses and broadcasts outside a page visit.

## Find a definition

Each file uses JSON Schema 2020-12 and has no `$id`. Load the files offline under their file names. A reference such as `./records.schema.json#/$defs/RecordKey` resolves relative to the file that uses it. A description can sit beside its `$ref`.

| File in `v1/` | What it defines |
|---|---|
| [schema](v1/schema.schema.json) | Resources, pages, forms, infolists, tables, columns, filters, actions, widgets, components and expressions |
| [pages](v1/pages.schema.json) | The Inertia page object, props by page component, host pages and the keyed props `widget:{name}` and `relationManager:{relation}` |
| [shared](v1/shared.schema.json) | Props shared across a panel's pages |
| [records](v1/records.schema.json) | Record values, keys, versions and allowed actions |
| [paginator](v1/paginator.schema.json) | Laravel's length-aware, simple and cursor paginators for records, and numbered pages of relationship options |
| [flash](v1/flash.schema.json) | Data a request flashes for the next page |
| [errors](v1/errors.schema.json) | Validation errors, Precognition headers and JSON errors |
| [query](v1/query.schema.json) | Table state in the URL, page props and saved views |
| [uploads](v1/uploads.schema.json) | Upload requests, tokens and file field values |
| [broadcast](v1/broadcast.schema.json) | Channel patterns, event names and payloads |
| [catalog](v1/catalog.schema.json) | The message catalog |
| [icons](v1/icons.schema.json) | The Lucide release, its icon names and custom icon names |

## Wire rules

Use camelCase for schema keys and props. Record attributes keep their column names. Laravel's paginators keep their snake_case keys in both editions. Limit integers to JavaScript's safe range, from `-9007199254740991` to `9007199254740991`. Send larger identifiers as strings where the definition permits them.

Close objects with `additionalProperties: false`. When several schemas contribute properties, close the result with `unevaluatedProperties: false`. Leave shared parts such as `FieldBase`, `TextFormat` and `SharedProps` open for their callers to compose.

The contract leaves room for other data at specific points.

- `OpenComponent` and `OpenColumn` let plugins register names and supply their own props. The built-in name enums reserve the names Halogen draws. A host's custom field, entry, layout or column cannot take a built-in component or column name. A custom filter cannot take a built-in filter name.
- A host's `CustomField`, `CustomEntry`, `CustomLayout`, `CustomColumn` or `CustomFilter` supplies `props` described by its own `<name>.schema.json`. A custom page also supplies its own props.
- `ResourceRecord` carries model attributes. Filters can carry extra props. The host supplies a stat's `value`, an option form's `record`, a rich editor block's preview `config` and the values in `renderHookProps`.
- Inertia can add keys beside `component`, `props` and `url` on the page object.

### Presence and null

Omit a property from `required` if the sender can leave it out. Allow `null` in its schema if the sender can send it explicitly. A deferred prop or a partial reload can omit a key even when a later visit will send it.

| JSON | Rust with `serde_with::rust::double_option` | Go with `schema.Nullable[T]` |
|---|---|---|
| Key absent | `None` | Zero value, omitted by `omitzero` |
| Key present with `null` | `Some(None)` | `schema.Null[T]()` |
| Key present with a value | `Some(Some(value))` | `schema.NewNullable(value)` |

For a Rust field with all three states, use `Option<Option<T>>` with `default`, `skip_serializing_if = "Option::is_none"` and `with = "serde_with::rust::double_option"`. A required nullable key must still appear, as in `{"user":null}` for a guest.

## The query string

Use snake_case and bracket notation. The examples show keys before URL encoding. A relation manager or a widget prefixes the keys with its table's name, as in `posts[search]` and `posts[filter][status]`.

| Key | Meaning |
|---|---|
| `search`, `search_columns[email]` | Search all searchable columns or one column |
| `sort=-published_at,title` | Sort by up to five columns in order. A leading `-` means descending |
| `group` | Group before sorting. A leading `-` reverses the order and an empty value clears the default |
| `page`, `per_page`, `cursor` | Page number, page size and the cursor for cursor pagination |
| `total` | Reuse an earlier count when changing pages |
| `tab` | Select a list tab |
| `filter[name]`, `filter[name][]`, `filter[name][key]` | A single value, a list or named fields. A filter accepts up to 1,000 values nested at most 16 levels deep |
| `filter[]=` | Clear every filter. Omitting the filters lets table defaults apply |
| `filter[builder][i][constraint]` | Rule `i` also takes `operator` and `value`. Use `filter[builder][or][g][i]` for a rule in group `g`. A builder accepts 100 rules at most, up to five levels deep |

## Wire IDs

Derive IDs from declared names and keys from labels. Each edition implements the same word boundaries so `HttpLog` and `HTTPLog` both give `http-log`. A package or module path never enters the name.

Rust uses the action or widget type, the page or cluster type without its `Page` or `Cluster` suffix, the resource's model or the page table's row type. Go uses the name supplied by the declaration.

Split a name at every character outside letters and digits. Within each run, split before an uppercase letter if it follows a lowercase letter or digit. Also split before the last capital in a run of capitals when a lowercase letter follows it. Lowercase each word. Thus `OAuthClient` gives `o auth client`, `Top10Post` gives `top10 post` and `ChangeAuthor2` gives `change author2`.

| Derived from `BlogPost` | Rule | Result |
|---|---|---|
| Action ID, widget name, page or cluster slug | Join words with dashes | `blog-post` |
| Page or cluster title, relation manager tab | Capitalize each word and join with spaces | `Blog Post` |
| Resource slug | Pluralize the last word of the ID | `blog-posts` |
| Model label | Join words with spaces | `blog post` |
| Plural model label | Pluralize the last word of the label | `blog posts` |
| Navigation label | Capitalize each word of the plural label | `Blog Posts` |

Use the English rules of `pluralize` as ported by `pluralizer` 0.6. For example, `person` becomes `people`, `category` becomes `categories` and `report2024` becomes `report2024s`. Uncountable words such as `sheep`, `media` and `staff` stay unchanged. For navigation labels, capitalize the first letter and letters following a character other than a letter, digit or apostrophe.

Hosts can supply slugs, IDs, widget names, titles and labels explicitly. For instance, declare the label `HTTP log` to keep the acronym uppercase. An ID must consist of lowercase ASCII letters and digits in words joined by single dashes. Supply an explicit ID if the derived one falls outside that grammar. Before serving requests, reject invalid IDs and duplicates within a scope, such as a panel's slugs or a resource's actions. Report both declarations in a collision.

For a tab, wizard step, lazy section, relation group or URL, client or notification action declared by label, join the label's words with dashes. These keys change with the label and retain letters outside ASCII. For example, `Open original URL` gives `open-original-url`, `Editor's notes` gives `editor-s-notes` and `Bài viết` gives `bài-viết`. The [naming cases](../conformance/vectors/names.json) cover both names and labels.

## Changing the contract

The schema version is independent of the product release. Resources and pages carry `"v": 1`, fixed by `const` in v1. Until the 1.0 gate, v1 remains open to reviewed changes. After the freeze, optional properties, definitions, built-ins and values in open sets can extend v1. Removing or renaming a property, requiring an optional key, narrowing a type or changing its meaning requires another major version. Start `v2/` from `v1/`, set `v` to 2 and keep the v1 corpus frozen. Renderers must support the preceding schema version.

Change the contract, both backends, the renderer and the cases that demonstrate a wire change in one pull request. Derive expected values from the rules here. If a schema misdescribes the intended wire, correct the schema. If a backend sends the wrong value, fix the backend and align the contract and cases in the same change.

Rust crates and Go modules ship only their own directories. Copy every edit to `contract/v1` into both packages in the same commit. CI checks each copy against the source. From the repository root, run

```sh
for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do
    rm -rf "$copy" && cp -R contract/v1 "$copy"
done
npm run contract:types --workspace @halogenhq/core
```

Include the regenerated `packages/core/src/contract.gen.ts`. Core's check regenerates it and compares it with the index.

## Verification

The three suites validate the same [corpus](../conformance/corpus/v1) and [presence cases](../conformance/contract/v1) offline.

| From the repository root | What runs |
|---|---|
| `npm test --workspace @halogenhq/conformance` | TypeScript compiles each schema with Ajv 2020 in strict mode and checks the cases and reserved names |
| `(cd rust && cargo test -p halogen-schema)` | Rust validates with `jsonschema` and round-trips typed values through serde |
| `(cd go && go test ./schema/...)` | Go validates with `santhosh-tekuri/jsonschema` and round-trips typed values through `encoding/json/v2` |

For each field that allows all three states, add a presence file or extend an existing one. Its `ref` names a definition and its `document` is a valid example. Each item in `cases` names a `field` and a `state`. Apply `absent`, `null` and `value` to that field alone, supplying `value` for the last case.

The corpus pins the JSON each backend's builders must reproduce and each renderer must draw. Check it with `(cd conformance/corpus/v1 && shasum -a 256 -c ../v1.sha256)`. After a version freezes, add cases in separate files with their checksums and parity declarations. Leave existing files and checksums intact.

The [vectors](../conformance/vectors) cover expressions, field conditions and naming. In host tests, Rust's `halogen::testing` with `contract-checks` and Go's `halogentest` validate full pages, partial reloads, flash data, errors and the JSON responses their helpers read.
