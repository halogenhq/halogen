# Halogen's vocabulary and setter grammar

Use one word for a concept in declarations, schema keys, tests and documentation. Take the concept from Filament 6.x, or from Laravel for a framework feature. Spell the API according to the Rust API Guidelines and Laravel for Rust, or Effective Go and Laravel for Go. For example, a label computed on the server takes `label_with` in Rust and `LabelFunc` in Go. The renderer reads `label` in either case.

## Terms

### The panel and its parts

| Term | Meaning | Never |
|---|---|---|
| panel | An application area with a path, access rule, renderer, resources and pages | app, admin, backend, site |
| panel ID | The identity of a panel, a Rust `PanelId` type or the ID passed to Go's `halogen.NewPanel` | panel name, panel string |
| panel user | Someone who signs in to the panel, whatever their role | admin, member, account |
| tenant | The publication, team or store under which a panel user works | organization, workspace, account |
| ownership | How a record belongs to a tenant, through a column, parent or join table. Rust's `tenancy::Ownership` describes that link | owner type, scope |
| resource | A declaration of a list, form and record pages over a model or record store | model admin, CRUD, entity |
| resource slug | The resource's path in the panel, such as `posts`. Panel-wide actions identify the resource by this slug | model name, resource ID, table name |
| page | What the panel serves through Inertia at a URL, including resource pages, record pages, schema pages, custom pages, dashboards and screens | view, route |
| cluster | Resources and pages sharing a path prefix, navigation item and sub-navigation | group, module |
| navigation item | A destination in the sidebar, top bar or sub-navigation | menu item, link |
| navigation group | A labelled set of navigation items. Its label is its identity: two items share a group when their labels have the same catalog key, or the same words outside a catalog | section, category, menu |
| navigation parent | The resource or page whose navigation item contains another item | parent resource, group |
| active icon | The icon shown while that navigation item is active | selected icon, current icon |
| side panel | The place beside the page that the assistant or a record's discussion takes, one at a time, and that stays open across visits | drawer, sidebar |
| plugin | A package that adds resources, pages, assets or settings to the panels that install it | extension, add-on |
| renderer | The frontend that draws a panel's schema | theme, UI |
| theme | What a panel's renderer looks like: a package's stylesheet that `theme_preset` or `ThemePreset` layers over the renderer's, or the application's compiled stylesheet that `theme` or `Theme` loads in its place. It has no component, script or markup | skin, template, style, renderer |
| theme contract | The design tokens that a packaged theme may set and the CSS hooks that its rules may select, under one version, which the theme declares | theme API, theme schema |
| icon set | A package's or the application's drawings of custom icons, whose names start with its ID, with the icon that it gives each icon alias: an `IconSet` that `icon_set` adds in Rust, and the `IconSet` that Go's `NewIconSet` returns and `Panel.IconSet` adds. It has no component, script or markup | icon pack, icon library, icon theme |
| icon alias | A place where the panel shows an icon of its own, which a panel's `icons` and its icon sets give an icon | icon key, icon slot |
| form defaults | Panel choices for trimming, picker seconds and live validation that fields can override | form config, field defaults |

### What the builders declare

| Term | Meaning | Never |
|---|---|---|
| component | A node in a form or infolist | widget, element, control |
| field | A component that edits a model column or an input member | input, control, column |
| layout | A component that places other components, such as a grid or section | container, wrapper, panel |
| content component | Fixed content in a form, such as a callout | static field, decoration |
| entry | A read-only presentation of a record value in a form or infolist | display field, cell |
| infolist | The entries and layouts of a record's View page | detail view, show page |
| column | A value a table shows for each record | field, cell, attribute |
| table column | A heading and presentation settings in a repeater or repeatable entry, declared with `TableColumn` | repeater column |
| model column | A typed model member such as `Post::title` or a pointer to a probe field such as `&p.Title` | attribute, property, key |
| probe | The zero value whose field addresses identify model columns or input members in Go | template, dummy, instance |
| filter | A table control that narrows the matching records | scope, condition |
| tab | A preset restriction on a table's records, with its badge | view, filter |
| saved view | A named list query and column layout a user keeps | preset, tab |
| lens | Another list of a resource's records at `{resource}/lenses/{lens}`, with its own table and query | view, report, segment |
| relation manager | A declaration for records related to an owner. Its title supplies the tab label. Model labels name one or several related records | related resource, relation tab |
| action | A typed operation with authorization, input, handler and result | command, button |
| trigger | The button, link or menu item that starts an action | action |
| destructive | An action that deletes, detaches or dissociates records and asks for confirmation | dangerous, danger |
| widget | A stats, chart, table or custom block on a dashboard or resource page | card, component, panel |
| render hook | A named place where the layout draws a host component | slot, lifecycle hook |

