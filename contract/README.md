# Halogen's wire contract

Read this if you write a backend or a renderer for Halogen, or change what they send each other.

`v1` describes every value that a backend and its clients exchange: the props of a page, the requests beside page visits, the events on broadcast channels and the answers of the HTTP API. Every backend emits it and every renderer reads it. The expected values of the [conformance cases](../conformance/README.md) come from these definitions and the rules below, never from one language's output.

## Load the definitions

Each file is a JSON Schema 2020-12 document without an `$id`. Register it under its filename, with no network. A `$ref` such as `./records.schema.json#/$defs/RecordKey` is relative to the file that holds it. A description beside a `$ref` is about that one use.

| File | What it defines |
|---|---|
| [schema](v1/schema.schema.json) | Resources, pages, forms, infolists, tables, columns, filters, actions, widgets, components and expressions |
| [pages](v1/pages.schema.json) | Inertia pages, props for each page component, host pages and the `widget:{name}` and `relationManager:{relation}` props |
| [shared](v1/shared.schema.json) | Panel props that pages share |
| [records](v1/records.schema.json) | Record values, keys, versions and allowed actions |
| [paginator](v1/paginator.schema.json) | Length-aware, simple and cursor pagination for records and numbered pages for relationship options |
| [flash](v1/flash.schema.json) | Data a request flashes to the next page |
| [errors](v1/errors.schema.json) | Validation errors, Precognition headers and JSON errors |
| [assistant](v1/assistant.schema.json) | The panel's assistant: a user's conversations, the requests that go on with them, and the events of a run's stream, in the AI SDK's UI message stream protocol |
| [screens](v1/screens.schema.json) | The screens that the assistant composes: the queries that one keeps, what a viewer sees of it, and each part's data |
| [api](v1/api.schema.json) | The HTTP API's pages of records, action results and queued runs |
| [query](v1/query.schema.json) | Table state in URLs, page props and saved views |
| [uploads](v1/uploads.schema.json) | Upload requests, tokens and file field values |
| [broadcast](v1/broadcast.schema.json) | Channels, events and their payloads |
| [catalog](v1/catalog.schema.json) | The message catalog |
| [icons](v1/icons.schema.json) | The Lucide version, built-in icon names and custom icons |

## Describe a value

Schema keys and page props are camelCase. A record's attributes keep their columns' names, and a paginator keeps Laravel's snake_case keys. An integer is between `-9007199254740991` and `9007199254740991`. Send a larger identifier as a string, where its definition takes one.

A flag has its setter's name in camelCase (D70). `open_url_in_new_tab()`, `OpenURLInNewTab()` and `openUrlInNewTab()` all write `openUrlInNewTab`. It drops the prefixes `is`, `has` and `should`. A page prop that reports a state keeps its predicate, as `canCreate` does.

Leave a flag out when its default holds. A flag that turns a default off is named `withoutX`. A repeater's items can be reordered unless it sends `"withoutReordering": true`, and a table's rows can't unless it sends `"reorderable": true`.

| Number | Range |
|---|---|
| `firstDayOfWeek` | 0 for Sunday to 6 for Saturday |
| Hour steps | 1 to 23 |
| Minute and second steps | 1 to 59 |
| Grid counts, numeric spans, `lineClamp` and the length of a one-time code | From 1 |

A link between the panel's own pages is a path, such as `/admin/posts/12`, with the tenant's segment if the URL has one. This covers the items of the sidebar and of a sub-navigation, and the breadcrumbs. An item's badge is keyed by the same path.

An object is closed with `additionalProperties: false`. A part that several schemas share stays open, such as `FieldBase`, `ColumnBase`, `FilterBase`, `TextFormat` and `SharedProps`. The whole object then closes with `unevaluatedProperties: false`.

`BuiltinComponent`, `BuiltinColumn` and `BuiltinFilter` are unions of what Halogen ships, told apart by `component`. Each branch is closed: a built-in has only the props that its definition names.

Data stays open where the application or Inertia decides it:

