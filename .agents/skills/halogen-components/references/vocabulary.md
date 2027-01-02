# Halogen's vocabulary and setter grammar

Use the same term in a declaration, on the wire, in tests and in the docs. Take Filament concepts from Filament 6.x and framework concepts from Laravel. Follow the Rust API Guidelines and Laravel Rust in the Rust implementation, and Effective Go and Laravel Go in the Go implementation. Both `label_with` and `LabelFunc` give the renderer a `label`.

## Terms

### Halogen and its languages

| Term | Meaning | Never |
|---|---|---|
| Halogen | Open-source admin panels for Laravel, in each language that Laravel ships: Laravel Rust, Laravel Go and Laravel PHP (D85) | Rust admin panel, Go admin panel, PHP admin panel |
| language | One of Laravel's languages that Halogen ships for. A data key, a parameter or a control that picks one is `language`, with the values `rust`, `go` and `php` | edition, flavor, port |
| implementation | One language's code of Halogen, in contributor text: "the Rust implementation", "each implementation". User text says "Halogen for Laravel Rust", or "in Rust" once the context is set | edition, port, SDK, adapter |

Retire `edition`. A Rust reader takes it for the `edition` of `Cargo.toml`, and no product that spans languages calls one language's code an edition. It stays only in `edition = "2024"` and in The Forge's newsletter editions. Code that names each language reads one list, so that a language joins as an entry.

### The panel and its parts

| Term | Meaning | Never |
|---|---|---|
| panel | An area of an application with its own path, access rule, renderer, resources and pages | app, admin, backend, site |
| panel ID | The identity given by a Rust `PanelId` type or the ID passed to Go's `halogen.NewPanel` | panel name, panel string |
| panel user | Anyone who signs in to the panel, whatever their role | admin, member, account |
| tenant | The publication, team or store under which a panel user works | organization, workspace, account |
| ownership | The link from a record to its tenant through a column, a parent or a join table, described by Rust's `tenancy::Ownership` | owner type, scope |
| resource | A list, form and record pages declared over a model or a record store | model admin, CRUD, entity |
| resource slug | The resource's path in the panel, such as `posts`, also used to identify it in panel-wide actions | model name, resource ID, table name |
| registration | One resource or page as configured in a panel. Two registrations of one resource can have different tables and list headers | instance name, resource type |
| page | What the panel serves through Inertia at a URL, including resource pages, record pages, schema pages, custom pages, dashboards and screens | view, route |
| cluster | Resources and pages that share a path prefix, a navigation item and a sub-navigation | group, module |
| navigation item | A destination in the sidebar, top bar or sub-navigation | menu item, link |
| navigation group | Items grouped by their label's English text | section, category, menu |
| navigation parent | A resource or page whose navigation item holds another item | parent resource, group |
| navigation badge | A count or label beside a navigation item. Live badges share the panel's navigation channel within a tenant | counter, pill |
| active icon | The icon shown while a navigation item is active | selected icon, current icon |
| side panel | The space beside the page that the assistant and a record's discussion use one at a time across visits | drawer, sidebar |
| plugin | A package that adds resources, pages, assets or settings to a panel | extension, add-on |
| placement | Where a plugin files its pages and resources, in a cluster or a navigation group | location, category |
| renderer | The frontend that draws the panel's schema | theme, UI |
| theme | A stylesheet layered over the renderer's with `theme_preset` or `ThemePreset`, or loaded in its place with `theme` or `Theme`. It carries no components, scripts or markup | skin, template, style, renderer |
| theme contract | The versioned set of design tokens a packaged theme may set and CSS hooks it may select | theme API, theme schema |
| icon set | An `IconSet` with drawings of custom icons named under its ID and assignments to icon aliases. It needs no component, script or markup | icon pack, icon library, icon theme |
| icon alias | A place where the panel draws an icon chosen by the panel or an icon set | icon key, icon slot |
| environment indicator | The badge and the line along the top of the window that name the application's environment | environment banner, ribbon |
| form defaults | The panel's choices for trimming, picker seconds and live validation that fields can override | form config, field defaults |

### What the builders declare

| Term | Meaning | Never |
|---|---|---|
| component | A node in a form or an infolist | widget, element, control |
| field | A component that edits a model column, an input member or a related value | input, control, column |
| layout | A component that places other components, such as a grid or section | container, wrapper, panel |
| content component | Fixed content such as a callout in a form | static field, decoration |
| entry | A read-only presentation of a record's value in a form or infolist | display field, cell |
| infolist | The entries and layouts on a record's View page | detail view, show page |
| column | A value a table shows for each record | field, cell, attribute |
| table column | A heading and presentation in a repeater or repeatable entry, declared with `TableColumn` | repeater column |
| model column | A typed model member such as `Post::title` or a pointer to a probe's field such as `&p.Title`. In PHP, a property read from `Columns`, such as `$post->title` | attribute, property, key |
| probe | The zero value whose field addresses identify Go model columns or input members | template, dummy, instance |
| option group | A heading and the choices under it in a select or checkbox list | category, section |
| suggested tag | A tag that a tags input offers, from its `suggestions` or a related value's search. Any other is a new tag, which the input takes unless `without_new_tags` or `new_tags_for` says otherwise | custom value, free tag, option |
| filter | A table control that narrows the matching records | condition |
| tab | A preset restriction of the table's records, with its badge | view, filter |
| saved view | A list query and column layout a user keeps under a name | preset, tab |
| dashboard layout | The order, the widths and the choice of a dashboard's widgets that one user keeps. Always both words, since a layout alone is the panel's or a form's | arrangement, customization, layout |
| layout | How a list draws its records: rows, cards, a board, a calendar or a planner | view, mode, display |
| board | A layout with a column of cards for each value of an enum or each related record | kanban, pipeline |
| tree | A table whose rows stand under their parents, records of the same list | hierarchy, nested set, outline |
| calendar | A layout that places records on the days and hours they take | schedule, timeline |
| layout color | The color that a calendar or a planner gives one record, in place of its own. A row's tint, which a board's card takes too, is the record color | event color, category color |
| planner | A layout with a row for each related record, such as a room, over the hours of a day or the days of a week or a month | scheduler, timeline, resource view |
| unavailable time | A stretch that a planner's row isn't free, which it shades and which refuses nothing | blocked time, busy slot |
| lens | Another list at `{resource}/lenses/{lens}` with its own table and query | view, report, segment |
| summary | A column's result over a page, a group or the whole list, also shown under cards and in a table widget's footer | footer row, subtotal |
| icon counts | The number of records for each value an icon column draws, beside the total count | icon badges, icon totals |
| card image | The image that leads a record's card on a narrow screen | avatar, thumbnail slot |
| relation manager | A table of records related to an owner. Its title labels the tab and its model labels name one or several related records | related resource, relation tab |
| nested resource | A resource with its own pages under one parent's URL | child manager, relation tab |
| resource without pages | A resource that declares no form and no table, which the HTTP API, the MCP server and the application's code reach through its own representation and input | headless resource, API-only resource |
| action | A typed operation with authorization, input, a handler and a result | command, button |
| trigger | A button, link or menu item that starts an action | action |
| destructive | An action that deletes, detaches or dissociates records and asks for confirmation | dangerous, danger |
| action change | A change the action reports to the activity log beyond the record's own columns | diff, patch |
| widget | A stats, chart, table or custom block on a dashboard or a resource page | card, component, panel |
| partition | Chart groups drawn from a column's values. A partition over options keeps their order and counts absent choices as zero | breakdown, series |
| render hook | A named place in the layout for a host component | slot, lifecycle hook |