### Data and its states

| Term | Meaning | Never |
|---|---|---|
| model | The application's data type | entity, table |
| record | One stored model instance or record store item | row, entity, object |
| row | What the table draws for a record, or a value from a table source | record, line |
| attribute | The stored value of a model column in page props | field, property |
| value | A typed value of a model column or input member | state, data |
| state | What the field holds in the browser and sends as JSON | value, model |
| input | The struct filled by an action modal, extra resource fields, a filter form or the options of an export or an import | form data, payload, params |
| form data | Typed form values read or changed by a resource hook. Rust tests build the same `FormData<M>` | form state, input type |
| item | One element of a repeater, builder or repeatable entry | record, row, entry |
| default | The starting state for a field on Create | placeholder, initial value |
| relative date | The reference point for a picker comparison, today or the current instant | calendar day, deadline |
| length of time | How long a setting waits, polls, keeps or lasts, as a typed value that carries its unit | interval in seconds, timeout number |
| operation | What the form does with the record, Create, Edit or View | context, mode, page |
| write | A create, update, delete or action run that changes a record | save, mutation |
| replaced write | The resource or action supplies the write inside the resource's usual write path | override, custom write |
| version | The record version a write carries to detect a stale save | revision, lock |
| join row | The row linking two records through a many-to-many relation | pivot, pivot row, link |
| related value | A field's value that rows outside the record's own hold, which a save writes in its transaction: a belongs-to-many field's links, a has-many repeater's items, a layout's related record, a join row or a plugin's rows. A plugin's own is a `RelatedValue<M>` that `CustomField::related` takes in Rust, and a `form.RelatedValue[M, V]` that `form.NewRelatedCustomField` takes in Go | relation field, virtual field, extra input |
| origin | Where a write came from, such as a panel page, an MCP client, the HTTP API or the assistant | source, channel, client |

### Secrets

| Term | Meaning | Never |
|---|---|---|
| secret | Text that a form takes and never shows back, such as a payment gateway's key: `halogen::form::Secret` in Rust and `form.Secret` in Go, a member of an input or of a page store's data. Every field over one is a password field, and its debug output is redacted | sensitive value, masked field, encrypted field |
| password field | A field whose value no page sends to the browser, which a blank input leaves as it was and the activity log stores as `[redacted]`: a text input after `password()` or `Password()`, and every field over a secret | masked input, hidden field, secret field |
| encrypted column | A model column that the database stores encrypted with the application's key and that never serializes: the framework's `laravel::crypt::Encrypted<T>` in Rust and `crypt.Encrypted[T]` in Go. It takes no field, so a page store or an action's handler writes it from a secret | secret, encrypted field |

A secret is plain text in memory and in JSON, and whatever keeps it decides how: a store that writes one to the database encrypts it there. A model's secret stays an encrypted column, and a table source's row holds no secret, since the lists, the API, MCP and the assistant read its rows. A secret is made, read and tested with `Secret::new`, `expose` and `is_empty` in Rust, and `form.NewSecret`, `Expose` and `IsZero` in Go.

### Rules and decisions

| Term | Meaning | Never |
|---|---|---|
| expression | A calculation over form state evaluated by both browser and server | condition, predicate, rule, closure |
| callback | A closure or function the server runs | expression, handler |
| hook | A callback named for its moment, such as `before_create` | listener, event |
| rule | A Laravel validation rule | expression, constraint, check |
| ability | A policy method deciding one operation | permission, role, gate |
| policy | The type whose abilities govern access to records | guard, ACL |
| query | A database query a callback can narrow | scope, filter |
| scope | The resource restriction every read and write observes | query, filter, tenant |
| boot check | A declaration check at startup. Rust panics and Go returns joined errors from `Register` | request validation, assertion |

### The assistant