- `OpenComponent`, `OpenColumn` and `OpenFilter` take the registered names of plugins with any props. A custom field, entry, layout or column can't take the name of a built-in component or column, nor a custom or plugin filter that of a built-in filter.
- The host's `<name>.schema.json` defines the props of its custom field, entry, layout, column or filter. A custom page brings its own props.
- `ResourceRecord` holds a model's attributes. A stat's value, an option form's record, a block preview's configuration, the values of `pageHookProps` and `renderHookProps` and an action's `data` are the host's too.
- Inertia may add properties beside `component`, `props` and `url` on the page object.

### Distinguish omission from null

`required` says whether a property must arrive. Its type says whether it may be `null`. For a guest, `{"user":null}` has the required `user`. Make a property optional when a partial reload or a deferred prop can leave it out. Let it be `null` only when the sender clears it.

| JSON | Rust `Option<Option<T>>` | Go `schema.Nullable[T]` | PHP `T\|null\|Absent` |
|---|---|---|---|
| Absent | `None` | Zero value with `omitzero` | `Absent::Property` |
| Null | `Some(None)` | `schema.Null[T]()` | `null` |
| Value | `Some(Some(value))` | `schema.NewNullable(value)` | The value |

The Rust field combines serde's `default`, `skip_serializing_if = "Option::is_none"` and `with = "serde_with::rust::double_option"`.

The [presence suite](../conformance/contract/v1) has a file for each definition with a property that may be absent or `null`. Its `document` is a valid value of the definition that `ref` names. Each of its `cases` puts one `field` in a `state`: `absent`, `null`, or `value` with the `value` itself. Every field there takes all three, so a property that is never `null` has no case.

## Send an icon's drawing

A value names its icon, and the prop that holds the value has the drawing beside it. `IconNodes` maps icons to drawings, so a prop that names one icon fifty times sends its drawing once. A renderer reads the maps that it receives and never asks for a drawing.

A property that holds an icon is `icon`, or ends in `Icon` as `modalIcon` does, and a map whose values are icons is `icons`. Backends and tests find the icons of a value by these names.

| Drawings | The icons they cover |
|---|---|
| The page's `iconNodes` | Those of the page's own props, such as `headerActions`, `actionStates` and `subNavigation` |
| `iconNodes` in `panel`, a navigation group, the user menu, the tenant menu, `resource`, a widget's data, a page of notifications, a page of a record's activity, an assistant's proposal or a JSON answer | Those of the object that holds it |
| `recordIconNodes` beside `records` | Those that closures give a page of records, in its cells and its record actions, and that the values of its icon columns name |
| The View page's `iconNodes`, and a `RecordView`'s in `resource` | Those that the record's values name in the infolist's icon entries, too |
| `iconNodes` in `EntryStates` | Those that the values of its icon entries name, except in the items of a repeated entry |
| `iconNodes` beside the flashed `toasts` | Those of the toasts |
| An icon picker's value in `optionLabels` | The icon that the record holds, or those of a list's items |

A map loads with its own prop. Inertia keeps a once prop across visits, fetches a deferred one after the page and merges a partial reload. One map for the whole page could miss a drawing that such a prop names later. An icon that two props name may therefore be sent twice.

A map's keys are the icons as the values name them.

- A Lucide icon's drawing comes from `lucide-static`'s `icon-nodes.json` at `LucideVersion`.
- A custom icon, `custom:<name>`, is drawn by an icon set. A set's names start with its ID, so two sets never draw one name. Once a panel adds a set, a backend sends its drawings in every panel of the application.
- A drawing is a list of `IconElement`s: SVG's basic shapes, each with its geometry and paint attributes as text, on a grid of 24 by 24 over Lucide's defaults. A backend refuses at boot a set whose drawing holds anything else, so no script, link or style reaches the browser through one.

A map is empty or left out when nothing in its scope names an icon. It has no drawing for a custom icon that no set draws: the host's asset module draws that one. A renderer keeps the place of a Lucide name that no map covers, and reports it: a host's component imports its icons from the Lucide package of its framework.

