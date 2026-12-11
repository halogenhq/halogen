# Halogen's contract

The contract describes everything that passes between a Halogen backend and a renderer: the schema that a page carries, each page's props and the props every page shares, the records and their paginators, flash data, errors, a table's query string, uploads, broadcasts, the message catalog, the icons, and the rule that names what the wire identifies. Every backend emits it and every renderer reads it, whatever the language, and both are tested against it.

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

`conformance/contract/v1/` holds the presence cases, `conformance/corpus/v1/` the frozen schema corpus that the contract validates, and `conformance/vectors/names.json` the cases of the naming rule.

## Rules

- **JSON Schema 2020-12.** Each file declares `https://json-schema.org/draft/2020-12/schema`, has no `$id`, and refers to another file by a file-relative reference such as `./records.schema.json#/$defs/RecordKey`. Validators load the files by their names, offline.
- **Closed objects.** Every object lists its properties and allows no other: `additionalProperties: false`, or `unevaluatedProperties: false` where an object is composed of parts with `allOf`. A part that others compose, such as `FieldBase` or `SharedProps`, leaves the closing to its composer. The extension points are open by design, and they are the only ones:
  - `OpenComponent` and `OpenColumn`: a component or column whose name is no built-in, which a renderer's or plugin's registry draws.
  - The `props` of `CustomField`, `CustomColumn`, `CustomEntry`, `CustomFilter` and `CustomLayout`, which the component's own `<name>.schema.json` describes, and a custom page's `props`.
  - `ResourceRecord`: a record's attributes keep their column names.
  - A filter's `props`, a `Stat`'s `value`, an option form's `record`, a rich editor block's preview `config` and the values of `renderHookProps`, which carry the host's own data.
  - The Inertia page object's own keys beside `component`, `props` and `url`.
- **`v` is a `const` per major.** A schema and a resource carry `"v": 1` in v1. A breaking change makes `v2/` with `"v": 2`.
- **No number past 2^53.** An integer is at most 2^53 − 1 (`9007199254740991`), the largest that JavaScript holds exactly.
- **Absent and `null` are distinct.** A field that may be absent is not in `required`; a field that may be `null` says so in its type. Where a field allows both, the three states mean different things: absent means the visit left the prop out (a deferred, optional, lazy or once prop, or a partial reload), `null` means the server sent nothing for it, and a value is the value. Each language's types keep the three apart: Rust with `Option<Option<T>>`. The presence cases hold each such field in each state, and every language's contract suite validates and round-trips them.
- **Property names.** Properties are camelCase with Filament's property names; record attributes keep their column names; Laravel for Rust's paginator keeps its own snake_case keys.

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

Every ID and key that Halogen derives comes from a name or a label that the host declares, by one rule that each language implements as Halogen's own code. No language's type paths enter it, and neither do an edition's string helpers, which differ: Laravel for Rust's `Str::kebab` puts a dash before every capital, so `HTTPClient` would be `h-t-t-p-client`, while Laravel for Go's `str.Kebab` keeps the acronym whole. Rust spells an acronym as one word (`HttpLog`) and Go keeps an initialism in one case (`HTTPLog`), and the rule gives both `http-log`.

**The words of a name.** A name splits into runs of letters and digits, at any other character. Within a run, a capital starts a new word when a lowercase letter or a digit comes before it, or when a capital comes before it and a lowercase letter after it: a run of capitals is one word, its last capital starting the next word when a lowercase letter follows. Each word is in lowercase. `BlogPost` is `blog post`; `HttpLog` and `HTTPLog` are both `http log`; `OAuthClient` is `o auth client`; `Top10Post` is `top10 post`; and a digit joins the word before it, so `ChangeAuthor2` is `change author2`.

**What derives from the words:**

| Derived | Rule | `BlogPost` |
|---|---|---|
| An ID: an action's ID, a widget's name, a page's or a cluster's slug | The words joined by `-` | `blog-post` |
| A title: a page's or a cluster's title, a relation manager's tab | The words joined by spaces, each with a capital first | `Blog Post` |
| A resource's slug | The ID with its last word in the plural | `blog-posts` |
| A resource's model label | The words joined by spaces | `blog post` |
| Its plural model label | The model label with its last word in the plural | `blog posts` |
| Its navigation label | The plural model label with the first letter of each word as a capital, a word starting after a character that is neither a letter, a digit nor an apostrophe | `Blog Posts` |