| Term | Meaning | Never |
|---|---|---|
| assistant | The panel's own AI, which acts as the signed-in user | chat, bot, agent, copilot |
| provider | The service that runs the model | driver, vendor, LLM |
| conversation | A user's messages with the assistant, in one panel and tenant | chat, thread, session |
| run | The work that one message starts, until it answers, asks or stops | turn, job |
| step | One call of the model in a run, with the tools that it called | iteration |
| tool | An operation that an AI may call, through any interface | function, command |
| proposal | A write that the assistant asks to make, with its records and values frozen | request, pending call |
| approval | The user's yes to a proposal. A confirmation is the panel's own question before an action | confirmation, consent |
| shared context | What the user shares of the page with a message | attachment, grounding |
| screen | A page that the assistant composed and a user may keep | report, view, dashboard |
| part | One block of a screen | widget, card |

A resource's AI access is what `fn ai()` or `AI` opens to the tools: its reads, its writes, its actions and the columns that it keeps out. The tools reach a record through the same gates in the assistant and in the MCP server.

### The wire and the frontend

| Term | Meaning | Never |
|---|---|---|
| wire | Everything exchanged by the backend and renderer, including queries, flash and broadcasts | API, payload |
| contract | The JSON Schema documents under `contract/v1` describing the wire | types, API |
| schema | The versioned JSON the builders emit and the renderer draws | config, payload, layout |
| JSON Schema | A document describing allowed JSON, such as the result of `json_schema` for a field | renderer schema |
| props | A page's Inertia props or a host component's properties | state, payload |
| page component | An Inertia component name from `PageComponent` | template, view, route name |
| catalog | Messages by key in a panel's locale | translations, lang file, dictionary |
| label | Words, or a catalog's key read in the request's locale, that name or explain something on a page | title, caption, name |
| toast | A transient message flashed in the `toasts` array | notification, alert, flash |
| notification | A message presented by a toast or the panel bell | toast, alert |
| design token | A CSS custom property that the theme contract names, such as `--radius`, which every renderer reads | variable, theme setting |
| CSS hook | A `data-halogen-*` attribute that names a part of the panel or its state for a stylesheet | render hook, selector, class |
| custom element | A web component hosted through the shared property and event contract | widget, plugin |
| control | What a renderer draws for a person to press, type into or navigate | field, widget, input |

## The setter grammar

Name each setter by the argument it takes. Keep fixed values, server callbacks and expressions separate so callers can tell where each runs.

| Rust | Go | Meaning |
|---|---|---|
| `x(value)` | `X(value)` | Fixed data, as in `max_length(120)` |
| `x()` | `X()` | Enable a setting, as in `searchable()` |
| `without_x()` | `WithoutX()` | Turn off a default, as in `without_grammarly()` |
| `x_on(operation)` | `XOn(operation)` | Apply on the server for an operation, as in `hidden_on(Operation::Edit)` |
| `x_when(expression)` | `XWhen(expression)` | Evaluate against form state in the browser and on the server, as in `visible_when` |
| `x_with(closure)` | `XFunc(function)` | Run on the server, as in `label_with`, `default_with`, `query_with` and `provider_with` |
| `x_with_options(closure)` | `XOptionsFunc(function)` | Run on the server with the options that the dialog of an export or an import collected, which the closure takes last, as in `state_with_options` |
| `x_for(ability)` | `XFor(ability)` | Ask a policy on the server, as in `visible_for` and `share_screens_for` |
| `x_from(size)` | `XFrom(size)` | Apply from a container width upwards, as in `visible_from` |

Flags take no boolean argument. Where panel defaults control a field, offer both choices, as in `trim()` and `without_trim()`. Use an enum for a choice among several values. Macro arguments can carry literal booleans.

Follow [the contract](../../../../contract/README.md) for schema booleans. Use the setter's word in camelCase, omit the default and spell opt-outs `withoutX`. A repeater sends `withoutReordering` to prevent moves. A table sends `reorderable` to allow them. Use `openUrlInNewTab` for `open_url_in_new_tab` and `OpenURLInNewTab`. Reserve predicate prefixes for questions in code and state in page props such as `canCreate`. A select restricts choices across repeater items with `distinct_sibling_options()` or `DistinctSiblingOptions()`, which sends `distinctSiblingOptions`.

### What an argument takes