### Find an icon

An icon picker asks `GET {form}/fields/{field}/options` for the icons that it offers, and `IconOptions` answers them with their drawings, 120 to a page.

| Key | What it holds |
|---|---|
| `search` | The words that an icon's name holds, split at spaces and hyphens. Case makes no difference. |
| `page` | The page, from 1 |

The panel's icon sets come first, in the order that the panel adds them, then Lucide, each in the order of its names. In a search, the icon with exactly that name comes first, then those whose name starts with it, then those with a word that starts with each of its words, then the rest. `conformance/vectors/icon-search.json` has the cases.

## Send the actions of a page

A page's own `headerActions` and an infolist's actions are for one user and one record. They hold what that user sees there: each action whose state shows, disabled or not. A group with no action left is out too. A list's row actions, its bulk actions and a form's actions are in `resource`, which serves every record. Their states say which of them each record shows.

| Part | What it holds |
|---|---|
| `headerActions` of a page, a dashboard or a host page | The actions that `actionStates` has |
| An entry's `suffixAction` and an infolist section's `headerActions`, on a record | The actions with a `state`. A URL action has one where the record gives it a URL. |
| `recordActions`, `toolbarActions` and a form's actions | Every action, with its states in `recordActions`, `bulkActions`, `actionStates` and `formActions` beside `resource` |
| `importer` and `exporter` of a table | The dialog of a user who may import or export, where a page or the toolbar has the action that opens it. A relation manager's header always has its own. So does the Activity page's. |

A read-only table has no toolbar. The page's `actionStates` leave out the toolbar's actions.

In a relation manager:

- A row's action asks its own policy, then the related record's update. The row shows the first refusal: as a tooltip, as a notification or by leaving the action out.
- `DeleteAction` and `DeleteBulkAction` ask for no confirmation if the related resource keeps what it deletes, as in that resource's own list.
- A request for a row's action checks the owner first. If the user may not see or change the owner, the answer has the owner's status, whether or not the action exists.

A built-in action's default label may be in English or in the panel's locale. The renderer shows it in the words of `panel.catalogUrl` either way. It shows any other label as the backend sends it.

A field's `pattern` comes from the setters that declare one, such as `alpha_dash`, `AlphaDash` and `alphaDash`. A framework's own rule runs only on the server, since a backend can't read a regex from every rule.

## Serve a locale's messages

`panel.catalogUrl` names an ES module under the panel's path, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. It exports by default the `Catalog` of `panel.locale`: the English messages, then the host's overrides, then the locale's own. Its keys are sorted, so every server of a deploy writes the same bytes and gets the same hash.

| Request | Answer |
|---|---|
| The hash of the current content as `id` | `200` with `public, max-age=31536000, immutable` |
| Another `id`, or none | `200` with the current content and `no-cache` |
| A locale without messages | `404` |

Both `200` answers carry a weak `ETag` and `Vary: Accept-Encoding`, and a matching `If-None-Match` gets a `304`. The route needs no session, since the login page loads the module too. The document links it as its first `modulepreload`, with the request's nonce. A renderer waits for it before it draws the page.

## End a login

A panel with an `idleTimeout` logs a member out after that many seconds without an activity. A panel may also limit how long a login lasts, whatever the member does, and `loginSecondsLeft` counts to its end. The server alone keeps both times, in the session.

| Request | What it does |
|---|---|
| A visit, a search that the user starts on the page, a write, `POST {path}/idle` | Counts as an activity |
| A poll, a deferred or prefetched prop, a request for JSON that only reads, `GET {path}/idle` | Doesn't |
| `POST {path}/idle` | `204` |
| `GET {path}/idle` | `IdleStatus`, the seconds that are left until each limit |

