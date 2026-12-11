# Halogen's vocabulary and setter grammar

One concept has one word, in Rust, in Go, on the wire and in the docs. A builder, a schema key, a docs page and a test name the concept by the word below, and never by a word in its "Never" column, which belongs to another concept or to none. A Go name is the Rust concept's name in Go's case, `label_using` as `LabelUsing` and `without_inline` as `WithoutInline`, so the two editions read alike.

## Terms

### The panel and its parts

| Term | Its one meaning | Never |
|---|---|---|
| panel | An application area with its own path, access rule, renderer, resources and pages: `Panel<U, P>` | app, admin, backend, site |
| panel ID | The type that names a panel, such as `Admin` or `Write` (`PanelId`) | panel name, panel string |
| panel user | A user who signs in to a panel, whatever their role | admin, member, account |
| tenant | The publication, team or store under which a user works in a panel | organization, workspace, account |
| resource | The declaration of a list, a form and record pages over a model or a record store | model admin, CRUD, entity |
| page | One screen of a panel, which Inertia renders under a page component: a resource's page, a record page, a schema page, a custom page or a dashboard | view, screen, route |
| cluster | Resources and pages under one navigation item, path prefix and sub-navigation | group, module |
| navigation item | A link of the sidebar, the top bar or a sub-navigation | menu item (a user menu's own), link |
| plugin | A `Plugin` that adds resources, pages, assets or settings to the panels it installs in | extension, add-on, package |
| renderer | The frontend that draws the schema, chosen with `.renderer::<R>()` | theme, frontend, UI |

### What the builders declare

| Term | Its one meaning | Never |
|---|---|---|
| component | A node of a form's or an infolist's schema: a field, a layout, an entry or a content component | widget, element, control |
| field | A component that edits a value, bound to a model column or a member of an input | input (an action's or a resource's `Input` type), control (the renderer's), column |
| layout | A component that places other components, such as `Section`, `Grid`, `Tabs` or `Wizard` | container, wrapper, panel |
| content component | A component that shows fixed content in a form, such as `Callout`, `Text` or `Image` | static field, decoration |
| entry | A component that shows a record's value read-only, in an infolist or a form | display field, read-only field, cell |
| infolist | The entries and layouts of a record's View page | detail view, show page |
| column | A value that a table shows for each record, declared by a builder such as `TextColumn` | field, cell (one column's value in one row), attribute |
| model column | A typed column of a model, such as `Post::title`, which builders take | attribute (the record's stored value), property, key |
| filter | A table control that narrows the records that match | scope (the resource's query restriction), condition |
| tab | A table's preset narrowing of its records, with its badge | view (a saved view), filter |
| saved view | A named list query and column layout that a user keeps | preset, tab |
| action | A typed operation with its authorization, input, handler and result | command, button, operation |
| trigger | The button, link or menu item that starts an action | action, button (any other) |
| widget | A stats, chart, table or custom block on a dashboard or a resource's page | card, component, panel |
| render hook | A named place of the layout where a host's component renders | slot, hook (a lifecycle hook) |

### Data and its states

| Term | Its one meaning | Never |
|---|---|---|
| model | An application's `#[model]` data type | entity, table |
| record | One stored row of a model or one item of a record store, such as order 10263 | row (what a table draws), item (a list's), entity, object |
| row | What a table draws for one record, or one value of a `TableSource` (`#[derive(Row)]`) | record, line |
| attribute | A record's stored value of one column, as it travels in a page's props | field, property |
| value | A typed Rust value of a column or an input member, such as `V` in `TextInput<M, V>` | state, data |
| state | What a field holds in the browser and sends as JSON, the value encoded (`format_state_using`, `dehydrate_state_using`, `after_state_updated`) | value, data, model |
| input | The typed struct that an action's modal or a resource's extra fields fill (`#[derive(Input)]`) | form data, payload, params |
| default | The state that a create form starts a field with | initial value, placeholder |
| operation | What a form does with its record: `Operation::Create`, `Edit` or `View` | context, mode, page |
| write | A create, update, delete or action run that changes a record, through the resource's one write path | save (a form's submit alone), mutation |
| version | The record's version that a write carries, so a stale save is refused | revision, lock |

### Rules and decisions

| Term | Its one meaning | Never |
|---|---|---|
| expression | An `Expr` over a form's state that the browser and the server both evaluate, as `visible_when` takes | condition, predicate, rule, closure |
| callback | A Rust closure that the server alone runs, as `label_using` takes | hook (a moment's), expression, handler (an action's) |
| hook | A callback named for the moment it runs at, such as `after_state_updated` or `before_create` | callback (any other), listener, event |
| rule | A validation rule, a `laravel::validation::Rule` | expression, constraint (a query builder's), check |
| ability | A policy method that decides one operation, such as `PostPolicy::publish` | permission, role, gate |
| policy | The type whose abilities decide what a user may do to a model's records | guard, ACL |
| query | A database query, such as the one `query_using` narrows | scope (the resource's restriction), filter |
| scope | The resource's `query` restriction, which every read and write keeps to | query, filter, tenant |
| boot check | A check of the panel's declarations that refuses a misconfiguration when the application starts | validation (a request's), assertion |

### The wire and the frontend

| Term | Its one meaning | Never |
|---|---|---|
| schema | The versioned JSON that the builders emit and a renderer draws | config, payload, layout |
| contract | The JSON Schema files of `contract/v1` that describe the schema and every other part of the wire | spec, types, API |
| wire | Everything that travels between a backend and a renderer: the schema, the props, the flash, the query string and the broadcasts | API, protocol, payload |
| props | A page's Inertia props | data, state, payload |
| page component | The Inertia component name of a page, a variant of `PageComponent` | template, view, route name |
| catalog | The messages of a panel by key, Halogen's `en.json` or a host's `#[derive(Catalog)]` enum | translations, lang file, dictionary |
| label | Words that a builder shows, as text or a catalog key (`impl Into<Label>`) | title (a page's or a record's), caption, name |
| toast | A transient message at the window's edge | notification (the `Notification` it shows), alert, flash |
| notification | A `Notification` that a toast or the panel's bell shows | toast, message, alert |
| custom element | A web component that every renderer hosts through one property and event contract | widget, plugin, component |
| control | What a renderer draws for a person to press, type into or move through | field, widget, input |

## The setter grammar

A builder's setter is named by what its argument is, and one setter takes one kind of argument. A setting that varies by operation, by state or by record offers one family of setters, with the same suffix for the same kind of argument in every builder:

| Rust | Go | Its argument | Runs | Examples |
|---|---|---|---|---|
| `x(value)` | `X(value)` | A fixed value | Nowhere: it is data | `label("Title")`, `max_length(120)`, `rate_limit(Limit::per_minute(5))` |
| `x()` | `X()` | None: a flag that turns the setting on | Nowhere | `required()`, `searchable()`, `polling_toggle()` |
| `without_x()` | `WithoutX()` | None: an opt-out of what is on by default | Nowhere | `without_inline()`, `without_split_search_terms()`, `without_navigation_group()` |
| `x_on(operation)` | `XOn(operation)` | An `Operation` | On the server, as the form is built | `hidden_on(Operation::Edit)`, `required_on(Operation::Create)`, `disabled_on(..)` |
| `x_when(expr)` | `XWhen(expr)` | An `Expr` over the form's state | In the browser and on the server | `visible_when(..)`, `required_when(..)`, `disabled_when(..)`, `read_only_when(..)` |
| `x_using(callback)` | `XUsing(callback)` | A closure | On the server alone | `label_using(..)`, `default_using(..)`, `query_using(..)`, `options_using(..)`, `format_state_using(..)` |
| `x_to(ability)`, `x_by(ability)` | `XTo(ability)`, `XBy(ability)` | A policy ability | On the server, under the user's policy | `visible_to(PostPolicy::view_fee)`, `editable_by(PostPolicy::update)` |

And beside the families:

- **No overloading.** No setter takes "a value or a closure" or "a closure or an expression" through one generic: the name says what runs where. The Go FAQ rejects overloading, Laravel for Go names its variants (`Nullable`, `When`, `Unless`), and a Rust `Into` that hid a fixed value, a server callback and a browser expression behind one name would hide where each runs.
- **A flag takes no `bool`.** A setting that is off by default is `x()`, and one that is on by default is `without_x()`. Only the macros' arguments, which are data, take `true` or `false`, such as `split_global_search_terms = false`.
- **`_with` configures a builder.** `add_with::<A>(|definition| ..)`, `page_with::<P>(|page| ..)` and `custom_page_with::<P>(|page| ..)` take a closure that changes a builder that Halogen hands it, once, as the panel builds. A closure that computes a value per record or per user is `_using`.
- **A hook is named for its moment,** `after_state_updated`, `after_state_hydrated`, `before_create`, never with a suffix of the families.
- **Laravel's validation names keep Laravel's spelling,** `required_if`, `required_with`, `starts_with`, `unique_where`, in both languages, since their readers know them from Laravel.
- **Constructors.** `new` takes the model column; a named constructor says where the value comes from: `relationship`, `computed` (a value worked out from the record, in `TextColumn::computed` and `TextEntry::computed` alike), `sum`, `count`. No setter starts with `get_`; a predicate starts with `is_`, `has_`, `can_` or `should_`.
- **Names follow the language's guidelines before Filament's.** Filament gives the concept's name (`modal_heading`, `record_url`); the Rust API Guidelines, laravel-rust and Laravel for Go give the form. A name that only Filament's PHP overloading explains takes the family's suffix here.