- **Shown words take a label.** Every setter whose argument the renderer shows as text takes `impl Into<Label>` in Rust and a type parameter `T i18n.Words` in Go: words, or a catalog's key read in the request's locale. That covers labels, headings, descriptions, placeholders, helper text, hints, tooltips, prefixes, suffixes, messages, modal texts and the assistant's suggestions. A text that may also be Markdown takes `impl Into<form::Text>` in Rust and `string`, `form.Markdown(..)` or an `i18n.Label` in Go. Store the label and resolve it when the request's schema is built.
- **Words for a model stay strings.** What only the provider reads, as the assistant's `instructions` and a resource's AI `description`, takes `impl Into<String>` or `string`, since the user never sees it in their locale.
- **Data and identities stay strings.** Values that come from records or options, storage names, URLs, CSS lengths and formats take `impl Into<String>` or `string`. A layout's constructor, such as a tab's, takes plain words because they give the component its key.
- **Lengths of time take a length of time.** Rust takes `impl Into<laravel::time::ZonedDateTimeArithmetic>`, which a `Span` such as `30.days()` or a `std::time::Duration` gives, as the framework's own setters do. Go takes `time.Duration`. The setter's name carries no unit, so it is `code_expiry` and `retention`, never `code_expiry_minutes`.
- **Other units stay in the parameter.** `min_size`, `max_size` and `file_attachments_max_size` take kilobytes, as do `MinSize`, `MaxSize` and `FileAttachmentsMaxSize`. `daily_token_budget` takes tokens.
- **Additive settings add.** A setting that collects values, such as a panel's Content Security Policy, its navigation groups or its plugins' assets, adds with each call and never hands the caller the whole collection. `content_security_policy(directive, sources)` and `ContentSecurityPolicy(directive, sources...)` allow sources; `content_security_policy_report_to` and `_report_to_panel` each set one value, which a plugin can't change after the host.
- **Only the host loosens security.** A setting that weakens the panel or sends its data out, such as `guest_access`, `without_session_lock` or `assistant`, fails the boot when a plugin sets it, whatever the host set. A new one calls `BootChecks::host_only` in Rust and `bootChecks.hostOnly` in Go.

### Methods and types

- Construct with `new` or a name describing the source, such as `computed`, `relationship`, `related`, `join_row` or `with_relations`. Only Rust constructors start with `with_`. Use verbs for operations such as `set_version` and `apply_defaults`.
- Name getters for their results. Predicates start with `is_`, `has_`, `can_` or `should_` in Rust and `Is`, `Has`, `Can` or `Should` in Go. A comparison can be a verb such as `contains`. Map access can use `get` or `Get`. Rust's `FormData::insert` mutates borrowed data and `set` chains on owned data.
- Name hooks for their moment with `on_`, `before_` or `after_` and `On`, `Before` or `After`. Keep `mutate_before_save` for the change before a save. A state formatter uses `format_state_with` or `FormatStateFunc`.
- Name a replaced write for the write. Resources use `create_record`, `save_record` and `delete_record`. Individual actions take `create_with`, `save_with` or `delete_with`.
- Keep Laravel validation names, including `required_if`, `required_with`, `starts_with` and `unique_where`. Here `with` names the rule. In a test kit or catalog, a suffix can name extra arguments, as in `export_with` and `message_with`. A select filter offers an empty choice with `empty_option()` or `EmptyOption()`.
- Declare a page, cluster or navigation item through one set of names. A Rust page or cluster has `title()`, `navigation_label()` and `navigation_group()`, which return a `Label` or an `Option<Label>` since a label can't be a constant, beside the constants `SLUG`, `NAVIGATION_ICON` and `NAVIGATION_SORT`. Go's `Title`, `NavigationLabel`, `NavigationGroup`, `NavigationIcon` and `NavigationSort` take the same values.
- A tool's name is kebab-case, as `list-records` and `suggest-edits`, the same in every interface.

## Where Go's shape differs

Keep the same concept when a language requires a different declaration. Go checks probe addresses and declarations at boot where Rust checks typed paths and trait bounds at compile time.