A plural is that of the npm package `pluralize`'s English rules as `pluralizer` 0.6 ports them: `person` is `people`, `category` is `categories`, and an uncountable word, such as `sheep`, `media` or `staff`, stays as it is. A word that ends in a digit takes an `s`: `report2024` is `report2024s`.

**The declared name.** In Rust, it is the item's identifier: an action's and a widget's type, a schema page's type without `Page`, a cluster's without `Cluster`, a resource's model, and a page table's row type. In Go, it is the name that the declaration states, so a type's package path never enters.

**Keys from labels.** A part of a page that the host declares by its label alone takes its key from the label's words, joined by `-`, as an ID does from a name's: a tab's key in the `tab` query string, a wizard step's key in the `step` query string, a lazy section's key in the `lazyEntries` prop, a relation group's name, and the name of a URL action, a client action or a notification action. "View on blog" is `view-on-blog`, "Dates, words and comments" is `dates-words-and-comments`, and "Open original URL" is `open-original-url`. A capital inside a word and any character but a letter or a digit start another word, so "GitHub" is `git-hub`, "SEOSettings" is `seo-settings` and "Editor's notes" is `editor-s-notes`. A key keeps letters outside ASCII, as "Bài viết" is `bài-viết`: it names a part of one page, not a path.

**Declared IDs and labels.** Each ID may be declared instead: a resource's `slug`, `model_label`, `plural_model_label` and `navigation_label`, an action's `id`, a widget's `name`, and a page's or a cluster's `slug` and `title`. A name with an acronym derives "http log" whichever way it is spelt, so it declares its labels to read "HTTP log". A key from a label changes with its label.

**Valid IDs.** An ID is in kebab case: words of lowercase ASCII letters and digits joined by single dashes, such as `blog-posts` or `top10-posts`. A derived ID that isn't, from a name with letters outside ASCII, is declared. A backend refuses an ID that isn't kebab case before it serves a request, at compile time where its language lets it. It refuses an ID that repeats within its scope (the panel's slugs, a resource's actions, a page's widgets) too, and its error names both declarations that share it.

`conformance/vectors/names.json` holds the cases: names with their ID, their title and the slug and labels of a resource whose model has the name, acronyms in both spellings, digits, irregular and uncountable words included, and labels with their key, punctuation, acronyms, digits and letters outside ASCII included. Every language passes it.

## Changing the contract

A change is a reviewed pull request that changes the contract, the corpus case that shows it and every language in the same change (D31):
1. **Additive changes** stay in `v1/`: a new optional property, a new definition, a new built-in component, or a new value of an open set. Every backend may then emit it and every renderer must draw it, and the conformance suites say when each does.
2. **Breaking changes** go in a new major: a removed or renamed property, a property that becomes required, a narrowed type or a changed meaning. `v2/` starts as a copy of `v1/` with `"v": 2`, renderers accept schema N-1, and `v1/`'s corpus stays frozen.
3. **A contract that misdescribes the frozen wire** is fixed in the contract. A wire that is wrong is fixed in the backend through the phase that owns it, with the contract and the corpus following in the same change.

The corpus is frozen at release: a corpus file changes only through a reviewed change to its case, which every language reproduces. The product's version (npm, the crates, the Go module) is separate from the schema's `v`. Each change to `v1/` is copied into `rust/halogen-schema/contract/v1/` in the same commit, which CI checks identical.

## Tests

- `packages/conformance/src/contract.test.ts` compiles every file with Ajv 8 (`ajv/dist/2020`) and `ajv-formats` in strict mode, and validates every corpus file and presence case.
- `rust/halogen-schema/tests/contract.rs` validates the same files with the `jsonschema` crate, deserializes each into its Rust type and serializes it back to equal JSON.
- `halogen::testing`, with the `contract-checks` feature, validates every page that a host's feature tests read, partial reloads included, its flash and its errors, and the JSON of the endpoints that the test kit reads: the global search, a form's state, a relationship select's options and option form, an upload's token and the validation errors of a JSON request.
- `halogen`'s unit tests derive every case of `conformance/vectors/names.json`, the names' and the labels'.
- `packages/core/src/contract.gen.ts` is generated from these files by `json2ts` (`npm run contract:types --workspace @halogenhq/core`), and `npm run check` fails when it differs.

A presence case file names a definition (`ref`), a valid `document` of it, and `cases`: each names a `field` and a `state`, `absent`, `null` or `value` with its `value`. A case's document is the file's document with the field left out, set to `null` or set to the value.