### Data and its states

| Term | Meaning | Never |
|---|---|---|
| model | The application's data type | entity, table |
| record | One stored model instance or one item of a record store | row, entity, object |
| row | What the table draws for a record, or one value of a table source | record, line |
| attribute | A model column's stored value in page props | field, property |
| value | The typed contents of a model column or input member | state, data |
| state | What a field holds in the browser and sends as JSON | value, model |
| input | The struct filled by a modal, extra fields, a filter form or export or import options | form data, payload, params |
| form data | Typed values that resource hooks read or change. Rust tests build the same `FormData<M>` | form state, input type |
| item | One element of a repeater, builder or repeatable entry | record, row, entry |
| default | A field's starting state on Create | placeholder, initial value |
| relative date | A picker's comparison point, either today or the current instant | calendar day, deadline |
| time of day | A clock reading without a date or time zone, such as a programme slot's start | timestamp, duration |
| length of time | How long a setting waits, polls, keeps or lasts, with its unit in the value | interval in seconds, timeout number |
| operation | What a form does with a record, one of Create, Edit and View | context, mode, page |
| write | A create, update, delete or action run that changes a record | save, mutation |
| save button | A button beside a form's own save, which saves the form with some of its fields set | submit action, form action |
| replaced write | A model operation supplied by a resource or action inside the resource's write path | override, custom write |
| version | What a write carries to detect a stale record | revision, lock |
| join row | The row linking two records in a many-to-many relation | pivot, pivot row, link |
| related value | A field value stored outside the record and saved in its transaction. It can hold links, a repeater's records, a layout's related record, join rows or a plugin's rows | relation field, virtual field, extra input |
| webhook | An address that the Webhooks plugin sends events to, with its secret. `Endpoint` in code | subscription, hook |
| delivery | One event sent to one webhook, with its tries | message, webhook call |
| received call | A call that the application received from a sender | incoming webhook, webhook |
| signature | What the Signature plugin keeps of a record: a picture, drawn or typed, with the signer's name, the statement and the time. It doesn't prove who signed | digital signature, e-signature, autograph |
| signer | The person who signs, by the name that they typed. The user who is signed in on the device collects the signature | signatory, signee |
| origin | Where a write came from, such as a panel page, an MCP client, the HTTP API or the assistant | source, channel, client |

### Secrets

| Term | Meaning | Never |
|---|---|---|
| secret | Plain text in an input or page store's data, typed as `halogen::form::Secret` or `form.Secret`, with redacted debug output | sensitive value, masked field, encrypted field |
| password field | A text input with `password()` or `Password()`, or any field over a secret. Pages omit the value, blank input keeps it and the activity log records `[redacted]` | masked input, hidden field, secret field |
| encrypted column | A model column encrypted with the application key, typed as `laravel::crypt::Encrypted<T>` or `crypt.Encrypted[T]`. It never serializes and takes no field | secret, encrypted field |

A secret stays plain text in memory and JSON. A page store or action handler encrypts it for storage. Keep secrets out of table source rows, which lists, the API, MCP and the assistant read. Construct, read and test a secret with `Secret::new`, `expose` and `is_empty` or `form.NewSecret`, `Expose` and `IsZero`.

### Rules and decisions

| Term | Meaning | Never |
|---|---|---|
| expression | A calculation over form state that both browser and server evaluate | condition, predicate, rule, closure |
| callback | A closure or function the server runs | expression, handler |
| hook | A callback named for its moment, such as `before_create` | listener, event |
| rule | A Laravel validation rule | expression, constraint, check |
| ability | A check for one operation, such as an action's `authorize`. A role can grant a named ability. An unnamed function runs as written | permission, role, gate |
| ability name | A declared `Owner::method`, such as `ProductPolicy::view_cost`. The owner starts with a letter and the method uses snake case in every implementation | permission name, function name, key |
| grant hook | What the panel asks before a named access check. Restrictions such as `required_for` and `read_only_for` stay with the policy | policy override, role check |
| policy | The type whose abilities govern access to records | guard, ACL |
| query | A database query a callback can narrow | filter |
| scope | The restriction every read and write of a resource keeps. As a setter, a function over the model's query alone, in the framework's own scope shape | filter, tenant |
| boot check | A check of declarations at startup. Rust panics and Go's `Register` returns the joined problems | request validation, assertion |

### Locales

| Term | Meaning | Never |
|---|---|---|
| interface locale | The language of the panel's controls and messages. Core supplies English (`en`) and Vietnamese (`vi`) | content locale, region |
| catalog | Messages indexed by key for each locale the catalog supplies | translations, lang file, dictionary |
| community language | A language whose words the community keeps in `lang`, which `halogen:lang` copies into an application's file. English and Vietnamese are the official ones | unofficial language, language pack |
| label | English words, read in the request's locale | title, caption, name |
| preferred locale | The recipient's language for a database or broadcast notification | sender's locale, content locale |
| content locale | The language a user reads or edits a record's translated values in, selected by `?locale=vi` for Vietnamese | interface locale, panel language |
| translation driver | The implementation that reads, sets and forgets translations on the record and declares its fallback locale | catalog, translator |
| fallback locale | The language that supplies a missing translation. The record's `$locales` identifies values shown from it | default language, interface locale |

### The assistant

