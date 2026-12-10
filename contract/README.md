# Halogen's contract

The contract describes everything that passes between a Halogen backend and a renderer: the schema that a page carries, each page's props and the props every page shares, the records and their paginators, flash data, errors, a table's query string, uploads, broadcasts, the message catalog and the icons. Every backend emits it and every renderer reads it, whatever the language, and both are tested against it.

`v1/` holds schema version 1, one JSON Schema file per area:

| File | Area |
|---|---|
| `schema.schema.json` | The schema a page carries: forms, infolists, tables, columns, filters, actions, widgets, the resource, the component union and the expressions |
| `pages.schema.json` | Each page's props by its Inertia component, the keyed props `widget:{name}` and `relationManager:{relation}`, a host's custom page, and the Inertia page object |
| `shared.schema.json` | The props every page of a panel shares |
| `records.schema.json` | A record's values, record keys and versions, and what each record of a page allows |
| `paginator.schema.json` | Laravel for Rust's three paginators as they serialize, and the records they carry |
| `flash.schema.json` | What a request flashes to the page it leads to |
| `errors.schema.json` | Validation errors, Precognition's headers and the errors of a JSON request |
| `query.schema.json` | A table's state in its query string and in the page's props, and the saved views that keep it |
| `uploads.schema.json` | A file field's upload request, its token and the field's value |
| `broadcast.schema.json` | The channels a panel broadcasts on, its event names and their payloads |
| `catalog.schema.json` | The message catalog |
| `icons.schema.json` | Lucide's release that the panel draws, its icon names and a custom icon's name |

`conformance/contract/v1/` holds the presence cases, and `conformance/corpus/v1/` the frozen schema corpus that the contract validates.

## Rules

- **JSON Schema 2020-12.** Each file declares `https://json-schema.org/draft/2020-12/schema`, has no `$id`, and refers to another file by a file-relative reference such as `./records.schema.json#/$defs/RecordKey`. Validators load the files by their names, offline.
- **Closed objects.** Every object lists its properties and allows no other: `additionalProperties: false`, or `unevaluatedProperties: false` where an object is composed of parts with `allOf`. A part that others compose, such as `FieldBase` or `SharedProps`, leaves the closing to its composer. The extension points are open by design, and they are the only ones:
  - `OpenComponent` and `OpenColumn`: a component or column whose name is no built-in, which a renderer's or plugin's registry draws.
  - The `props` of `CustomField`, `CustomColumn` and `CustomEntry`, which the component's own `<name>.schema.json` describes, and a custom page's `props`.
  - `ResourceRecord`: a record's attributes keep their column names.
  - A filter's `props`, a `Stat`'s `value`, an option form's `record`, a rich editor block's preview `config` and the values of `renderHookProps`, which carry the host's own data.
  - The Inertia page object's own keys beside `component`, `props` and `url`.
- **`v` is a `const` per major.** A schema and a resource carry `"v": 1` in v1. A breaking change makes `v2/` with `"v": 2`.
- **No number past 2^53.** An integer is at most 2^53 − 1 (`9007199254740991`), the largest that JavaScript holds exactly.
- **Absent and `null` are distinct.** A field that may be absent is not in `required`; a field that may be `null` says so in its type. Where a field allows both, the three states mean different things: absent means the visit left the prop out (a deferred, optional, lazy or once prop, or a partial reload), `null` means the server sent nothing for it, and a value is the value. Each language's types keep the three apart: Rust with `Option<Option<T>>`. The presence cases hold each such field in each state, and every language's contract suite validates and round-trips them.
- **Names.** Properties are camelCase with Filament's property names; record attributes keep their column names; Laravel for Rust's paginator keeps its own snake_case keys.

## The query string

A table's state is the query string's, read with PHP-style brackets and written as browsers encode them:

| Key | Meaning |
|---|---|
| `search` | The search across the searchable columns |
| `search_columns[{column}]` | The search in one column |
| `sort` | Comma-separated columns, at most five, each prefixed with `-` when descending: `sort=-published_at,title` |
| `group` | The grouping |
| `page`, `per_page` | The page and its size; `cursor` for a cursor paginator, and `total`, the count of an earlier visit, which a visit to another page carries so the list doesn't count again |
| `tab` | The list's tab |
| `filter[{name}]` | A filter's value; `filter[{name}][]` for a list of values and `filter[{name}][{key}]` for a filter's own fields, at most 16 levels deep and 1000 values |
| `filter[]=` | Every filter cleared, which differs from none set, where the table's defaults apply |
| `filter[builder][{i}][constraint\|operator\|value]` | A query builder's rule; `filter[builder][or][{g}][{i}][…]` for a rule of an OR group |

A table that isn't the page's own, such as a relation manager's or a widget's, namespaces its keys under its name: `posts[search]`, `posts[filter][status]`. The HTTP conformance cases prove the serialization.

## Wire IDs

Every ID on the wire derives from a name that the host declares, by one rule in every language, never through a language's type paths or string helpers:
- **Kebab case:** a dash before each capital but the first, then lowercase: `BlogPost` is `blog-post` and `HTTPClient` is `h-t-t-p-client`.
- **A resource's slug** is the kebab case of the plural of its model's name, by `pluralizer` 0.6's English rules; its model label, plural label and navigation label derive from the same name.
- **Overrides:** a resource's `slug`, `model_label`, `plural_model_label` and `navigation_label`, an action's ID, a widget's name and a page's or a cluster's slug may each be set explicitly. Boot fails on an ID that isn't kebab-case or that repeats within its scope.

`conformance/vectors/names.json` lists names with each ID they derive, acronyms, digits, irregular and uncountable words included, and every language passes it.

## Changing the contract

A change is a reviewed pull request that changes the contract, the corpus case that shows it and every language in the same change (D31):
1. **Additive changes** stay in `v1/`: a new optional property, a new definition, a new built-in component, or a new value of an open set. Every backend may then emit it and every renderer must draw it, and the conformance suites say when each does.
2. **Breaking changes** go in a new major: a removed or renamed property, a property that becomes required, a narrowed type or a changed meaning. `v2/` starts as a copy of `v1/` with `"v": 2`, renderers accept schema N-1, and `v1/`'s corpus stays frozen.
3. **A contract that misdescribes the frozen wire** is fixed in the contract. A wire that is wrong is fixed in the backend through the phase that owns it, with the contract and the corpus following in the same change.

The corpus is frozen at release: a corpus file changes only through a reviewed change to its case, which every language reproduces. The product's version (npm, the crates, the Go module) is separate from the schema's `v`.

## Tests

- `packages/conformance/src/contract.test.ts` compiles every file with Ajv 8 (`ajv/dist/2020`) and `ajv-formats` in strict mode, and validates every corpus file and presence case.
- `rust/halogen-schema/tests/contract.rs` validates the same files with the `jsonschema` crate, deserializes each into its Rust type and serializes it back to equal JSON.
- `halogen::testing`, with the `contract-checks` feature, validates every page, flash and JSON response that a host's feature tests receive.
- `packages/core/src/contract.gen.ts` is generated from these files by `json2ts` (`npm run contract:types --workspace @halogenhq/core`), and `npm run check` fails when it differs.

A presence case file names a definition (`ref`), a valid `document` of it, and `cases`: each names a `field` and a `state`, `absent`, `null` or `value` with its `value`. A case's document is the file's document with the field left out, set to `null` or set to the value.
