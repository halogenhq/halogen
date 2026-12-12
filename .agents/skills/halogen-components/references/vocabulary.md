# Halogen's vocabulary and setter grammar

One concept has one word, in Rust, in Go, on the wire and in the docs. A builder, a schema key, a docs page and a test name the concept by the word below, and never by a word in its "Never" column, which belongs to another concept or to none.

The word and the grammar around it come from different places. A concept's word comes from Filament 6.x (`TextInput`, `max_length`, `record_title_attribute`), and a Laravel concept's from the edition (`required_with`, `HandleInertiaRequests`, `index` to `destroy`, `HasFeatures`). How a constructor, a getter, a predicate or a callback setter is spelt comes from the language: the Rust API Guidelines, Rust's standard library and laravel-rust for Rust; Effective Go, Go's standard library and Laravel for Go for Go. So `label_with` in Rust is `LabelFunc` in Go and `TextInput::new` is `form.NewTextInput`, as laravel-rust's `paginate_with` is Laravel for Go's `PaginateFunc`: the word is the same, and the affixes follow each language. Where Go can't take the shape that Rust's builder takes, [Where Go's shape differs](#where-gos-shape-differs) lists Go's spelling and why.

## Terms

### The panel and its parts

| Term | Its one meaning | Never |
|---|---|---|
| panel | An application area with its own path, access rule, renderer, resources and pages: Rust's `Panel<U, P>`, Go's `halogen.Panel[U]` | app, admin, backend, site |
| panel ID | What names a panel: a Rust type such as `Admin` or `Write` (`PanelId`), or the ID that Go's `halogen.NewPanel` takes, such as `"admin"` | panel name, panel string |
| panel user | A user who signs in to a panel, whatever their role | admin, member, account |
| tenant | The publication, team or store under which a user works in a panel | organization, workspace, account |
| resource | The declaration of a list, a form and record pages over a model or a record store: a Rust type, or a Go value of `halogen.Resource[M, U]` | model admin, CRUD, entity |
| page | One screen of a panel, which Inertia renders under a page component: a resource's page, a record page, a schema page, a custom page or a dashboard | view, screen, route |
| cluster | Resources, schema pages, custom pages and dashboards under one navigation item, path prefix and sub-navigation, declared with `#[halogen::cluster]` and joined with `cluster = ..` or a page's `CLUSTER` | group, module |
| navigation item | A link of the sidebar, the top bar or a sub-navigation: Rust's `NavigationItem`, Go's `navigation.Item` | menu item (a user menu's own), link |
| navigation parent | The resource or page whose navigation item another item nests under: Rust's `NavigationParent`, named by `navigation_parent_item`, a page's `NAVIGATION_PARENT_ITEM` or `NavigationItem::parent_item::<T>()`, and Go's `NavigationParentItem` | parent (a nested resource's `parent`), parent resource, group |
| active icon | The icon that a navigation item shows in place of its own while its page is open: `navigation_active_icon`, a page's `NAVIGATION_ACTIVE_ICON`, `NavigationItem::active_icon` and Go's `ActiveIcon` | selected icon, current icon |
| plugin | A `Plugin` that adds resources, pages, assets or settings to the panels it installs in | extension, add-on, package |
| renderer | The frontend that draws the schema, chosen with `.renderer::<R>()` in Rust and `Renderer(react.New())` in Go | theme, frontend, UI |
| form defaults | The settings that a panel gives the fields of its forms unless a field sets its own, `FormDefaults`: its text fields' trim, its pickers' seconds and its live validation | form config, field defaults |

### What the builders declare

| Term | Its one meaning | Never |
|---|---|---|
| component | A node of a form's or an infolist's schema: a field, a layout, an entry or a content component | widget, element, control |
| field | A component that edits a value, bound to a model column or a member of an input | input (an action's or a resource's `Input` type), control (the renderer's), column |
| layout | A component that places other components, such as `Section`, `Grid`, `Tabs` or `Wizard` | container, wrapper, panel |
| content component | A component that shows fixed content in a form, such as `Callout`, `Text` or `Image` | static field, decoration |
| entry | A component that shows a record's value read-only, in an infolist or a form | display field, read-only field, cell |
| infolist | The entries and layouts of a record's View page: Rust's `Infolist<M>`, Go's `entries.Infolist` | detail view, show page |
| column | A value that a table shows for each record, declared by a builder such as `TextColumn` | field, cell (one column's value in one row), attribute |
| model column | A typed column of a model, such as Rust's `Post::title` or a pointer to a field of Go's probe, `&p.Title`, which builders take | attribute (the record's stored value), property, key |
| probe | The zero value of a model, an item or an input that Go hands a builder's function, whose fields' addresses name their columns or members | template, dummy, instance |
| filter | A table control that narrows the records that match | scope (the resource's query restriction), condition |
| tab | A table's preset narrowing of its records, with its badge | view (a saved view), filter |
| saved view | A named list query and column layout that a user keeps | preset, tab |
| action | A typed operation with its authorization, input, handler and result | command, button, operation |
| trigger | The button, link or menu item that starts an action | action, button (any other) |
| destructive | An action whose run deletes, detaches or dissociates records, which `ActionDefinition::destructive` marks, as the delete, force delete, detach and dissociate actions are, so a client asks before it runs one | dangerous, danger (a color) |
| widget | A stats, chart, table or custom block on a dashboard or a resource's page | card, component, panel |
| render hook | A named place of the layout where a host's component renders | slot, hook (a lifecycle hook) |

### Data and its states

| Term | Its one meaning | Never |
|---|---|---|
| model | An application's data type: a Rust `#[model]` struct or a Go model struct | entity, table |
| record | One stored row of a model or one item of a record store, such as order 10263 | row (what a table draws), item (a list's), entity, object |
| row | What a table draws for one record, or one value of a `TableSource` (`#[derive(Row)]`) | record, line |
| attribute | A record's stored value of one column, as it travels in a page's props | field, property |
| value | A typed value of a column or an input member, such as `V` in Rust's `TextInput<M, V>` and in Go's `form.NewTextInput[V]` | state, data |
| state | What a field holds in the browser and sends as JSON, the value encoded (`format_state_with`, `dehydrate_state_with`, `after_state_updated`) | value, data, model |
| input | The typed struct that an action's modal, a resource's extra fields or a filter's form fill (`#[derive(Input)]` in Rust, a plain struct in Go) | form data, payload, params |
| item | One element of a list field or entry, a repeater's, a builder's or a repeatable entry's, typed by its own struct | record, row, entry |
| default | The state that a create form starts a field with | initial value, placeholder |
| relative date | Today or now, which a picker's `after_date` and `before_date` compare its value with as the form validates it: Rust's `form::Date`, Go's `form.RelativeDate` | date (a calendar day), deadline |
| operation | What a form does with its record: `Operation::Create`, `Edit` or `View` | context, mode, page |
| write | A create, update, delete or action run that changes a record, through the resource's one write path | save (a form's submit alone), mutation |
| replaced write | A write that a resource's `create_record`, `save_record` or `delete_record`, or an action's `create_with`, `save_with` or `delete_with`, makes in place of the model's, inside the same write path | custom write, override |
| version | The record's version that a write carries, so a stale save is refused | revision, lock |
| join row | The row of a `#[belongs_to_many]` relation's join table that links two records, with its own columns on a `#[join_row]` struct, as laravel-rust names it | pivot, pivot row, link |
| origin | Where a write comes from, which the write events, `AuthorizationDenied` and the activity log carry: the panel's pages, an AI client through the MCP server, a client of the HTTP API or the panel's assistant (`halogen::events::Origin`), read "Minh Nguyen via Claude" | source, channel, context, client (the origin's named client) |

### Rules and decisions

| Term | Its one meaning | Never |
|---|---|---|
| expression | An `Expression` over a form's state that the browser and the server both evaluate, as `visible_when` takes | condition, predicate, rule, closure |
| callback | A Rust closure or a Go func that the server runs, as `label_with` and `LabelFunc` take | hook (a moment's), expression, handler (an action's) |
| hook | A callback named for the moment it runs at, such as `after_state_updated`, `before_create` or `on_boot` | callback (any other), listener, event |
| rule | A validation rule: laravel-rust's `laravel::validation::Rule`, or Laravel for Go's `validation.Rule` | expression, constraint (a query builder's), check |
| ability | A policy method that decides one operation, such as Rust's `PostPolicy::publish` or Go's `policies.PublishPosts`, as `visible_for` takes | permission, role, gate |
| policy | The type whose abilities decide what a user may do to a model's records | guard, ACL |
| query | A database query, such as the one `query_with` narrows | scope (the resource's restriction), filter |
| scope | The resource's `query` restriction, which every read and write keeps to | query, filter, tenant |
| boot check | A check of the panel's declarations that refuses a misconfiguration when the application starts: a panic in Rust, a problem that `Register` joins in Go | validation (a request's), assertion |

### The wire and the frontend

| Term | Its one meaning | Never |
|---|---|---|
| schema | The versioned JSON that the builders emit and a renderer draws | config, payload, layout |
| contract | The JSON Schema files of `contract/v1` that describe the schema and every other part of the wire | spec, types, API |
| JSON Schema | A JSON Schema 2020-12 document that describes the JSON a client may send: a field's, a form's, an input's or a filter's value, which `json_schema` returns | schema (the renderer's JSON), contract, input schema |
| wire | Everything that travels between a backend and a renderer: the schema, the props, the flash, the query string and the broadcasts | API, protocol, payload |
| props | A page's Inertia props, or what a host's component receives | data, state, payload |
| page component | The Inertia component name of a page, a variant of `PageComponent` | template, view, route name |
| catalog | The messages of a panel by key: Halogen's `en.json`, a host's `#[derive(Catalog)]` enum in Rust, or an `i18n.Catalog` in Go | translations, lang file, dictionary |
| label | Words that a builder shows, as text or as a catalog's message in the request's locale: Rust's `impl Into<Label>`, Go's `i18n.Words`, a `string` or the `i18n.Label` that a catalog's `Label` returns | title (a page's or a record's), caption, name |
| toast | A transient message at the window's edge, flashed with the request's others as the `toasts` array | notification (the `Notification` it shows), alert, flash |
| notification | A `Notification` that a toast or the panel's bell shows | toast, message, alert |
| custom element | A web component that every renderer hosts through one property and event contract | widget, plugin, component |
| control | What a renderer draws for a person to press, type into or move through | field, widget, input |

## The setter grammar

A builder's setter is named by what its argument is, and one setter takes one kind of argument. A setting that varies by operation, by state, by record or by user offers one family of setters, with the same suffix for the same kind of argument in every builder:

| Rust | Go | Its argument | Runs | Examples |
|---|---|---|---|---|
| `x(value)` | `X(value)` | A fixed value | Nowhere: it is data | `label("Title")`, `max_length(120)`, `rate_limit(Limit::per_minute(5))` |
| `x()` | `X()` | None: a flag that turns the setting on | Nowhere | `required()`, `searchable()`, `polling_toggle()` |
| `without_x()` | `WithoutX()` | None: an opt-out of what is on by default | Nowhere | `without_inline()`, `without_split_search_terms()`, `without_grammarly()` |
| `x_on(operation)` | `XOn(operation)` | An `Operation` | On the server, as the form is built | `hidden_on(Operation::Edit)`, `visible_on(Operation::Create)`, `required_on(..)`, `disabled_on(..)` |
| `x_when(expression)` | `XWhen(expression)` | An `Expression` over the form's state | In the browser and on the server | `visible_when(..)`, `hidden_when(..)`, `required_when(..)`, `disabled_when(..)` |
| `x_with(closure)` | `XFunc(func)` | A closure | On the server | `label_with(..)`, `default_with(..)`, `query_with(..)`, `options_with(..)`, `format_state_with(..)`, `add_with::<A>(..)` |
| `x_for(ability)` | `XFor(ability)` | A policy ability | On the server, per request, under the user's policy | `visible_for(PostPolicy::view_fee)`, `editable_for(PostPolicy::update)`, `read_only_for(..)`, `required_for(..)` |
| `x_from(size)` | `XFrom(size)` | A `ContainerSize` | In the browser, as the container's width crosses it | `visible_from(ContainerSize::Md)` |

A closure that `x_with` takes is of one of two kinds, and its signature says which. One computes a value per record, per user or per request, as `icon_with(|post| ..)`, `url_with(|user| ..)`, `optimistic_with(|post| ..)` and `query_with(|query, user| ..)` do, and Go's `XFunc` takes the same function. The other configures a builder that Halogen hands it, once, as the panel builds: `add_with::<A>(|definition| ..)`, `create_option_form_with(|form| ..)`, `page_with::<P>(|page| ..)`, `render_hook_with::<C>(hook, |hook| ..)` and `navigation_with(|navigation| ..)`. Go's builders are values that the caller chains, so no Go setter takes a configuring closure: the caller builds the value with its constructor, chains its setters and passes it in, as `Panel.RenderHooks(halogen.NewRenderHook[U](hook, name).PropsFunc(..))` and `RecordActions(action.NewRecordAction(Publish{}).Color(..))` do. Both kinds run on the server, and neither has a fixed-value twin of the same name, so the suffix never hides what runs where.

The suffixes are each language's own. Rust's standard library spells a closure variant `_with` (`Entry::or_insert_with`, `Vec::resize_with`, `Ordering::then_with`), as serde does (`serialize_with`) and laravel-rust does (`paginate_with`, `send_reset_link_with`, `embed_with`). Go's standard library spells it `Func` (`strings.IndexFunc`, `slices.SortFunc`, `time.AfterFunc`, `sync.OnceFunc`), and so does Laravel for Go where it pairs with laravel-rust (`PaginateFunc`, `ChunkFunc`); `With` in Go names a derived copy (`context.WithValue`) or a functional option. `Using` is PHP's spelling: neither edition uses it but for a name that keeps PHP's (`fake_using`, `insert_using`), so Halogen doesn't. An ability takes `_for` in every builder, as `MultiFactorAuthentication::required_for` does, and reads beside its check: the setter `visible_for(PostPolicy::view_fee)` and the predicate `is_visible_for(user)`.

And beside the families:

- **No overloading.** No setter takes "a value or a closure" or "a closure or an expression" through one generic: the name says what runs where. The Go FAQ rejects overloading, Laravel for Go names its variants (`Nullable`, `When`, `Unless`), and a Rust `Into` that hid a fixed value, a server callback and a browser expression behind one name would hide where each runs. `impl Into<T>` joins only arguments of one kind, such as a `&str` and a catalog key in `impl Into<Label>`.
- **One kind of argument in two shapes.** Where Rust takes one kind of argument in two shapes, through `impl Into<T>` or one constructor over two kinds of relation, Go, which has no overloads and names a setter by what it takes, splits it in two: the plain shape keeps the name, and the other names its shape.
  - Rust's `columns(impl Into<Columns>)`, a count or a count by container size, is Go's `Columns(int)` and `ResponsiveColumns(schema.Responsive[int])`, and `column_span(impl Into<Responsive<ColumnSpan>>)` is `ColumnSpan(int)` and `ResponsiveColumnSpan(schema.Responsive[schema.ColumnSpan])`.
  - The rich editor's `toolbar_buttons` takes tools or dropdowns (`T: Into<ToolbarItem>`); Go's `ToolbarButtons(groups ...[]schema.RichEditorTool)` takes tools, and `ToolbarItems(groups ...[]form.ToolbarItem)` tools and dropdowns.
  - A relation manager over a has-many or belongs-to-many relation is `halogen.NewRelationManager[U](func(owner *O) *[]R)`, and over a has-one relation, whose field is a `**R`, `halogen.NewHasOneRelationManager[U](func(owner *O) **R)`, where Rust's one declaration takes either relation's typed path.
  - A label is the one exception, since every setter of words takes both of its shapes: Go's `Label`, `Placeholder`, `HelperText` and `Hint` are generic methods over the type set `i18n.Words`, a `string` or the `i18n.Label` that a catalog's `Label(key)` returns, as Rust's take `impl Into<Label>`.
- **A flag takes no `bool`.** A setting that is off by default is `x()`, and one that is on by default is `without_x()`. A setting whose default the panel's form defaults choose takes both, the field's own word over the panel's: a picker's `seconds()` and `without_seconds()`, a text field's `trim()` and `without_trim()`, a field's `live_validation()` and `without_live_validation()`. A choice among several takes an enum. Only the macros' arguments, which are data, take `true` or `false`, such as `split_global_search_terms = false`.
- **A hook is named for its moment:** `on_x`, `before_x` or `after_x`, as laravel-rust's `on_failure`, `before_sending` and `after_commit` are: `on_boot`, `before_create`, `after_save`, `after_state_updated`, `after_state_hydrated`, `mutate_before_save`. Go spells them `OnX`, `BeforeX` and `AfterX` (`BeforeCreate`, `AfterStateUpdated`, `AfterStateHydrated`). A state hook named for what it does to the state takes the closure's suffix: `format_state_with` and `dehydrate_state_with` are Go's `FormatStateFunc` and `DehydrateStateFunc`, and `mutate_dehydrated_state_with` is `MutateDehydratedStateFunc`.
- **A replaced write is named for the write.** A resource's `create_record(data, user)`, `save_record(record, data, user)` and `delete_record(record, user)` write in place of the model's, and an action's `CreateAction::create_with`, `EditAction::save_with` and `DeleteAction::delete_with` do for that action alone.
- **Laravel's validation names keep Laravel's spelling,** `required_if`, `required_with`, `starts_with`, `multiple_of`, `gt`, `current_password`, `unique_where`, since their readers know them from Laravel, and they take no callback variant: `required_with` names fields, as Laravel's rule does. Laravel for Go ships no such names, writing `rule.When(cond, rule.Required)`, so Halogen's Go rules are its own `RequiredIf` and `RequiredWith`, which keep Laravel's concept names, as `MultipleOf`, `GT`, `GTE`, `LT`, `LTE` and `CurrentPassword` do. Go's `UniqueWhere` keeps the `where` of Rust's `unique_where`, and Go's exists rule pairs `ExistsIn` with `ExistsInFunc`, the setter grammar's closure form, where Rust pairs `exists_in` with `exists_in_where`.
- **Constructors.** In Rust, `new` takes the model column, and a named constructor says where the value comes from: `relationship`, `computed` (a value worked out from the record, in `TextColumn::computed` and `TextEntry::computed` alike), `sum`, `count`, `join_row` (a column of the join row that links a relation manager's record to its owner), or `with_` and what it takes, as `Infolist::with_relations`. `with_` starts a constructor and never a setter. In Go, a constructor is `NewX` in the builder's area package, `form.NewTextInput(&p.Title)` returning a `*form.TextInput`, since Go can't give a function and a type one name in one package. The constructor of a package's principal type is `New`, as Effective Go's `ring.New` is: `form.New` returns a `*form.Form`, `table.New` a `*table.Table` and `entries.New` a `*entries.Infolist`. A named constructor puts its name between `New` and the type it returns, so Rust's `TextColumn::count(Post::comments)` is `table.NewCountTextColumn(&p.Comments)`, `TextEntry::computed` is `entries.NewComputedTextEntry` and `TextColumn::relationship` is `table.NewRelationshipTextColumn`. Where Rust's constructors name a choice, as `Sort::asc` and `Sort::desc` do, Go's one constructor takes the choice's enum, as a choice among several takes one: `table.NewSort(&p.Stage, table.SortDirectionAsc)`, which `Table.DefaultSortBy` takes as `default_sort_by` takes Rust's `Sort`.
- **Type names read with their package.** Effective Go names a type for how it reads after its package, `bufio.Reader` rather than `BufReader`, so a Go type drops the word that its package already says: Rust's `NavigationGroup`, `NavigationItem` and `MenuItem` are `navigation.Group`, `navigation.Item` and `navigation.MenuItem`, and the interfaces that a Go action implements are `action.Record`, `action.Bulk`, `action.Form`, `action.Resource` and `action.Page`. A builder whose concept's name holds its kind keeps it whole, as `form.TextInput`, `table.TextColumn` and `entries.TextEntry` do, so the name matches Filament's and Rust's.
- **Enums.** A Rust enum's variant is a Go constant that carries its type's name (`halogen.OperationEdit`, `form.RelativeDateToday`). Where Rust's name would read in Go as a type that Laravel for Go already gives, the Go type names what sets it apart: Rust's `form::Date`, today or now, is Go's `form.RelativeDate`, since `date.Date` is Laravel for Go's calendar day. A Rust enum whose variants hold data is a Go struct whose constructors carry the type's name as the constants do: Rust's `Is::Null` and `Is::Above(value)`, what a tab's `constraint` keeps, are Go's `table.IsNull()` and `table.IsAbove(value)`. These `Is` functions construct an `Is` and are no predicates.
- **Getters and predicates.** A getter is named for what it returns, with no `get_` or `Get`, and never like a setter: `Table::for_user(user)` returns the table as a user sees it. A predicate starts with `is_`, `has_`, `can_` or `should_` (`Is`, `Has`, `Can`, `Should`), as `has_soft_deletes()`, `can_queue()` and `is_all_records()` do; a relation that takes an argument may be a verb, as std's `contains` and `starts_with` are. A map-like accessor is `get` and `set` in both, as `FormData`'s `Get` and `Set` are, after std's `url.Values`.
- **A method with more arguments.** Outside the setter families, `_with` keeps laravel-rust's sense of "with these extra arguments" in the test kit and the catalog, as laravel-rust's `abort_with` and Laravel for Go's `AssertFailedWith` do: `export_with(choice)`, `message_with(replacements)`.
- **Case.** Rust writes an acronym as one word (`UrlAction`, `PanelId`), and Go keeps an initialism in one case (`URLAction`, `PanelID`, `GTE`), as each language's guide asks. A wire string never changes for either.
- **Names follow the language's guidelines before Filament's.** Filament gives the concept's name (`modal_heading`, `record_url`, `navigation_parent_item`); the Rust API Guidelines, laravel-rust, Effective Go and Laravel for Go give its form. A name that only Filament's PHP overloading explains takes the family's suffix here: Filament's `label(fn ..)` is `label_with`, its `bootUsing` is `on_boot`, its `disableOptionWhen` is `disabled_options_with`, and its `createOptionForm(fn ..)` is `create_option_form_with`.

## Where Go's shape differs

Rust's builders lean on what Go lacks: derive and attribute macros, tuples, enums that hold data, and generic functions whose type arguments come from a turbofish alone. Each of these Go spellings keeps the concept's word and takes the shape that Go allows, and the panel checks at boot what Rust's compiler checks.

| Concept | Rust | Go | Why |
|---|---|---|---|
| A field of the model | `TextInput::new(Product::name)` | `form.NewTextInput(&p.Name)` inside the function that receives the probe `p` | Go has no typed column paths, so a builder takes the address of a field of the probe, a `new(M)`, which the panel resolves to its column through `db.Fields` at boot; a pointer into another value is refused there |
| A field named outside the probe's function | `item_label(Speaker::name)`, `record_title_attribute = Product::name`, a relation manager's `Order::items` | `ItemLabel(func(item *I) *V)`, `RecordTitleAttribute(func(p *M) *V)`, `NewRelationManager[U](func(o *O) *[]R)` | A field's address exists only inside a function that holds the probe, so a setting declared outside one takes a function from the probe to the field |
| A related model's column | `TextColumn::relationship(Order::customer, Customer::name)` | `table.NewRelationshipTextColumn(&o.Customer, "name")`, as `entries.NewRelationshipTextEntry` and `table.NewRelationshipSelectFilter` do | The probe's relation fields are nil, so no related struct holds a field to point to; the panel checks the name against the related model's columns at boot (`Customer has no nme column`) |
| An item's, a block's or a filter form's fields | `Repeater::schema(\|form\| ..)` over `#[derive(Input)]` keys, `Builder::block(ContentBlock::heading, ..)` | `Schema[I](func(item *I) []form.Component)`, `Simple[I]`, `form.NewBuilderBlock[B](name, func(block *B) []form.Component)`, `RepeatableEntry.Schema[I]`, `QueryFilter.Schema[I](func(i *I) *form.Form)` | Go has no derive, so the item, the block's data or the input is a plain struct whose probe the builder hands the function, as a resource's form function receives the model's; a block is named by its string, where Rust's typed key comes from `#[derive(Blocks)]` |
| An enum's options | `options(OrderStatus::options())` from `#[derive(HasOptions)]`, `enum_options()` | `EnumOptions(models.OrderStatuses...)` over `form.Labeled`, or `Options(form.Option(value, label)...)` | Go has no derive, so an enum's labels come from its `Label() string` method, and the caller lists the constants it offers |
| Values mapped to colors, labels or icons | `colors(Stage::colors())`, `labels(..)`, `icons(..)`, lists of pairs | `Colors(table.ValueColor(value, color)...)`, `Labels(table.ValueLabel(..)...)`, `Icons(table.ValueIcon(..)...)` | Go has no tuples, so each pair is a value that its constructor builds; the pair's value is `any`, so its type isn't tied to the column's as Rust's `K: Into<V>` is |
| One setting per pair | `floating_toolbars([(RichEditorNode::Table, &[..])])` | `FloatingToolbar(node, tools...)`, once per node | Without tuples, a list of pairs becomes one call per pair, named in the singular |
| A query that the resource computes | A method marked `#[tab]`, `#[ternary]` or `#[filter("name")]`, named by `Tab::query`, `TernaryFilter::query` or `QueryFilter::new` | `Tab.QueryFunc(func(query, user))`, `table.NewQueryTernaryFilter(name).QueryFunc(func(query, user, value))`, `table.NewQueryFilter(name).QueryFunc(..)` | Go has no attribute macros, so the method is a function that the builder takes; the panel checks its model and user against the resource's at boot |
| A filter form's query | A `#[filter("name")]` method over the input | `QueryFilter.QueryWithFunc(func(query, user, input))` | Its function takes the form's input beside the query and the user, and `QueryFunc` already names the other shape; the name departs from the rule that `With` in Go names a derived copy, and stays open until a rename settles it |
| A tab's constraint | `constraint(Order::total, Is::Above(100))` | `Constraint(&o.Total, table.IsAbove(100))` | Go's enums hold no data, so `Is` is a struct with a constructor per variant, each carrying the type's name |
| An action | `add::<Publish>()`, `call_action::<Publish>()` | `action.NewRecordAction(Publish{})`, `NewBulkAction`, `NewFormAction`, `NewResourceAction`, `NewPageAction` | Go infers type arguments from a call's arguments, unifying an interface's methods with the argument's (the Go spec's Type inference), so the action passes as a zero value from whose methods its model, user and input are inferred; a place that only names an action the resource offers takes its type, as `TextColumn.Action[Publish]()` and an entry's `SuffixAction[Publish]()` do |
| A host's component | `render_hook::<C: HookComponent>(hook, props)`, `render_hook_with::<C>(hook, \|hook\| ..)` | `Panel.RenderHooks(halogen.NewRenderHook[U](hook, "forge-deadlines").Props(..).PropsFunc(..))`, `entries.NewCustomEntry(&p.Rating, "rating-stars")` | A component is named by the name its asset module registers it under, and `halogentest.AssertCustomProps` checks its props against its `<name>.schema.json` in a test, where Rust's `HookComponent` type carries both for the compiler |
| A resource a setting names | `resource::<PostResource>()`, `navigation_parent_item = PostResource` | `Resources(posts)`, `NavigationParentItem(posts)`, the value that the panel registers | A Go resource is a value of `Resource[M, U]`, not a type, so a setting names the registered value itself |
| A file's size | `min_size_kb`, `max_size_kb`, `file_attachments_max_size_kb` | `MinSize(kilobytes)`, `MaxSize(kilobytes)`, `FileAttachmentsMaxSize(kilobytes)` | Go keeps Filament's `minSize` and `maxSize` and names the unit in the parameter, Rust in the name; one of the two changes |
| A select filter's empty choice | `has_empty_option()` | `EmptyOption()` | Go spells the flag `X()`; Rust's name takes Filament's `hasEmptyOption` argument and reads as a predicate under this grammar; one of the two changes |
| A list's table column | `form::TableColumn`, `entries::TableColumn` | `form.NewRepeaterColumn(label)`, `entries.NewTableColumn(label)` | Go's form names the column after the wire's `RepeaterColumn`, its entries after Rust's type; one concept has two names until one changes |