| Term | Meaning | Never |
|---|---|---|
| AI access | What a resource opens to the assistant and MCP clients through `fn ai()` or `AI`: nothing until it, or the host, says so | API access, policy |
| assistant | The panel's AI acting as the signed-in user | chat, bot, agent, copilot |
| provider | The service that runs the model | driver, vendor, LLM |
| conversation | A user's messages with the assistant under one panel and tenant | chat, thread, session |
| run | Work started by one message until it answers, asks or stops | turn, job |
| step | One call to the model and the tools it called | iteration |
| tool | An operation AI may call through an interface | function, command |
| action tool | An action exposed with its own description or input for the model | modal, handler |
| proposal | A write the assistant asks to make with the records, versions and values fixed | request, pending call |
| approval | A user's yes to a proposal. Confirmation is the panel's question before an action | confirmation, consent |
| shared context | What a user shares of a record, list, selection or form with a message | attachment, grounding |
| screen | A page composed by the assistant that a user can save as queries. Each viewer's access governs the results | report, view, dashboard |
| part | One block of a screen | widget, card |

### The wire and the frontend

| Term | Meaning | Never |
|---|---|---|
| wire | Everything the backend and renderer exchange, including queries, flash and broadcasts | API, payload |
| contract | The JSON Schema documents under `contract/v1` describing the wire | types, API |
| schema | Versioned JSON the builders emit and the renderer draws | config, payload, layout |
| JSON Schema | A document describing allowed JSON, such as what `json_schema` returns for a field | renderer schema |
| props | A page's Inertia props or a host component's properties | state, payload |
| page component | An Inertia component name from `PageComponent` | template, view, route name |
| toast | A transient message flashed in the `toasts` array | notification, alert, flash |
| notification | A message presented by a toast or the panel's bell | toast, alert |
| design token | A CSS custom property named by the theme contract and read by every renderer, such as `--radius` | variable, theme setting |
| CSS hook | A `data-halogen-*` attribute identifying a panel part or state for a stylesheet | render hook, selector, class |
| custom element | A web component hosted through the shared property and event contract | widget, plugin |
| control | What a renderer draws for a person to press, type into or navigate | field, widget, input |

## The setter grammar

Name the setter for what it takes. A caller should be able to tell where a rule runs.

| Rust | Go | PHP | Meaning |
|---|---|---|---|
| `x(value)` | `X(value)` | `x($value)` | Sets fixed data, as in `max_length(120)` |
| `x()` | `X()` | `x()` | Turns a setting on, as in `searchable()` |
| `without_x()` | `WithoutX()` | `withoutX()` | Turns a default off, as in `without_grammarly()` and `without_new_tags()` |
| `x_on(operation)` | `XOn(operation)` | `xOn($operation)` | Applies on the server for an `Operation`, as in `hidden_on(Operation::Edit)` |
| `x_when(expression)` | `XWhen(expression)` | `xWhen($expression)` | Evaluates form state in the browser and on the server, as in `visible_when` |
| `x_with(closure)` | `XFunc(function)` | `xUsing($closure)` | Runs on the server, as in `label_with`, `default_with`, `query_with` and `provider_with`. `scope` is the exception: it takes a scope of the model as the framework writes one |
| `x_with_options(closure)` | `XOptionsFunc(function)` | `xWithOptionsUsing($closure)` | Passes export or import dialog options last, as in `state_with_options` and `StateOptionsFunc` |
| `x_for(ability)` | `XFor(ability)` | `xFor('ability')` | Asks a plain or named ability on the server, as in `visible_for(ability!(ProductPolicy::view_cost))`, `VisibleFor(ViewCost)` and `share_screens_for` |
| `x_from(size)` | `XFrom(size)` | `xFrom($size)` | Applies from a container width upwards, as in `visible_from` |

A flag takes no boolean. Offer both choices when the panel sets a default, as with `trim()` and `without_trim()`. Use an enum for several choices. A macro argument may be a literal boolean.

Follow [the contract](../../../../contract/README.md) for booleans. Write the setter's word in camelCase, omit defaults and spell an opt-out `withoutX`. A repeater sends `withoutReordering` to prevent moves. A table sends `reorderable` to allow them. Both `open_url_in_new_tab` and `OpenURLInNewTab` send `openUrlInNewTab`. A select's `distinct_sibling_options()` or `DistinctSiblingOptions()` sends `distinctSiblingOptions`. Reserve predicate prefixes for questions in code and answers in page props such as `canCreate`.

### What an argument takes

- **Words for a person** take `impl Into<Label>` in Rust or `T i18n.Words` in Go. Keep the label until the request resolves it. This applies to constructors as well as setters, including layout headings, tabs, descriptions, placeholders, hints, tooltips, prefixes, suffixes, validation messages, option groups, action and modal labels, chart datasets, stats and assistant suggestions. Markdown in helper text, hints and text slots takes `Text::markdown(label)` through `impl Into<form::Text>`, or `form.Markdown(label)` in Go.
- **Words for the model** take `impl Into<String>` or `string`. This includes the `instructions` of the assistant and the MCP server and a resource's or action tool's AI `description`. The assistant's own `description` is a label for the user.
- **Data and identities** such as option values, storage names, URLs, CSS lengths and formats stay strings. Keep the identity of a translated control stable across locales.
- **Lengths of time** take `impl Into<laravel::time::ZonedDateTimeArithmetic>`, including a `Span` such as `30.days()` or a `std::time::Duration`, and `time.Duration` in Go. Use `code_expiry` and `CodeExpiry`, `retention` and `Retention`. Leave units out of names.
- **Other units** belong in the argument too. `min_size`, `max_size` and `file_attachments_max_size` take kilobytes, as do `MinSize`, `MaxSize` and `FileAttachmentsMaxSize`. `daily_token_budget` and `DailyTokenBudget` count tokens.
- **Called again**, a setter of one value replaces the first, such as `max_length` or `MinDate`, on the page and in the rule that the server runs. A setter of a list adds to it, such as `options`, `swatches` or `DisabledDates`.
- **Additive settings** collect one contribution at a time, including navigation groups, plugin assets and `content_security_policy(directive, sources)` or `ContentSecurityPolicy(directive, sources...)`, and `content_security_policy_disk(disk)`. A plugin can't replace a host's single choice such as `content_security_policy_report_to` or `content_security_policy_report_to_panel`.
- **Only the host** may weaken security or send panel data out. Reject a plugin's `guest_access`, `without_session_lock` or `assistant` at boot with `BootChecks::host_only` or `bootChecks.hostOnly`.

### Methods and types