- Every panel of the application counts the activity, and each checks its own limit, before it answers any request.
- Both counts start with the login. A login that only a "Remember me" cookie made has none, so a panel with a limit refuses it. Its login page has no "Remember me".
- Past either limit, a request that doesn't count gets a `401` with the `reason` `idle` and leaves the session as it is. Any other ends the login in this browser. A write gets the same `401`. A visit leads to the login page, which has the `idleTimeout` that ended the login, or `hasExpired`, and keeps no way back to the page.
- The renderer sends `POST {path}/idle` at once, or a minute after the last one, so a login may end up to a minute after the `idleTimeout`. Nothing moves the other limit.
- An impersonation ends with the login of the user who started it.

## Answer the tab that asked

A write answers with a redirect, and the page that it leads to carries the answer: the `Flash` or the errors. The session holds it in between, and every tab of the browser shares that session. So a renderer names its tab in `X-Halogen-Tab` with each visit, and the browser sends the header again with the redirect.

| Request | The answer to a write of tab `a` |
|---|---|
| A visit of tab `a` | On its page, once |
| A visit or a write of another tab, or a page that loads whole and names no tab | Waits for tab `a` a minute at most, and ends with the session |
| The page that loads whole after an `X-Inertia-Location`, as it can't name its tab | On that page |
| A request that only reads the session | Stays as it is |

Without the header, the next page that saves the session takes the answer. The name is any text that two tabs don't share, and a reload of the document keeps it.

## Encode a table query

Query keys are snake_case and nest in brackets. The table of a widget or of a relation manager puts its name before its keys, as in `posts[search]` and `posts[filter][status]`. The keys here aren't URL encoded.

