# Halogen for Laravel PHP

What is particular to the PHP implementation. The [root guide](../AGENTS.md) holds everything that the languages share and applies here too. Run Composer in this directory, the package `halogen/halogen`. A release publishes it to Packagist.

## Layout

| Path | Contents |
|---|---|
| `src` | `Panel`, the `PanelProvider` that a host extends to register one, `Discovery`, which finds the classes of `discover()` and caches them, `Renderer`, `Resource` with its hooks, `Notification`, and `Declarations`, the boot check that lists every problem in one `InvalidDeclarations`. A `DeclarationCheck` holds what one check found, and a class of each area, such as `Form/FormProblems` and `Table/TableProblems`, looks for it |
| `src/Eloquent` | How a declaration names a model's columns and relations: `Columns`, `Column`, `Relation`, `RelatedColumn` and `Aggregate`, a relation's count, existence, sum, average, maximum or minimum. `Dialect` writes the SQL of a search and a sort for each engine, `SearchFolding` folds SQLite's text, and `TableColumns` reads what a table's columns take |
| `src/Form`, `src/Table` | The builders of fields, layouts, columns, filters and tabs, a panel's `FormDefaults`, a field's rules (`HasRules`) and state (`HasState`), the lists of items (`ListField`), whose fields `FormTree` finds by place and by path, a form's conditions, `field()`, which a condition reads a value with, and a decimal column's average |
| `src/Entries` | An infolist and its entries. `ShownInfolist` is what one reader sees of it |
| `src/RelatedValues` | A field's value that no column of the record holds: `RelatedValue`, which a host or a plugin extends, the interfaces that say what else it does, and what each gets. `Http/RelatedFields` reads, checks and writes them for a form |
| `src/RichContent` | A rich editor's content: what the sanitizer keeps (`ContentRules`, `ContentHtml`), Markdown, custom blocks, and `RichContentRenderer`, which a host shows it with |
| `src/Attributes` | What a host's class says of itself for everyone: `Navigation` and `Slug`, which the base methods read through `ClassAttributes`, and what the boot refuses of them. Labels and whatever a user or a request decides stay methods |
| `src/Navigation` | The sidebar's groups and items, the user menu's, the badges, and `Sidebar` and `NavigationProblems`, which build and check them |
| `src/{PanelPage,FormPage,CustomPage,Dashboard,RecordPage,RecordFormPage,Cluster,AssetModule}.php` | The pages that a host adds, to the panel or to a record, the clusters that hold them and the scripts of its own components |
| `src/Files` | Uploads and stored files: the disk of a field (`FileStorage`), a waiting upload and its token (`Uploads`), what a save stores and deletes (`FileSaves`), a file's type by its content (`FileType`), its names (`FileName`) and who gets its URLs (`RecordFiles`) |
| `src/Action` | Actions: `Action`, `BulkAction`, `BulkCollectionAction`, `ResourceAction` and `FormAction`, which a host extends, the `Definition` of how one shows, the built-in ones, and what a run answers |
| `src/{RelationManager,RelationGroup,ResourceRelationManager}.php`, `src/Relations` | A relation manager, which a host extends, the tabs that hold several, and how one reads, links and writes the related records |
| `src/Doctor`, `src/PanelChecks.php` | What `halogen:doctor` reports and the readiness route answers with, and every check of a panel, which the boot, `halogen:cache` and the test kit share |
| `src/Console`, `stubs` | `halogen:install`, `halogen:cache` and `halogen:clear`, which `optimize` runs, `halogen:doctor`, `halogen:lang`, `halogen:prune`, `make:halogen-user` and the generators of a resource, a relation manager, an action, a page, a dashboard, a widget, an export, an import, a cluster, a component, a plugin, a theme and an icon set, with their stubs. A host's `stubs/halogen` replaces them. `stubs/package` holds what the repository of a plugin, a theme or an icon set has for PHP, and `stubs/plugin` the copy of what it has in every language |
| `src/DevMcp`, `resources/dev-mcp`, `resources/boost` | `halogen:mcp`, the development server on `laravel/mcp`: its tools (`Tools`, `doctor` over `src/Doctor`), the docs' search (`Docs`), the panels as declared and as a user gets them (`DevelopedPanels`), and `server.json`, a copy of `conformance/dev-mcp/server.json`. `resources/boost` holds the guidelines and the skill that Boost installs in a host |
| `src/I18n` | The messages in each language with a panel's own (`Catalogs`), the names that Halogen derives (`Words`), the validator's messages (`PanelTranslator`) the zone that a page shows its times in and what a panel sets of all these (`LanguageSettings`) |
| `src/Widgets` | The widgets that a host extends, their `Context` and `Placement`, the figures of a query (`Stat`, `Trend`, `Partition`), and `WidgetProps`, which sends a page's widgets with their data |
| `src/DashboardLayouts` | How a user arranges a dashboard: the model, and `Arrangement`, which reads a layout against the declared widgets and says what a write stores. `Http/DashboardLayouts` reads and writes a user's own |
| `src/Notifications`, `src/NotificationAction.php` | The bell: what a stored notification keeps and the panel's settings. `Http/UserNotifications` reads and marks a user's own |
| `src/Accounts` | The pages of an account that a host extends (`Login`, `Registration`, `ResetPassword`), the links that a mail carries, and the throttles, the password broker and the password confirmation behind them. `SocialLogin`, `EmailChange` and `Impersonation` run the logins through Socialite, the changes of address and the admins who act as others |
| `src/Authorization` | The checks of a panel: what the policies' abilities are called (`AbilityNames`), where the panel asks each (`AbilityList`) and the list that a host reads (`PanelAbilities`) |
| `src/Export`, `src/Imports`, `src/Transfers` | A list's export and import: the builders (`Exporter`, `Importer`, their columns and a `Format`), what reads and writes a file, and the queue's jobs. `Transfers` holds what both share: where a file is, who asked for it, and the panel, the tenant and the user that a job takes up again |
| `src/Discussions` | The messages on a record or a page: who may read and write them (`DiscussionAccess`), the threads, the mentions, and the jobs that tell a user |
| `src/Collaboration` | The drafts of collaborative rich text: who may join one (`DocumentAccess`), what it keeps, and `Yjs`, which merges its updates |
| `src/Icons` | An icon picker's search and drawings, and an icon set's rules |
| `src/Appearance`, `resources/{contrast,theme-contract}.json` | A panel's colors, fonts and themes. `Stylesheet` reads a theme's CSS, `ThemeFiles` finds what the boot refuses, and `ThemeCheck` what the theme contract does, from copies of core's two files |
| `src/Http`, `resources/views` | The panel's routes, its own middleware group, the login, a resource's pages, lists, options, live fields, writes and actions, the pages' shared props, the bundle and the root view |
| `src/Ai` | What programs reach: a resource's exposure (`ProgramAccess`), a `Grant`'s scopes, resources and tenants, the `AccessTokens` on Sanctum's model, and `ProgramEntry`, which signs a request in as its token's user. `OAuth` is the authorization server: its clients, consents, codes, tokens and consent page. `Tools` are the seven tools that an AI client calls, whatever carries them |
| `src/Assistant` | The assistant on `laravel/ai`: the builder (`Assistant`), an answer's run (`Answering`, `Run`, `Steps`, `Transcript`), each step of the model with the wires that read it (`Model`), the conversations with their proposals (`Conversations`), what a user shares and may spend, and `Toolboxes`, the tools of `src/Ai` as the user's own |
| `src/Screens` | The screens that the assistant composes: a part's faults and data (`ScreenReader`, `ScreenLists`, `ScreenAggregates`), the tool that shows one, and those that a user saved |
| `src/Mcp` | The MCP server on `laravel/mcp`: its routes, the methods that list and call the tools, the user's confirmation, the tasks that follow a queued run, and the screen that a client draws from the renderer's document |
| `src/Stores` | Record stores: `RecordStore` and the interfaces that say what one does, which a host implements. `StoreQuery` answers a resource's queries from a store, `StoredRecord` is each write's way to one, `StorePages` reads a list, and `StoreProblems` what the boot refuses |
| `src/Records` | The records, the actions and the relations as a program reads and writes them. `ProgramGate` asks the exposure, the grant and the policy, in this order. `UserRecords` is what the application's own code reaches them through, as one user |
| `src/Api`, `src/ResourceWithoutPages.php` | The HTTP API: its routes and middleware, the problem details, the entity tags and the OpenAPI document |
| `src/Security` | The Content Security Policy and its reports, the session's lock and what goes to the log |
| `src/Tenancy` | The tenant of the URL: what the host's models implement, who may open one, `CurrentTenant`, and `TenantOwnership`, which keeps a resource's reads and writes to it |
| `src/Events` | What a listener may log: a record's write, an action's run, a refusal, an export's download and an import's end. The login's events are Laravel's |
| `src/Testing`, `resources/contract` | The test kit: `InteractsWithPanels::panel()`, whose resources and relation managers a test visits and writes to, `HalogenPage`, which reads and asserts a page, `PanelResponse`, which asserts a write, the assertions that a renderer, a plugin, a theme and an icon set conform, and `HttpCases`, with the copy of `contract/v1` that it checks each page against |
| `src/Schema` | The wire's types, one for each definition of `contract/v1` that PHP code uses. Each is `@internal`, since a builder of the same name often stands beside it, except the enums, `Expr`, which a field's conditions take, and the values that a host makes: `CustomColor`, `CustomIcon`, `NavigationBadge`, `PageHeading`, `GlobalSearchResult` and `NumberFormat`. `Icon` is generated |
| `src/Support`, `resources/codes.json` | Wire names, ability names, the names stored in Laravel's columns, colors, phone numbers, and the codes of countries, currencies, languages and time zones with the regions' first weekdays, a copy of `conformance/vectors/codes.json` |
| `src/PHPStan`, `extension.neon` | The extension that types `$post->title` for a host's analysis. `phpstan/extension-installer` loads it |
| `react`, `vue`, `svelte` | A namespace for each renderer, such as `Halogen\React`, and its test. Nothing else in the package names a UI framework, but for the installer |
| `dist`, `mcp` and `stubs` of each renderer, `resources/lang`, `resources/icon-nodes.json`, `docs` | CI's copies of the bundle, the stubs of a host's components, the catalogs, the icons' drawings and the docs. Pull requests leave them out |
| `examples/demo` | The Forge in PHP, an application of its own with its `composer.lock`, on the package in this directory. It reads what every Forge shares from [`examples/forge`](../examples/forge/README.md). Its `tests` run `conformance/http` and `conformance/dev-mcp/cases.json` |
| `examples/shop` | Shop in PHP, another application, with the docs' samples in `docs/`. Its `tests` run `smoke/` and `samples/` of `conformance/http` and compare each sample with its scene |
| `tests` | Pest, under Testbench. `Fixtures/Newsroom` is a panel with tenants, `Fixtures/Academy` one with a trash, nested resources, lenses and a record's own pages, `Fixtures/Campus` the same records with broadcasting and queued runs, `Fixtures/Wire` two that programs work in, one of them without pages, and `Fixtures/Desk` one with actions of the host's own and lists of each kind. `Fixtures/Archive` has two panels of records with files, and `Fixtures/Studio` pages, clusters, infolists and components of the host's own. `Fixtures/Dashboards` has a home and two dashboards. `Fixtures/Festival` has lists of items and editors. `Fixtures/Bureau` has discussions and collaborative text. `Fixtures/Faults` holds the declarations that analysis and the boot check must refuse. `RendererTestCase` holds what the test of each renderer runs. `Contract` runs the corpus, the presence cases and samples of each type against `contract/v1` and the types. `VectorsTest` runs `conformance/vectors`, and `Http/CodesTest` its cases of codes. `Parity` declares the corpus files that `ParityTest` builds. `Console` runs each generator in a copy of Testbench's skeleton |