- Construct with `new` or a name for the source, such as `computed`, `relationship`, `related`, `join_row` or `with_relations`. Reserve a leading `with_` for a Rust constructor. Use verbs for operations such as `set_version` and `apply_defaults`.
- Name a getter for its result. Start a predicate with `is_`, `has_`, `can_` or `should_`, or `Is`, `Has`, `Can` or `Should`. A comparison can use a verb such as `contains`. Reserve `get` and `Get` for maps. Rust's `FormData::insert` changes borrowed data and `set` chains on owned data.
- Name a hook for its moment with `on_`, `before_` or `after_`, or `On`, `Before` or `After`. Use `mutate_before_save` or `MutateBeforeSave` to change data before a save and `format_state_with` or `FormatStateFunc` to format state.
- A replaced write on a resource takes `create_record`, `save_record` or `delete_record`, or `CreateRecordFunc`, `SaveRecordFunc` or `DeleteRecordFunc`. On one action use `create_with`, `save_with` or `delete_with`, or `CreateFunc`, `SaveFunc` or `DeleteFunc`.
- Keep Laravel rule names such as `required_if`, `required_with`, `starts_with` and `unique_where`. A test kit can name extra arguments in `export_with`, `ImportWith` and `ImportRowWith`. A select filter offers an empty choice with `empty_option()` or `EmptyOption()`.
- A Rust page or cluster returns `Label` or `Option<Label>` from `title()`, `navigation_label()` and `navigation_group()`. Keep `SLUG`, `NAVIGATION_ICON` and `NAVIGATION_SORT` constant. Go uses `Title`, `NavigationLabel`, `NavigationGroup`, `NavigationIcon` and `NavigationSort`.
- Use kebab-case for tool names across interfaces, including `list-records`, `run-action` and `suggest-edits`.

### Setters by purpose

| Concept | Rust | Go |
|---|---|---|
| Core messages | `Panel::translations(locale, json)` changes core messages | `Translations(locale, messages)` takes JSON bytes. Both implementations use `validation.attributes.<column>` for a shared column label and `activity.event.<event>` for an event that the application writes in the activity log |
| Notification language | `Panel::preferred_locale_with` selects the recipient's locale for `send_to_database`, `queue_to_database` and `broadcast` | `PreferredLocaleFunc`, `SendToDatabase`, `QueueToDatabase` and `Broadcast` |
| Content languages | `content_locale` names each choice. `translation_driver` supplies the record's translations and `fallback_locale` | `ContentLocale`, `TranslationDriver` and `FallbackLocale` |
| Translated values | `translatable()` on a field, `TextColumn` or `TextEntry`. `UntranslatedFilter::new` finds missing values and `required_locales` names required languages | `Translatable()`, `table.NewUntranslatedFilter` and `RequiredLocales` |
| Date range that moves with today | `DateRange` names one, such as `DateRange::Last7Days`: a `DateFilter`'s value and `default`, and the value of `DateOperator::IsRange`. The wire holds `last_7_days`. A stat's `StatRange` reaches up to the current moment instead | `schema.DateRangeLast7Days`, `Default` and `schema.QueryOperatorIsRange` |
| Date range endpoints | `DateRangePicker::start_label` and `end_label` | `StartLabel` and `EndLabel` |
| Time of day | `TextColumn::time` and `TextEntry::time` accept `civil::Time`. `time_style` controls precision | `Time` and `TimeStyle` on a text column or entry over a string for a clock reading |
| Chart groups from column values | `Partition::of` takes a boolean or a column with options | `widgets.NewValuesPartition` takes a boolean or a column with `Options` or `EnumOptions` |
| Card image | `ImageColumn::card_image()` | `CardImage()` |
| Kept file | What a run made that the panel stores for a while: an openable action's, a relation manager's and a queued one's. `downloads()` alone elsewhere streams through a one-time link | The same |
| Revealed values | What an action shows once, in a dialog that copies each: `reveals()` declares it and `ActionResult::reveal(RevealedValues::new(title).value(label, value))` answers with it. Not a secret, which is a value that a form or an `ActionChange` hides | `Reveals()`, and `action.Reveal(action.NewRevealedValues(title).Value(label, value))` |
| File viewer | The dialog that shows a stored image, PDF, audio or video over the page. `openable()` turns it on for a `FileUpload`, an `ImageEntry`, an `ImageColumn` or the file that an action answers with, and a `FileEntry` always has it. A file's `viewer` on the wire comes from its first bytes. Not a preview, which is a write's or the docs' | `Openable()` and `entries.NewFileEntry` |
| Icon counts | `IconColumn::summarize` takes `Count::new().icons()`. `Count::icons` splits the count by boolean value or the column's named icons | `Summarize(table.NewCount().Icons())`. The column's own `Icons` maps values to drawings |
| Progress bar | `ProgressColumn` and `ProgressEntry` over a number, a `count` or a `sum`. `max` takes the column that fills the bar, `max_value` a number and `max_with` a closure. `Stat::target` is the same bar toward a goal or a limit | `table.NewProgressColumn`, `NewCountProgressColumn` and `NewSumProgressColumn`, with `Max`, `MaxValue` and `MaxFunc`. The entries follow. `Stat.Target` |
| Progress colors | `thresholds` takes a share of the maximum in percent and its color. `lower_is_better()` is the preset for a bar that is bad when full. `descending` stays the sort's word | `Thresholds(table.ProgressThreshold(50, schema.ColorWarning))` and `LowerIsBetter()` |
| Peek | A card with entries of a related record's infolist beside its value, which `peek()` opens on a relationship column or entry to one record and `peek_with` narrows. Not a preview, which is a write's or the docs' | `Peek()` and `PeekFunc`, over `entries.NewPeek` |
| Sparkline | `SparklineColumn` and `SparklineEntry`, over a `trend` of related records by a date or `loaded` numbers. A chart's `per` and `last` give its buckets, and `count`, `sum`, `avg`, `min` and `max` their value | `table.NewSparklineColumn` and `NewLoadedSparklineColumn`, with `Per`, `Last`, `Count`, `Sum`, `Avg`, `Min` and `Max`. The entries follow |
| Custom summaries | `CustomSummary::<T>::new(name, aggregate)` takes a typed `Expr`, as `Order::customer_id.count_distinct()`, and `T: Ranged` reads its value | `table.NewCustomSummary[T](name, aggregate)` takes a `db.Expr` of SQL over the summed columns, because Go has no typed expression builder |
| Codes of a standard | `Select::time_zone`, `country`, `currency` and `language` over a column, with `only` and `preferred`. `time_zone_name`, `country_name`, `currency_name` and `language_name` show a code's name in a `TextColumn` or `TextEntry` | `form.NewTimeZoneSelect` and its like, `Only` and `Preferred`. `TimeZoneName`, `CountryName`, `CurrencyName` and `LanguageName` |
| Choice groups | `option_groups` takes headings and options on `Select` and `CheckboxList` | `OptionGroups` takes groups built with `form.NewOptionGroup` |
| Checkbox choices disabled per request | `CheckboxList::disabled_options_with` takes the value and an `Offer` with the user and locale. A related checkbox list gets its disabled choices from the related value | `DisabledOptionsFunc` takes `ctx` before the value |
| A custom field's props per request | `HostField::props_with` takes an async closure, which reads the user with `halogen::user`. A schema without a user has the props of `new` | `CustomField.PropsFunc` takes a function of `ctx`. A schema without a user has those of `Props` |
| Select filter choices per visit | `SelectFilter::options_with` takes an async closure over the user | `OptionsFunc` takes a function of `ctx` and the user |
| Queued actions, including list and page headers | `queued()` uses the default queue. `queue(name)` selects one. `timeout` limits each job and `without_overlapping()` permits one run at a time per panel and tenant | `Queued()`, `Queue(name)`, `Timeout` and `WithoutOverlapping()` |
| Replication | `excluded_attributes` takes columns, `Attribute::relationship(Post::tags)` and `Attribute::related_value("photos")`. `copied_items` takes the relation of a repeater, or a tuple of them | `ExcludedAttributes` takes the probe's fields, including `&p.Tags` and `&m.Photos`. `CopiedItems` takes the relations of repeaters |
| Action changes | `action::changed(ActionChange::new(..))` reports a change on one record | `action.Changed(ctx, action.NewChange(..))` |
| Plugin placement | `Placement::cluster` or `navigation_group`, applied to a page with `PageOptions::placement` | `Placement` on a resource or page takes a `*halogen.Placement`. A cluster takes precedence over a group |
| Filter added by a plugin | `ResourceAdditions::add_filter` takes a `PanelFilter` | `AddFilter` takes the result of `halogen.NewPanelFilter` |
| Panel filter choices | `PanelFilter::options` or `search_results_with` and `option_labels_with`. `multiple`, `always_visible` and `promoted` control selection and visibility | `Options` or `SearchResultsFunc` and `OptionLabelsFunc`, with `Multiple`, `AlwaysVisible` and `Promoted` |
| Named access checks | `Panel::authorize_with` registers the grant hook. `PanelAbility` describes what each check guards | `AuthorizeFunc` and `PanelAbility`. `Abilities(ctx)` reads labels in the caller's locale |
| Icon picker | `IconPicker` over a text column, which holds the icon's name. `only` narrows its icons. An `IconColumn` or `IconEntry` without `icons` or `boolean` draws the name | `form.NewIconPicker`, with `Only` |
| Phone input | `PhoneInput` over a text column, which holds the number in E.164. `default_country` reads a number without a calling code, `only` narrows the countries, and `format` takes a `PhoneFormat`. `phone` of a `TextColumn` or a `TextEntry` shows the number with a link that calls it | `form.NewPhoneInput`, with `DefaultCountry`, `Only` and `Format`, and `Phone` |
| Closest results | `rank_global_search_results` in the resource's arguments puts an exact match first, then a value that starts with the search. Off by default, since the database reads every match. PHP: `GlobalSearch::rankResults()` | `RankGlobalSearchResults()` |
| Icon set | `Panel::icon_set::<S>()` adds an `IconSet`. `Panel::icons` assigns aliases | `Panel.IconSet` takes `halogen.NewIconSet(id, drawings)`. `Icons` assigns aliases |
| Assistant and storage | `Panel::assistant`, `conversations::<C>()` and `screens::<S>()` | `Assistant`, `Conversations` and `Screens` with `assistant.New`, `assistant.NewConversations` and `assistant.NewScreens` |
| Provider and prompts | `provider` or `provider_with`, `instructions`, `suggestions` or `suggestions_with` | `Provider` or `ProviderFunc`, `Instructions`, `Suggestions` or `SuggestionsFunc` |
| Assistant access and shortcuts | `visible_for`, `share_screens_for` and `key_bindings` | `VisibleFor`, `ShareScreensFor` and `KeyBindings` |
| Panel action available to the assistant | `Assistant::action::<A>()` opens an action on no record | `Action[A]()` on the assistant |
| Run limits and conversation retention | `rate_limit`, `daily_token_budget`, `without_daily_token_budget`, `max_steps` and `retention` | `RateLimit`, `DailyTokenBudget`, `WithoutDailyTokenBudget`, `MaxSteps` and `Retention` |