| Key | How the table reads it |
|---|---|
| `search`, `search_columns[email]` | Search all searchable columns or one named column |
| `sort=-published_at,title` | Apply the first five sorts in order. A leading `-` sorts that column in descending order. |
| `group` | Group before sorting. Prefix the name with `-` to reverse the groups or send an empty value to clear the default. |
| `page`, `per_page`, `cursor` | Set the page number, page size or cursor |
| `total` | Reuse the record count on another page |
| `tab` | Open a list tab. The page's `TableQuery` carries the open tab as its `tab`, apart from the filters, and a filter may take the name `tab`. |
| `locale` | Show a table's translatable columns in one of its content locales. The key is the page's, never a relation manager's, so every table and infolist of a page shows one locale. |
| `filter[name]`, `filter[name][]`, `filter[name][key]` | Pass a single value, a list or named fields. Each filter accepts up to 1,000 values nested at most 16 levels deep. |
| `filter[name]=from..until`, `filter[name]=last_7_days` | Pass a date filter its days, or the name of a [`DateRange`](#name-a-range-of-days) |
| `filter[]=` | Clear all filters. Omit the filter keys to use the defaults. |
| `filter[builder][i][constraint]` | Set `constraint`, `operator` and `value` under rule `i`. Use `filter[builder][or][g][i]` for group `g`. A builder accepts up to 100 rules nested at most five levels deep. |

### Name a range of days

A date filter takes the name of a `DateRange` in place of its days, and so does a query builder's rule with the operator `is_range`. The query, a saved view and a remembered list keep the name, so what they show moves with the calendar.

- The server works out the days on each request, in the time zone that the page shows its dates in.
- `this_week`, `this_month`, `this_quarter` and `this_year` cover the whole period, with the days after today.
- A week starts on the day that the region of the page's formatting locale gives it, as in the calendars: Sunday for `en`, Monday for `vi`. `weekStarts` in `conformance/vectors/codes.json` has the regions.
- `last_7_days` and `next_7_days` both count today.
- A name sets no time of day, on a filter with `time` too.

`conformance/vectors/date-ranges.json` has the cases, which core runs as well: a control shows the days that a name stands for.

### Tell the user what a link lost

A page leaves out of its `query` prop a filter that it can't read, such as a rule on a field that the table dropped. The address still sets it. A renderer names each filter of the table that the address gives a value and `query` lacks, so that nobody takes the longer list for the one that the link asked for. It says nothing of a filter that the table doesn't show the user.

### Select every match

A bulk run with `"all": true` takes the records of the list's query. It reads the query as the page does, with the same defaults, for the same user. A page ignores what it can't read. A run refuses it, since leaving that part out would select records that the list doesn't show.

| In the query | A run on every match |
|---|---|
| No filter key, `filter[]=` or a key with a blank value | Runs, on the defaults or without a filter |
| `sort`, `group`, `page`, `per_page`, `cursor`, `total`, `locale`, `limits` or a key that the table doesn't define | Runs, since none narrows the list |
| A filter that the table doesn't have, or has and hides from the user | Refuses, with the same answer for both |
| A filter's value that the filter doesn't read whole: an unknown option, alone or among others, a malformed date or number, a range without an end, a field that its form doesn't have, or more values or levels than it accepts | Refuses |
| `tab` or `layout` that the list doesn't have, or a `calendar`, a `planner` or a `date` that isn't one | Refuses |
| `search` on a table that isn't searchable, or `search_columns` of a column that doesn't search on its own | Refuses |

The run is authorized first and the query is checked next, before any record is read. The panel answers a refused query as it answers a selection of too many records: a redirect back to the list with the toast `bulk_actions.stale_list`. The HTTP API and the tools for AI answer with an invalid input that names each part, as in `/selection/filters/status`. In their JSON, `null` leaves a filter out and an empty list is a value that no filter reads. A run on `keys` ignores the query.

Build the run from the page's `query` prop, which leaves out the filters that its list doesn't read. The exception is a filter whose options a host's search finds: only a run looks its options up. A renderer sends `filter[]=` when the prop has no filter, and the prop's `layout`, `calendar`, `planner` and `date`.

### Fill a filter's form

The `query` prop keeps the text of the address. `filterForms` holds the decoded values, for each filter with a form that the query sets: a number as a number, and an object that a field of the host's own reads.

- It leaves out a field without a value, and one that the user doesn't see.
- `optionLabels` holds the titles of the records chosen.
- It is absent for a table without such a filter, and `{}` when none is set.
- It has no entry for a value that the filter refuses.

A select filter finds its options at `GET {list}/filters/{filter}/options`, where `{list}` is a resource's list, a lens or a relation manager. A relation manager answers whoever may filter its table, on the owner's View page or its Edit page.

A select in a filter's form finds its options at `GET {list}/filters/{filter}/fields/{field}/options`. It reads the query and answers as a form's own option search does, under the same policy, scope and limits. A record that it doesn't offer refuses the filter's value.

## Name a field from an item

The items of a repeater and a builder, and the related record that a layout edits, each have a form of their own inside another one. A name there is of a field of the same item. Start it with `../` to name a field of the form around the item:

```json
{ "op": "filled", "field": "../departure_id" }
```

| Part | Rule |
|---|---|
| Where it may stand | The `field` of an `Expr`, also in its `than`, and the names in a select's `optionsFrom`. Any other key names a field of the same item. |
| `../` | One form outwards. Repeat it for an item inside an item, as in `../../country_id`. The list's name, an item's index and a block's `data` don't count. |
| The value | The one that the form around submits, as its own conditions read it. A field that is hidden, disabled or kept from the user reads as `null`, and a translatable one in the first content locale. |
| The order | Settle the conditions of the form around first, then those of its items. A form never names a field inside its items, so no circle can start there. |
| The options | A request for them carries the value in `parent`, as it does for a field of the item. On an edit, a field that the user can't change gives the record's value. A change of the field around clears the choice in each item. |
| What the boot refuses | More `../` than there are forms around the item, a field that the form around doesn't have, and the list or the related record that holds the item. |

No column's name starts with `../`, so a renderer tells the two apart by the prefix alone.

## Ask about a field of a form

A field asks the server while the user types: for its options, its table, its option form, the people to mention, and the form and preview of a block. Every such request, under `{form}/fields/{field}/`, names the page that it comes from with one key of the query string:

| `record` | The page |
|---|---|
| The route key of a record | The Edit page, or a modal that edits that record |
| Absent or empty | The Create page, or a modal that creates a record |

A form may have two fields on one column, one for each page. The field that the named page shows answers. If only one of the two can answer, it answers for both pages. The form of an action, of a filter or of a dashboard names no record.

An upload names its page the same way.

## Name the version that a write edits

A write on a record whose resource checks versions names the one that the user saw. The version goes beside whatever names the record, never among the record's fields:

| What names the record | Where its version goes | The writes |
|---|---|---|
| The URL | The `If-Match` header | A save of an Edit page, a modal, a relation manager's form, a related page and an option form, a cell's write, a move on a board or a calendar, a record action's run, a restore from the activity log, and a page with a form of its own |
| `key` in the body | `version` beside it | A move in a tree |
| `keys` in the body | `versions`, by key | A bulk action's run |
| `record` or `records[]` in a link | `version`, or `versions[key]` | The run of the action that the link opens |

A page shows a version as `$version` in `record`, in `recordVersions` by key, and as `version` in an action's state, in a restore's preview and in a `conflict`. Each is a `RecordVersion`: the strong entity tag that the HTTP API sends as its `ETag`, as text with its quotes. It is opaque to a client, which sends it back as it came. The three backends needn't write the same tag for a record. The tag of a page with a form of its own names the page.

| The request names | The answer |
|---|---|
| The record's version | The write runs |
| `*` | The write runs over whichever version the record has |
| Another version, a weak tag or another record's tag | Nothing is written. A form's save goes back with the flash `conflict`, and any other write with a danger toast |
| None | `428`, and nothing is written. An Inertia visit goes back to its page with a danger toast, and a JSON request gets the `message` |

- **The reader's rights come first.** A request that may not write gets its `401`, `403` or `404`, whatever version it names. The `428` comes next, then the comparison, then the validation.
- **The comparison reads the record again under the write's lock,** and the policy answers again for what it read.
- **Every form save needs a version,** and so do a cell's write, a board's or a calendar's move and a restore. A page with a form of its own that shows none takes a save without one. An action needs one when it `requiresVersion`, so a notification's `runUrl` and the undo of a run never name such an action, and another compares one that it receives. A tree's move needs one when it changes the parent, and reads none otherwise.
- **A bulk run that requires versions needs `versions`.** A record that they leave out is skipped, as one that changed since is.
- **The Edit page gives its Delete a version** in the action's state. A list's Delete has none.
- **A validation alone needs none.** Precognition, a form's state and a field's own requests read no version, and neither does a `GET`. A browser repeats the header on the `GET` that a redirect leads to, which answers as it would without it.
- **A resource that checks no versions shows none,** and ignores one that it receives.

## Carry a list to its records

A link from a list to a record's Edit or View page has the list's query under one key. The page's previous and next records follow that list.

| Key | What it holds |
|---|---|
| `list` | The query string of the list's table without `page` and `per_page`, encoded as one value, as in `list=tab%3Dpending%26sort%3D-created_at`. It is empty for a list as it opens. |
| `lens`, inside `list` | The lens whose list it is |

The backend reads `list` as it reads the list's own address, with the same limits and for the same user. The page then has the optional prop `recordNavigation`.

A renderer:

- asks for `recordNavigation` once the page shows
- leaves `list` out for a resource `withoutRecordNavigation`
- keeps `list` on the links to the record's other pages
- sends `list` with a save, whose redirect back to the record keeps it
- leaves an address with a query of its own as it is, such as a signed one

## Peek at a related record

| Key | What it holds |
|---|---|
| `entries[]` | On `GET {resource}/{key}/peek`, the names of the infolist's entries that the card shows, in order. Without the key, it shows every entry outside a lazy section. A name that the infolist lacks or hides from the user is left out. |

The backend writes the address that a cell or an entry carries as its peek, and a renderer sends it as it is.

## Show a stored file

`FileDetails` in `records.schema.json` says what a renderer may do with a stored file. The value of a `FileEntry` is a list of them. The value of an openable image is one, in place of its URL. An openable file field has them in `fileDetails`, by field and path.

A column or an entry whose images come with names, such as a record's media, has a list of `NamedImage`s. A renderer reads the name as the image's text alternative, unless the images are `decorative`, and draws a file's icon for one without a `url`. An entry that doesn't stack its images draws a `caption` under its image. A column draws none.

- **A backend decides `viewer` from the file's first bytes.** Don't trust the name, the extension or the type that a disk reports, since the uploader chooses them. `conformance/vectors/file-types.json` holds the types that open and those that never do, such as HTML, SVG and XML.
- **`url` answers with that type** and `X-Content-Type-Options: nosniff`, inline. A file without a `viewer` has no `url`.
- **A PDF's `url` is the panel's own**, `{panel}/uploads/pdf`, whose `file` names the file for as long as `expiresAt` says and is the authorization. Any other `file` answers `404`. The response can't carry a `sandbox` policy, in which WebKit draws no PDF.
- **A missing file has its `name` alone.** One that the disk can't read has its `downloadUrl` and no `viewer`.
- **The links expire.** A renderer reloads the prop that holds them before it opens a file whose `expiresAt` has passed. They end on a multiple of five minutes (`conformance/vectors/file-links.json`), so a page that loads again gets the same links and its browser keeps the images. A link that a bucket signs differs each time.

## Open an action from a link

An address can open the modal of an action that its page shows. A notification's link and an AI client's do. The keys sit beside the table's.

| Key | What the page opens |
|---|---|
| `action`, `record` | The action of a row or of the record page's header, on the record of that route key |
| `action`, `records[]` | The toolbar's bulk action, on the records of those route keys, which the list selects |
| `action` | The action of the page's header or of the toolbar that runs on no record |
| `version`, `versions[key]` | With either of the first two, [the version](#name-the-version-that-a-write-edits) that the run sends of each record, for an action that requires one |

A link runs nothing: an action without a modal asks for confirmation. A renderer takes the keys out of the address as it opens the modal.

## Derive wire IDs

A wire ID comes from the name that the code declares, without its package, module or namespace. In Go that is the name on the declaration. In Rust and PHP it is the type of the action or widget, the resource's model, or the row type of a page's table. The type of a page or a cluster loses its `Page` or `Cluster` suffix.

To find the words of a name:

1. Split it at every character that is neither a letter nor a digit.
2. In each run, start a word before a capital that follows a lowercase letter or a digit.
3. Where a run of capitals meets a lowercase letter, start a word before the last capital.
4. Lowercase each word.

`HttpLog` and `HTTPLog` both give `http log`, `OAuthClient` gives `o auth client`, and `Top10Post` gives `top10 post`.

| Target | Rule | Result for `BlogPost` |
|---|---|---|
| Action ID, widget name, page or cluster slug | Join words with single dashes | `blog-post` |
| Page or cluster title, relation manager tab | Capitalize each word and join with spaces | `Blog Post` |
| Resource slug | Pluralize the last word of the ID | `blog-posts` |
| Model label | Join words with spaces | `blog post` |
| Plural model label | Pluralize the last word of the label | `blog posts` |
| Navigation label | Capitalize the words of the plural label | `Blog Posts` |

Plurals follow the English rules of [Doctrine Inflector](https://www.doctrine-project.org/projects/inflector.html) 2.1, which Laravel’s own helpers share in every language: `people`, `categories`, `media` from `medium` and `report2024s`, while `sheep`, `feedback` and `staff` stay as they are. They read the last word alone, so `RunnerUp` gives `runner-ups`. A navigation label capitalizes its first letter and each letter that follows anything but a letter, a digit or an apostrophe.

An application can write an ID, slug, widget name, title or label itself, such as the label `HTTP log` to keep its capitals. An ID is words of lowercase ASCII letters and digits, joined by single dashes. If the derived ID breaks that rule, write one.

The boot refuses an invalid ID, and two equal ones in a scope. For a panel's slugs and a resource's action IDs, the error names both declarations.

Some keys come from a label: those of a tab, a wizard step, a lazy section and a relation group, and of a URL, client or notification action that declares a label. Such a key joins the label's words with dashes and keeps letters outside ASCII. If you change the label, you change the key. The [naming vectors](../conformance/vectors/names.json) give `editor-s-notes` for `Editor's notes` and `bài-viết` for `Bài viết`.

## Change a version

A resource and a page have `"v": 1`, a `const` in the schema. A release of Halogen doesn't change it. If a backend departs from the intended format, fix the backend. If a definition describes that format wrongly, fix the definition.

Until P18 T18.6 freezes v1, you can rename a key after a review. Change the contract, its three copies, every backend, core, every renderer and the affected cases, [the corpus](../conformance/corpus/v1)'s among them, in one commit.

After the freeze, you can still add optional properties, definitions, built-ins and values of an open set, with their corpus files and parity declarations. Existing corpus files stay as they are. These changes need a major version:

- A property removed or renamed.
- An optional key that becomes required.
- A narrower type, or another meaning.

`nightly.yml` validates the corpus, the presence cases and the streams of the last release against the contract. From `1.0.0-rc.1` on, a release waits for it.

For one, copy `v1/` to `v2/`, set `v` to 2 and keep every renderer able to read the version before.

A published package has only its own directory, so `rust/halogen-schema`, `go/schema` and `php/resources` each hold a copy of `contract/v1`. After a change, write all three, then generate the Go constants, the PHP cases and the TypeScript types. Run this at the repository's root:

```sh
node scripts/copies.mjs copy contract/v1
(cd go && go generate ./schema)
(cd php && composer icons)
npm run contract:types --workspace @halogenhq/core
```

`go generate` runs [gen_icons.go](../go/schema/gen_icons.go) through the directive in [scalars.go](../go/schema/scalars.go). It reads Go's copy of `icons.schema.json` and writes one `schema.Icon` constant per Lucide name to [icons.go](../go/schema/icons.go), such as `schema.IconEye` for `"eye"`.

`composer icons` writes the cases of [Icon](../php/src/Schema/Icon.php) from the contract. The other types under `php/src/Schema` are written by hand, and `vendor/bin/pest tests/Contract` compares each with its definition.

One commit holds the source, the three copies, `go/schema/icons.go`, `php/src/Schema/Icon.php` and `packages/core/src/contract.gen.ts`. CI checks each: `npm run copies:check` compares the copies with `contract/v1`, core generates its types again and compares them with the index, and `go-lint` fails when `go generate ./schema` changes a file under `go/`.

## Verify the contract

```sh
npm test --workspace @halogenhq/conformance
(cd rust && cargo test -p halogen-schema && cargo test -p halogen --test parity)
(cd go && go test ./schema/... ./halogentest/parity)
(cd php && vendor/bin/pest tests/Contract tests/ParityTest.php)
```

One suite for each language reads the same corpus and presence cases, with no network:

| Suite | Checks |
|---|---|
| Ajv 2020 | The definitions compile in strict mode, and each built-in union reserves exactly its names |
| Rust's `jsonschema` | Each value validates and survives a round trip through serde, and so do values written from each definition |
| Go's `santhosh-tekuri/jsonschema` | Each value validates and survives a round trip through `encoding/json/v2` |
| PHP's `opis/json-schema` | Each value validates and survives a round trip through the classes of `Halogen\Schema`, which have the properties of their definitions |

Parity tests compare what each builder declares with its corpus file, and every renderer draws those files. The [vectors](../conformance/vectors) hold the cases that each backend's logic answers. [Halogen's conformance data](../conformance/README.md) lists them.

The [HTTP cases](../conformance/http) run against each language's Forge. The test kits check the full pages, partial reloads, flash data, errors and JSON answers that they read: `halogen::testing` in Rust, `halogentest` in Go and `Halogen\Testing` in PHP, which reads the package's own copy of the contract.