| Concept | Rust | Go and reason |
|---|---|---|
| Constructors | `TextInput::new`, `TextColumn::count`, `TextEntry::computed` | `form.NewTextInput`, `table.NewCountTextColumn`, `entries.NewComputedTextEntry`. The constructor and type share a namespace. Use `New` for a package's principal type, as in `form.New`, `table.New`, `entries.New` and `assistant.New` |
| Package names | `NavigationItem`, `NavigationGroup`, `form::FormActions`, `table::CollapsiblePanel` | `navigation.Item`, `navigation.Group`, `form.Actions`, `table.Panel`. The package supplies the context. Use `imports` because `import` is reserved |
| Case and enums | `UrlAction`, `Operation::Edit`, `form::Date` | `URLAction`, `schema.OperationEdit`, `form.RelativeDate`. Keep initialisms together, prefix constants with their type and distinguish a relative date from Laravel's `date.Date`. Wire enums live in `schema` |
| Comparisons | An expression's `gt`, `gte`, `lt` and `lte`, as in `field(Order::total).gt(100)`, take a value or another field. A text input's `gt`, `gte`, `lt` and `lte` are Laravel's `gt:field` rules and take another field, as in `TextInput::new(Product::price).gt(Product::cost)` | An expression's `GT`, `GTE`, `LT` and `LTE`, as in `form.Field(&o.Total).GT(100)`, take a value, and `GTField`, `GTEField`, `LTField` and `LTEField` another field, since Go can't tell the two apart by type. A text input's `GT`, `GTE`, `LT` and `LTE` take another field, as in `form.NewTextInput(&p.Price).GT(&p.Cost)` |
| Model column | `TextInput::new(Product::name)` | `form.NewTextInput(&p.Name)` uses the model probe because Go has no typed column paths |
| Column outside a probe | `item_label(Speaker::name)`, `exists_in_where` | `ItemLabel`, `RecordTitleAttribute`, `ExistsIn`, `ExistsInWhere`, `UniqueIn` and `UniqueInWhere` receive a function such as `func(p *Product) *string { return &p.Name }` so the builder can supply the probe |
| Related column | `TextColumn::relationship(Order::customer, Customer::name)` | `table.NewRelationshipTextColumn(&o.Customer, "name")` checks the related name at boot because the relation is nil on a probe. Entries and relationship select filters do the same. `table.NewRelatedSearch` pairs a relation with a search column |
| Related value | `impl RelatedValue<M>` with `type Value`, and defaults for `check`, which takes the record that an edit changes, `version`, `problems`, `SEARCHES`, `search` and `labels`. `CustomField::related(name, props, value)`, `CustomColumn::related(name, props, value)`, `TextColumn::related(name, value)`, `TextEntry::related::<R>(name)` and `CustomEntry::related::<R, M>(name, props)` take the field's name as a string, since no model column names it | `form.RelatedValue[M, V]` has `Load` and `Save` alone, since an interface has no default methods: `form.RelatedChecker[M, V]` adds `Check`, with the record that an edit changes, `form.RelatedVersioner[V]` adds `Version`, `form.RelatedSearcher` adds `Search` and `Labels`, and a `Problems() []string` method is optional. `form.NewRelatedCustomField[M](&p.Field, component, value)`, `entries.NewRelatedTextEntry(&p.Field)` and `entries.NewRelatedCustomEntry(&p.Field, component)` take a probe field tagged `db:"-"` with a json name. `table.NewRelatedTextColumn[M, V](name, value)` and `table.NewRelatedCustomColumn[M, V](name, component, value)` name their type arguments, which Go can't infer from a value's methods |
| Relation manager | A typed relationship, a `title` argument and table setters `model_label` and `plural_model_label` | `NewRelationManager` takes a slice field and `NewHasOneRelationManager` a pointer field. `Title` names the tab. The registered related resource supplies model labels |
| List table headers | `form::TableColumn` and `entries::TableColumn` | `form.NewTableColumn` and `entries.NewTableColumn` return the type in the corresponding package |
| Nested data | Derived input keys and block variants | `Schema[I]`, `Simple[I]` and `form.NewBuilderBlock[B]` use probes over plain structs. A string names each block. Repeatable entries and filter forms also receive probes |
| Options | `HasOptions` and `enum_options` | `EnumOptions` takes the constants implementing `form.Labeled[T]` explicitly and reads `Label()` because Go has no derive. `Label()` returns words or an `i18n.Label`, as a setter of shown words takes `T i18n.Words`, and Go infers `T` from the method. `form.Option` pairs a value with its label, words or an `i18n.Label`, as Rust's `options` pairs take `impl Into<Label>`. A function that finds options for a request returns `schema.SelectOption` values in words, as Rust's closures return `Into<String>` labels |
| Typed group names | A `HasLabel` enum converts into a `Label`, as in `NavigationGroup::new(Department::Sales)` | A constant or a catalog's label names the group, as in `NavigationGroup(sales)`, since Go has no conversion trait |
| Pairs | Tuples in `colors`, `labels`, `icons` and `floating_toolbars` | `table.ValueColor`, `table.ValueLabel` and `table.ValueIcon` build pairs with an `any` value. `table.ValueLabel` takes words or an `i18n.Label` and returns an `i18n.ValueLabel`, which a request reads in its locale. `FloatingToolbar` takes one node per call because Go has no tuples |
| Choices with data | `Is::Above(100)`, `Sort::asc`, `Sort::named` | `table.IsAbove(100)` constructs a constraint value. `table.NewSort` and `table.NewNamedSort` take an explicit direction. Go constants cannot carry arguments |
| One setting with two shapes | `columns`, `column_span` and `toolbar_buttons` accept conversions | Go names both shapes, `Columns` and `ResponsiveColumns`, `ColumnSpan` and `ResponsiveColumnSpan`, `ToolbarButtons` and `ToolbarItems`. Both languages use `from` or `From` on a responsive value |
| Callbacks | `_with` takes a server closure or configures a builder | `Func` runs on the server. Pass configured builders directly, as in `RecordActions`. A callback doing I/O or reading the request takes `ctx context.Context` first and returns an error. A pure formatter needs neither |
| Query closures | `Tab::query_with`, `TernaryFilter::query(..).query_with`, `QueryFilter::new(..).query_with`, `CustomFilter::new(..).query_with`, `Sort::named(..).query_with` and `Table::search_with`. Each closure takes the model's query first | `QueryFunc` on a tab, ternary filter, query filter, custom filter, select filter or named sort, and `SearchFunc` on a table. A filter whose form collects an input passes the input to its function last |
| Action | `add::<Publish>()`, `call_action::<Publish>()` | `action.NewRecordAction(Publish{})` infers types from the value's methods. The interfaces are `action.Record`, `action.Bulk`, `action.Form`, `action.Resource` and `action.Page`. A reference to an action already offered takes its type, as in `SuffixAction[Publish]()` |
| AI access | `fn ai() -> AiAccess<Self>` of `ResourceHooks`, as `AiAccess::read().update().without_fields([Post::fee])` | `AI(func(p *models.Post) *ai.Access)` on the resource, as `ai.NewReadAccess().Update().WithoutFields(&p.Fee)`, so that the probe names the columns |
| The assistant's widgets | `widget::<PostsPerWeek>()`, by type | `Widgets(halogenwidgets.New(widgets.PostsPerWeek{}))`, the values that a dashboard takes, since a Go widget is a value |
| Table assertions | `assert_can_see_table_records`, `assert_record_action_has_url(&action, key, url)` on the page a test reads | `halogentest.ReadList(t, response)` and `ReadRelationManager(t, response, relation)` return values that share one set of chained assertions, such as `AssertCanSeeTableRecords(58)` and `AssertRecordActionHasURL(58, "preview", url)`. A record page's header keeps its package functions, such as `halogentest.AssertRecordActionHasURL(t, page, "preview", url)`. A key is any value that names a record |
| Section actions | `InfolistActions` groups record actions and URLs | `entries.HeaderAction` and `entries.HeaderURLAction` distinguish record actions on the shared `form.Section` from form actions |
| Resource reference | `resource::<PostResource>()` | Go passes the registered resource value to `Resources` and `NavigationParentItem` because resources are values |
| Panel-wide actions | `handle` and `authorize` receive `&dyn ResourceIdentity<U>`. Read the resource slug with `resource.slug()` | `Handle` and `Authorize` receive `slug string`. Package `action` can identify the resource without importing the panel package. Record and bulk handlers also receive the record's route key |
| Search results | `search_results_with` makes `option_label_with` available | The boot check pairs `SearchResultsFunc` with `OptionLabelsFunc` for the selected values. `OptionLabelFunc` labels one related record |
| Host component | A component type carries its name and props | Register the component name and pass props to `NewRenderHook`, `NewCustomEntry` or `EmptyState`. Check props with `halogentest.AssertCustomProps` against the host's JSON Schema |
| Page declarations | `impl halogen::PanelPage` declares every page's user, slug, cluster, title and navigation, `impl halogen::CustomPage` adds a custom page's component and props, and `#[halogen::page]` goes on `impl halogen::Page` or `impl halogen::RecordPage` | A page is a value: `NewPage`, `NewCustomPage` and `NewDashboard` take what Rust's traits declare, and setters take the rest. `NewCustomPage` takes a `CustomPageDefinition` and returns a `*CustomPage` with the registration settings for one panel |
| Rich editor extension | `RichEditorExtension` supplies associated constants | `richcontent.Extension` holds the name, elements, nodes and marks as a value because Go has no associated constants |