An application and a plugin translate their own words in Laravel's `lang/<locale>.json` files, by the English text. The application's file wins over a plugin's. A word without a translation shows in English, and `halogen:doctor` lists it.

## Where Go's shape differs

Rust checks typed paths and trait bounds at compile time. Go checks probe addresses and declarations at boot. Keep the same concept in both.

| Concept | Rust | Go and reason |
|---|---|---|
| Constructors | `TextInput::new`, `TextColumn::count`, `TextEntry::computed` | `form.NewTextInput`, `table.NewCountTextColumn`, `entries.NewComputedTextEntry`. Types and constructors share a namespace. A package's principal type takes `New`, as in `form.New`, `table.New`, `entries.New` and `assistant.New` |
| Package names | `NavigationItem`, `NavigationGroup`, `form::FormActions`, `table::CollapsiblePanel` | `navigation.Item`, `navigation.Group`, `form.Actions`, `table.Panel`. The package supplies context. `imports` is plural because `import` is reserved |
| Case and enums | `UrlAction`, `Operation::Edit`, `form::Date` | `URLAction`, `schema.OperationEdit`, `form.RelativeDate`. Preserve initialisms and prefix constants with their type. Wire enums live in `schema`. The relative date differs from Laravel's `date.Date` |
| Model column | `TextInput::new(Product::name)` | `form.NewTextInput(&p.Name)` uses the model's probe in place of typed column paths |
| Column outside a probe | `item_label(Speaker::name)`, `exists_in_where` | `ItemLabel`, `RecordTitleAttribute`, `ExistsIn`, `ExistsInWhere`, `UniqueIn` and `UniqueInWhere` provide a probe to a function such as `func(p *Product) *string { return &p.Name }` |
| Comparisons | Expression methods `gt`, `gte`, `lt` and `lte` accept values or fields, as in `field(Order::total).gt(100)` and `field(Event::ends).gt(field(Event::starts))`. The text input rules take another column, as in `TextInput::new(Product::price).gt(Product::cost)` | Expressions use `GT`, `GTE`, `LT` and `LTE` for values and `GTField`, `GTEField`, `LTField` and `LTEField` for a `*form.FieldRef`, as in `form.Field(&e.Ends).GTField(form.Field(&e.Starts))`. Text input rules take field pointers directly, as in `form.NewTextInput(&p.Price).GT(&p.Cost)` |
| Related column | `TextColumn::relationship(Order::customer, Customer::name)` | `table.NewTextColumn(&o.Customer.Name)`, since a probe holds the record of each relationship to one. A builder that also needs the relation takes both, as in `Relationship(&p.Category, &p.Category.Name)`. For a relationship to several, `table.NewRelationshipTextColumn(&p.Tags, func(t *Tag) *string { return &t.Name })`, as `NewRelatedSearch`, a sum and a sparkline take it |
| Related value | `RelatedValue<M>` has an associated `Value` and defaults for `check`, `abilities`, `version`, `problems`, `SEARCHES`, `search`, `labels`, `OPTIONS` and `options`. An edit passes the record to `check` and `options`. The latter also takes an `Offer`. `RelatedAbility<M>` asks an ability over the record | `form.RelatedValue[M, V]` requires `Load` and `Save`. Optional methods come through `form.RelatedChecker[M, V]`, `form.RelatedAuthorizer[M]` with `form.RelatedAbility[M]`, `form.RelatedVersioner[V]`, `form.RelatedSearcher` with `Search` and `Labels`, `form.RelatedOptioner[M]` and `Problems() []string` |
| Related fields and entries | `CustomField::related(name, props, value)`, `CheckboxList::related(name, value)`, `TextEntry::related::<R>(name)` and `CustomEntry::related::<R, M>(name, props)` take a name because no model column identifies the value | `form.NewRelatedCustomField[M]`, `form.NewRelatedCheckboxList[M]`, `entries.NewRelatedTextEntry` and `entries.NewRelatedCustomEntry` take a probe field with a JSON name and `db:"-"` |
| Related columns | `CustomColumn::related(name, props, value)` and `TextColumn::related(name, value)` | `table.NewRelatedCustomColumn[M, V]` and `table.NewRelatedTextColumn[M, V]` name the types Go can't infer from methods |
| Relation manager | A typed relationship, a `title` and the table's `model_label` and `plural_model_label` | `NewRelationManager` takes a function pointing to the owner's slice. `NewHasOneRelationManager` points to a pointer field. `Title` labels the tab. The registered related resource supplies the model labels |
| One item per join row | `Repeater::belongs_to_many(User::categories, Category::name)` takes a relation and title column. `related_label` names the related record selector. The item form edits that link's columns | `form.NewBelongsToManyRepeater` takes a slice pointer and a function that returns the title's field. `RelatedLabel` names the selector and `Schema` takes a join row probe |
| List table headers | `form::TableColumn` and `entries::TableColumn` | `form.NewTableColumn` and `entries.NewTableColumn` return their own package's type |
| Nested data | Input keys and block variants come from derives | `Schema[I]`, `Simple[I]` and `form.NewBuilderBlock[B]` use probes over plain structs. A string names each block. Repeatable entries and filter forms also use probes |
| Options | `HasOptions` and `enum_options`. `enum_labels`, `enum_colors` and `enum_icons` read the same enum on a column, an entry or toggle buttons. Each `options` pair takes a label. Request callbacks return labels convertible to strings | `EnumOptions` reads `Label()` from constants implementing `i18n.Labeled[T]`. Go infers `T` from the method. `form.Option` pairs a value with words or an `i18n.Label`. Request callbacks return `schema.SelectOption` values with resolved words |
| Typed group names | `NavigationGroup::new(Department::Sales)` converts a `HasLabel` variant to a `Label` | `NavigationGroup(sales)` takes a constant or a label because Go has no conversion trait |
| Pairs | Tuples in `colors`, `labels`, `icons`, `thresholds` and `floating_toolbars` | `table.ValueColor`, `table.ValueLabel` and `table.ValueIcon` pair an `any` value with its presentation. `table.ValueLabel` returns an `i18n.ValueLabel` for the request to resolve. `table.ProgressThreshold` pairs a share with its color. `FloatingToolbar` takes one node per call |
| Choices with data | `Is::Above(100)`, `Sort::asc` and `Sort::named` | `table.IsAbove(100)` builds the constraint. `table.NewSort` and `table.NewNamedSort` take the direction explicitly because constants can't carry arguments |
| One setting with two shapes | `columns`, `column_span` and `toolbar_buttons` take conversions | `Columns` and `ResponsiveColumns`, `ColumnSpan` and `ResponsiveColumnSpan`, `ToolbarButtons` and `ToolbarItems` name both shapes. Responsive values use `from` or `From` |
| Text or HTML | `merge_tags_with` takes a closure that returns text, `Html` or a `MergeTagValue` of either | `MergeTagsFunc` returns text and `MergeTagsHTMLFunc` trusted HTML |
| Callbacks | `_with` runs a server closure or configures a builder | `Func` runs a server function. Pass configured builders directly to setters such as `RecordActions`. Use `ctx context.Context` first and return an error for I/O, as every `QueryFunc` and `URLFunc` does. A pure formatter needs neither |
| Query closures | `scope` takes a function over the model query, as in `Tab::scope(Post::trending)`, and `query_with` one that also takes the user. Tabs, lenses, query filters, relationship selects and filters, mentions and manager modals have both, and table, calendar and planner widgets have `scope`. A filter with a value has `query_with(query, user, value)`. `Sort::named(..).order_with` takes the query and the direction, and `Table::search_with` the query, the user and the search | `Scope` takes a function over the query, as in `NewTab("published").Scope(models.Published)`. `QueryFunc` takes `ctx`, the query, the user and a filter's value last, and returns an `error`. Resources, lenses, tabs, query filters, relationship selects and filters and relation dialogs have both, and table, calendar and planner widgets have `Scope`. With both set, both apply. `NewNamedSort(..).OrderFunc` takes the query and the direction. `SearchFunc` on a table takes the search last |
| Action | `add::<Publish>()`, `suffix_action::<Publish>()` and `call_action::<PostResource, Publish>(key, input)` use the action type | `action.NewRecordAction(Publish{})` infers types from methods. Use `action.Record`, `action.Bulk`, `action.Form`, `action.Resource` and `action.Page`. Reference a registered action by type with `SuffixAction[Publish]()` and by name in `halogentest.CallAction(browser, record, "publish", input)` |
| Ability names | `ability!(ProductPolicy::view_cost)` takes the last two path segments. A resource's or page's `policy` and `#[derive(Action)]` name their checks. A custom page, dashboard or handler supplies `const OWNER` for `authorize` | `ability.New[U]` and `ability.NewRecord[U, R]` take owner and method strings because function names aren't stable. `halogen.Policy.Owner` defaults to `<Model>Policy` |
| AI access | `ResourceHooks::ai` returns `AiAccess<Self>`, as in `AiAccess::read().update().without_fields([Post::fee])` | `AI` passes the probe `p *models.Post` to the callback that returns `ai.NewReadAccess().Update().WithoutFields(&p.Fee)` |
| AI actions | `action::<Publish>()` and `bulk_action::<PublishSelected>()` open individual operations | `Action[Publish]()` and `BulkAction[PublishSelected]()` name the same action types |
| Opening to AI | `ResourceAdditions::open_to_ai()` in the host's `resources_with` opens what a resource's `ai` declares, or its reads without one. A plugin that calls it fails the boot | `ResourceAdditions.OpenToAI()` in the host's `ResourcesFunc` |
| AI relation managers | `AiAccess::relation_manager::<TagsRelationManager>()` exposes the manager's supported attach, detach, associate and dissociate operations through `run-action` with `relationship`, `record` and `keys` | `ai.Access.RelationManager(&p.Tags)` takes the probe's relationship field, as `api.Access.RelationManager` does for the HTTP API |
| Action tool | `AiAccess::action_with::<Publish>(..)` configures `ActionTool::description` and optionally `input::<T>()`. `T: Input + Into<I>` converts to the modal input before its rules run | `ActionWith[Publish](ai.NewActionTool().Description(..).Input(convert))` takes a configured tool. `Input` takes a function from the tool's type to the modal's input, which boot compares with the action's because Go has no conversion trait |
| Assistant widgets | `widget::<PostsPerWeek>()` or `widget_with::<WriterFees>(..)` with dashboard options | `Widgets(halogenwidgets.New(widgets.PostsPerWeek{}))` takes configured dashboard items because Go widgets are values |
| Table assertions | `assert_can_see_table_records` and `assert_record_action_has_url(&action, key, url)` on the page | `halogentest.ReadList(t, response)` and `ReadRelationManager(t, response, relation)` share `AssertCanSeeTableRecords(58)` and `AssertRecordActionHasURL(58, "preview", url)`. A record header takes `halogentest.AssertRecordActionHasURL(t, page, "preview", url)` |
| Section actions | `InfolistActions` groups record actions and URLs | `entries.HeaderAction` and `entries.HeaderURLAction` distinguish record actions on the shared `form.Section` from form actions |
| Resource reference | `resource::<PostResource>()` | `Resources` and `NavigationParentItem` take the registered value |
| Resource registrations | `configured_resource` supplies the configuration to `configured_table` and `index_header_actions` | `Clone` takes its own `Table` and `IndexHeaderActions` |
| Panel-wide actions | `handle` and `authorize` read the slug through `&dyn ResourceIdentity<U>` | `Handle` and `Authorize` receive `slug string` to avoid importing the panel package. Record and bulk handlers also receive the route key |
| Tenant key | `tenancy::key_as::<K>()` returns `Option<K>` without naming a tenant model | `tenancy.Key[K](ctx)` returns a key and a boolean indicating success |
| Search results | `search_results_with` makes `option_label_with` available | Boot pairs `SearchResultsFunc` with `OptionLabelsFunc` for selected values. `OptionLabelFunc` labels one related record |
| Host component | The type names the component and its props | `form.NewCustomField(&p.Stock, "StockStepper")`, `entries.NewCustomEntry` and `NewRenderHook(hook, component)` take the name. `Props` supplies properties. A table's `EmptyState(component, props)` takes both. `halogentest.AssertCustomProps` checks their JSON Schema |
| Workbook imports | `ImportColumn` describes the mapping | `WorkbookImports(xlsx.Reader{})` registers the reader from `imports/xlsx` so hosts can omit the workbook dependency |
| Page declarations | `halogen::PanelPage` declares the user, slug, cluster, title and navigation. `halogen::CustomPage` adds the component and props. Put `#[halogen::page]` on `impl halogen::Page` or `impl halogen::RecordPage` | `NewPage`, `NewCustomPage` and `NewDashboard` construct values. `NewCustomPage` takes a `CustomPageDefinition` and returns a `*CustomPage` with settings for one panel |
| Rich editor extension | `RichEditorExtension` declares associated constants | `richcontent.Extension` holds the name, elements, nodes and marks in a value |
| Manager over a nested resource | `RelationManagers::resource::<AgendaItemResource>()` reuses the nested resource. `resource_with` configures its manager | `halogen.NewResourceRelationManager(agenda)` takes the nested resource value |
| Manager visibility | `RelationManager::hidden_on(Operation::Edit)` omits the manager on Edit. Only Edit and View have managers | `HiddenOn(schema.OperationEdit)` applies to ordinary and resource managers |
| Shared join-row values | `Select::pivot_data` takes values convertible to `JoinValues<J>` for the relation's join row | `PivotData` takes a struct of columns. Both implementations write the same values on every added or retained link |