## Commands

| Area | Command |
|---|---|
| Install | `composer install` |
| Format and lints | `vendor/bin/pint --test`, `vendor/bin/phpstan analyse`, `composer validate --strict` and `composer audit`. `vendor/bin/phpstan analyse --configuration=tests/Fixtures/Faults/phpstan.neon` finds each fault of the fixtures by the error that its line names in `@phpstan-ignore` |
| Tests | `vendor/bin/pest` with a file's path. The whole suite runs in several processes, each with its own database: `vendor/bin/testbench package:test --parallel` in the package, `vendor/bin/pest --parallel` in The Forge, `php artisan test --parallel` in Shop. A process loads its own files alone, so a function that two of them call goes in the package's `tests/Helpers` or an application's `tests/Pest.php` |
| The Forge and Shop | The same Pint, PHPStan and Pest in `examples/demo` and `examples/shop`, each after its own `composer install` |
| The official plugins | In `../plugins`, as the [root guide](../AGENTS.md#the-official-plugins) says |
| After a change to the contract's icons | `composer icons` |

`tests/Http`, `react/tests`, `vue/tests` and `svelte/tests` read CI's copies. Write them with `npm run copies` at the root, and run `npm run copies:restore` before a commit.

Before a push, run Pint, PHPStan and the tests of what you changed.

A pull request runs them on PostgreSQL and PHP 8.4, with the versions of `composer.lock`. The night runs them on the other engines, SQLite among them, on the oldest versions that `composer.json` allows, and on the latest with PHP 8.6.

## Rules

- **Never use what `laravel/framework`, PHPStan or Larastan marks `@internal`,** and never reach private state through reflection or `Closure::bind`. All of Larastan is internal.
- **Mark a method `@internal` where the one that it overrides is.** CI's check of breaking changes and an editor read each method's own mark. `tests/InternalMethodsTest.php` finds one without it.
- **Pin Laravel's floor in `composer.lock`.** Raise it, `composer.json`, and The Forge's and Shop's two together. PHPStan, Larastan and Pint are exact in `composer.json`, since a release of each changes what it reports.
- **Take a release once it's a week old,** unless the older ones have an advisory.
- **Keep the panel's routes on Halogen's middleware group.** Never add the host's `web` group.
- **Hold no request's state** in a singleton or a static property, since Octane keeps both for the next request. Take the `Request` as a parameter of the controller's method, and never in a constructor.
- **Build what the request asks for.** A page's prop is a closure, or stands behind `Reload::asks()` where its value decides whether it's there. A reload of the bell draws no form. The boot and `PanelRoutes` build none either.
- **Ask the gate through `Answers`,** which keeps an answer for a request that reads and asks again in a write, a job and a command.
- **Read a file of the package through `JsonFiles`,** which `halogen:cache` compiles.
- **Start each read and each write of a record from `Resource::scopedQuery()`,** then ask the policy through `ResourceAccess`. A write asks again on the locked row, in its transaction.
- **Read a list through `ListTables` and `ListQuery`,** which leave out what the user doesn't see. A search, a sort, a filter or a tab over it would tell its values. Read a searched text through `ListSearch`. Run a host's query closure in a nested `where()`, and keep related records to the tenant with `TenantOwnership::scopeRelated()`.
- **Keep each read to the tenant.** `scopedQuery()` does, and reaches nothing where no tenant is known. Read a related model through its resource's too, as `RelatedRecords` does, and never through its own `newQuery()`. A write calls `TenantOwnership::check()` last in its transaction.
- **Run an action through `ActionRunner`,** which asks for its visibility and its ability again on the locked row. Look one up through `ResourceActions`, which finds only what a page places. Mark a parameter that holds what a user typed as `#[SensitiveParameter]`, and keep it out of events.
- **Reach a nested record through its parent.** `NestedResources::under()` finds the parent in its own scope and asks for `view`, and `Resource::under()` keeps the scope to it. `RecordWriter::hold()` asks again on the locked parent. A route of a nested resource goes through `BindParent`.
- **Run a host's own write inside `RecordWriter`,** which asks the policy on the locked row before it, and counts the version and checks the tenant after it. Never call `saveRecord()`, `deleteRecord()` or a button's write from a controller.
- **Find a record in the trash with `reachedQuery()`** only where an action or a filter says so. Every other read uses `scopedQuery()`, which leaves the trash out.
- **Reach a related record through its owner.** `BindRelationManager` finds the owner in its own scope and asks its policy first. A related record outside the relation is a 404. `RelationLinks` attaches and associates: it asks the policies of both sides, in one transaction over locked rows.
- **Read a choice through `FormChoices` and `RelatedRecords`.** The first refuses a field that the user can't choose in, and the second asks the related resource's `viewAny` and query. `RelatedRecords::rule()` checks each key that a write adds.
- **Read and write the records of a repeater, of a layout over one related record and of a join row through `RelatedItems`.** It scopes them to their own resource, asks its policy before each write and checks the tenant after it.
- **Build a page's URL with `PanelResources::url()`,** which adds the tenant and opens a simple resource's modal.
- **Send only what the page declares.** `RecordValues` writes a record's values, and never what the model hides.
- **Write a cell, a card's move or an order through `RecordWriter`,** with what `CellWrite` says of the column. The answers come from the locked row and the form's field, never from what the list showed.
- **Write a record of a store through `StoredRecord`.** Its connection keeps what waits for a commit and refuses a query, so code that reads the model's table fails in place of finding nothing. A resource over a store starts from `scopedQuery()` too.
- **Feed a table that no model stores through `TableSource`.** `SourceResource` gives it the checks of a resource, with the page's abilities.
- **Read an infolist's values through `RecordEntries`,** on every surface that shows one. It leaves out what the reader may not see, with its label and its icon.
- **Refuse a locked record's save through `authorizeSave()`,** which every write, upload and live field of a record asks. A relation manager's record is locked as its own resource locks it.
- **Treat a page as `PageResource` does.** A `FormPage` goes through the resource's forms, options, live fields and actions, with no record. A record's own page saves through `RecordWriter::submit()`, on the locked record.
- **Send a page's widgets through `WidgetProps`,** which leaves out the name and the data of one that the user may not see, on every reload. A widget reads records through `Context::scope()`, which keeps them to the tenant and the resource.
- **Read a dashboard's filters through `DashboardFilters`,** which checks them as a form's values and takes them from the URL's query alone.
- **Reach a stored notification through `UserNotifications`,** which starts from the user's own.
- **Reach a discussion through `DiscussionAccess`,** which asks the record's policy, or the page's ability, on each request and in each job.
- **Join a collaborative document through `DocumentAccess`,** which admits whoever the Edit page would let write the field. A save never reads the draft: it checks what the form sent.
- **Inject into a controller only what its route fixes.** Laravel keeps the controller on its route, so read a record from the request.
- **Get a stored file's URL from `RecordFiles`,** on every page and in every answer. It signs a private file's only for a user who may view the record, and only for a path that the same answer shows. `FileLinks` checks nobody.
- **Take a file from a request as a token of `Uploads`,** which its user, panel, session and field bind, or as a path that the record holds in the field. `FileSaves` checks both, on the locked row.
- **Read what a file is from its content.** The browser's name and type are the sender's to choose. `FileController` shows only the types of `FileType` and downloads the rest, so an SVG or a page never runs in the panel's origin.
- **Delete a file after the commit,** through `FileSaves`, which keeps one that another record holds.
- **Read an action's modal through `ActionForm`.** `RecordForm` checks its fields as it does a page's. A run tries the current password before its transaction, and the action never gets it.
- **Send each icon's drawing** with what names it, through `IconDrawings::in()`. The browser draws no other.
- **Refuse with an exception.** `Failure` answers it with the error page, or with a toast on the page that sent the write.
- **Declare a model's column through `Columns`.** A builder states the values that it takes in its `@param`, as `Column<Model, bool>`, and in `accepts()` for the boot check.
- **Clean a value in `Field::clean()`,** which runs before conditions, rules and `unique`. `hydrate()` and `dehydrate()` convert between the model's value and the wire's. The host's closures of `HasState` run around them, and read and return JSON's values.
- **Validate and authorize a write in `RecordSave`, in `OptionSave` for an option form, or in `ActionRequest` and `BulkActionRequest` for an action,** which the container resolves before the controller. A Precognition request ends there, so whatever writes or counts stays out of it.
- **Read a submitted form through `SubmittedForm`** in a rule that compares fields. A message may show another field's value only where the user sees that field.
- **Read a form's texts as they were typed.** `TakesText` trims them, and Laravel's `TrimStrings` skips the routes that take a form, which `HalogenServiceProvider` names. Otherwise `withoutTrim()` would do nothing.
- **Read a form's fields from `Form::$fields`,** which holds those inside its layouts. Each has its layouts' conditions and abilities already, so a check of a field needs no look at what holds it.
- **Give each reader a `ShownForm`** from `ResourceAccess::form()`. It leaves out a field or a layout that the user may not see.
- **Take the page's zone from `Timezone::current()`,** and a message of Halogen's from `Catalog::current()`. The panel leaves the application's own locale as it was once the request ends.
- **Write a wire type by hand** as a `final readonly class` that extends `WireObject`, with the definition's name and the wire's property names. `tests/Contract` compares each with its definition. Add one when code builds or reads it, since a definition needs none.
  - A property that may be absent takes `Absent`. An object whose keys are data is a `Map`.
  - `TAGS` holds the constants that every value writes, such as `component`. `SPREADS` names the properties whose own properties the wire holds in their place, such as a field's `fieldBase`.
  - A union of objects is an interface. A member that the contract describes in place is named after both, as `ExprAnd` is.
- **Write `@extends \Halogen\Resource<Post>`** in full. Pint turns `Resource<Post>` into `resource<Post>`.

## Names

| A setter takes | Name |
|---|---|
| A fixed value, or nothing for a flag | `x($value)`, `x()` |
| Nothing, to turn off a default | `withoutX()` |
| An `Operation` | `xOn` |
| An expression, evaluated in the browser and on the server | `xWhen` |
| A closure, run on the server | `xUsing` |
| A policy's ability | `xFor` |
| A container's size | `xFrom` |

- Construct with `make()` or a named constructor such as `Select::relationship`.
- Name a callback `onX`, `beforeX` or `afterX`.
- A parameter's name is API, since a host may pass it by name.

## Code style

- Follow Pint's Laravel preset, with `declare(strict_types=1)` in every file but a migration.
- Keep PHPStan at its highest level with no baseline.
- Write a doc block only for a type that PHP can't express.