## Where PHP's shape differs

An Eloquent model declares no columns, and PHP has no reference to a property. PHPStan checks a declaration through Halogen's extension, and the boot check lists what the models and the tables contradict.

| Concept | Rust | PHP and reason |
|---|---|---|
| Panel registration | `Panel::new` in the application's packages | A provider that extends `PanelProvider`, whose `panel()` returns `Panel::make('admin')`. A Laravel PHP host registers everything through providers |
| Panel access | A policy's ability, which `Panel::new` takes | `->accessFor('open-admin')`, an ability of Laravel's gate. One that no one defined lets nobody in |
| Policy abilities | `ability!(ProductPolicy::view_cost)` | `visibleFor('viewCost')`, the policy's method as it is spelled. One that takes the record is asked for each record |
| A resource's settings and hooks | `ResourceHooks` | Methods of `Resource` that a host overrides, such as `slug()`, `query()` and `beforeSave()` |
| Tenant ownership | `tenant_ownership_relationship = Tag::publication_id`, a column or a relation | `tenantOwnershipRelationship()` returns the relation, `$tag->publication`, which Eloquent scopes and associates by. `isScopedToTenant()` returns false in place of `without_tenant_scope` |
| A tenant's and a member's methods | `Tenant::name`, `HasTenants::tenants` | `tenantName()` and `panelTenants()`, since `name()` is an accessor on an Eloquent model and `tenants()` a relation |
| Simple resource | `#[halogen::resource(simple)]` | `isSimple()` returns true |
| Constructors | `TextInput::new`, `Select::relationship` | `TextInput::make`, as Laravel's `Validator::make`. A named constructor keeps its name |
| Model column | `TextInput::new(Product::name)` | `TextInput::make($product->name)`. `form` and `table` take a `Columns` of the model, which reads no record |
| Related column | `TextColumn::relationship(Order::customer, Customer::name)` | `TextColumn::relationship($order->customer->name)`. One path names both, so the relation and the column can't disagree |
| Aggregates of a relation | `TextColumn::sum(Order::lines, Line::total)`, and `count`, `exists`, `avg`, `max` and `min` | `TextColumn::sum($order->lines->total)`, and `TextColumn::count($order->lines)`. The path names both |
| A filter with a form | A struct that derives `halogen::Input` | `FormFilter::make('reading_time', ReadingTime::class, fn (Columns $input) => [...])`, where `ReadingTime` implements `Input` |
| A group by a relation, an enum or a day | Constructors by the column's type | `Group::relationship($post->category->name)`, `Group::enum($post->stage)` and `Group::date($comment->created_at)` |
| A sort that no column holds | `Sort::named("next", SortDirection::Asc).order_with(...)` | `Sort::using('next', fn ($query, $direction) => ...)` |
| A summary of the host's own | A typed aggregate | `CustomSummary::make('languages', DB::raw('count(distinct locale)'))`, whose SQL analysis takes as a literal alone |
| Values loaded for a page's rows | `lazy()` over a loaded column | `TextColumn::loaded('visits', fn (Collection $posts) => [...])`, whose closure returns the values by key |
| A page's own rows | `TableSource`, which a page's table names | A class that extends `TableSource`, whose class `table()` of the page returns |
| A tab's condition | `filter(column, value)`, or `constraint(column, Is::OneOf(...))` | `filter($post->status, [Status::Draft, Status::InReview])`, which takes a value, several or null. `queryUsing()` says the rest |
| Lengths of time | A `Span` or a `Duration` | Whole seconds, as in `poll(30)`, Laravel PHP's own unit |
| A column that takes null | Its type, `Option<String>` | `nullable()` on a text field, a choice, a slider, an icon picker or a code editor. A cast doesn't tell |
| A column that holds a list | Its type, `Json<Vec<String>>` | `multiple()` on a select or toggle buttons, `Slider::range` and `KeyValue`'s `reorderable()`. An `array` cast doesn't tell a list from a map |
| An enum's or a boolean's options | `Select::new(Product::status).enum_options()`, `.boolean()` | A named constructor, `Select::enum($product->status)` or `Radio::boolean($product->active)`, so that analysis checks the column's type |
| A tree or a polymorphic relation | `Select::tree`, `MorphToSelect::new` | `TreeSelect::relationship($product->category->name, $product->category->parent_id)` and `MorphToSelect::make($post->lead, [MorphType::make(Article::class, fn ($article) => $article->title)])`. The relation gives both of its columns, and names no model, so each type does |
| Options from other fields | `options_with(parents, closure)` | `optionsUsing(fn (string $country) => [...], $venue->country)`, whose fields come last, since PHP takes a variable number of arguments there |
| A field of the form around an item | `outer_field(Trip::departure_id)`, and `.outer()` for each form further out. Go passes the pointer of the form around to `form.Field` or `OptionsFunc` | `outerField($trip->departure_id)`, and `->outer()` for each form further out |
| A tab's or a step's key | The label in English, from its `Label` | The label, unless `key('profile')` sets it. `__()` returns the translation alone, so a translated label needs a key for one URL in every language |
| Values by key | `labels([(true, "Live")])` | An array by value, `labels([true => 'Live'])`, whose keys take the column's type |
| Action | `actions.add::<Publish>()` | `Publish::class`, or `Publish::using(fn (Definition $action) => ...)` for one place's look. The class is the name |
| An action's input | A struct that derives `halogen::Input` | A `readonly` class that implements `Input`, whose constructor takes a value for each field |
| Server closures | `label_with` | `labelUsing`, Laravel PHP's suffix |
| State that a save changes | `dehydrate_state_with`, `mutate_dehydrated_state_with` | `dehydrateStateUsing()`, before validation, and `mutateDehydratedStateUsing()`, after it |
| A form's input without a column | `TextInput::new(StaffInput::password_confirmation)`, a struct of inputs | `TextInput::make($user->input('password_confirmation'))`. `mutateBeforeCreate()` and `mutateBeforeSave()` read it among the values, and nothing stores it |
| A live field | A field with `after_state_updated` | The same: `afterStateUpdated()` makes it live, and `liveOnBlur()` or `liveDebounced()` says when it sends |
| The items that a hook changes | `state.items_mut(Order::items)`, a guard over each item's own `FormState` | `$state->eachItem($order->items, ..)`, or `eachItemIn($customer->addresses, Address::class, ..)` for a JSON column, which run a closure on each |
| The items that a hook adds and removes | `add()` and `retain(..)` of that guard, as a `Vec` has | `$state->addItem($order->items, ..)` and `removeItems($order->items, ..)`, or `addItemIn` and `removeItemsIn` for a JSON column. Go has `AddItem` and `RemoveItem` |
| Dashboard | `dashboard::<SalesDashboard>()` on the panel | One of the panel's `pages()`, since a dashboard is a page. An empty `slug()` makes it the home |
| A stat over a query | `Stat::of(query).label("Fees").sum(Post::fee)` | `Stat::sum(__('Fees'), $query, $post->fee)`. The constructor takes the column, so analysis checks it and nothing runs until the widget shows |
| A chart's filter | An enum that `Context::chart_filter` reads | `filters()` of the widget, an array by value, and `$context->filter` |
| Notification text | A `Label`, in the recipient's language | A closure, `Notification::make(fn () => __('Published'))`, since `__()` alone answers in the sender's |
| Another model's column | `exists_in(Member::handle)` | `existsIn((new Columns(Member::class))->handle)` |
| Rules of a value | `Rule::alpha_dash()` | Laravel's own, such as `'alpha_dash'`, `Rule::in([])` or a rule object, in the lists of `rules()` and `tagRules()` |
| Enums | `Operation::Edit` | `Operation::Edit`, a backed enum in `Halogen\Schema` |
