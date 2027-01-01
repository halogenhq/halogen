# Decisions

The decisions in force, each with its reason. A number never changes or comes back, so code, docs and specs can cite it. When a decision changes, rewrite its entry. When another replaces it, delete it. Git has the earlier text and the measurements.

## What Halogen is

### D85: Halogen is the admin panel for Laravel, in every language Laravel ships

- **Laravel, not a list of languages.** Halogen runs on Laravel Rust, Laravel Go and Laravel PHP, and on any language that Laravel adds. A backend outside Laravel is out of scope.
- **One line, with no language in it:** "Open-source admin panels for Laravel." It describes the repository, the organization, the site, the crate `halogen` and the Go module. Every other package ends its description with "for Halogen, open-source admin panels for Laravel".
- **A page that says what Halogen runs on** names the languages in its text, never in a title or a registry description.
- **Words.** Text for users says "Halogen for Laravel Rust", or "in Rust" once the context is set. Text for contributors says "the Rust implementation". Data keys and controls say `language`, with the values `rust`, `go` and `php`. Nothing calls a language's code an edition.
- **Languages are a list.** Code that names each language reads one list, so that a language is added as an entry.
- **Each official plugin covers every language** (D67).

Why: Laravel calls its languages an implementation detail and adds them over time. An identity that names them would change at each addition, and a Rust reader takes "edition" for the one in `Cargo.toml`.

### D102: Halogen has an aim of its own beside Filament

Filament's Neo and Halogen overlap in most of what they offer. Halogen is for:

- **A panel to rely on from the first install.** Stable releases, upgrade guides, docs and applications that run on it come before the next feature.
- **No frontend to build.** The panel ships its own, and the host needs no Node.
- **React, Vue or Svelte.** The three draw the same panel (D57), and a feature is done when all three have it.
- **No race with Neo.** A feature goes in because the people who run a panel need it, never because Filament has it or lacks it.
- **Filament is credited.** Many names and ideas come from it, and the README says so. Halogen claims neither to be first nor to have thought of them alone, and doesn't compare itself to an unfinished Neo.

Why: a race for the longest list of features would cost what a team chooses Halogen for.

### D46: Independent, complete and AI-forward

Halogen is independent and under the MIT licence. It competes on four things at once:

- **Type-safe:** builders bound to typed columns, relations and actions (D7, D21, D26).
- **Complete:** Filament 6.x's features, and what Nova, React-Admin and Refine do better (D16).
- **Fast:** a real SPA on Inertia 3 (D33), measured (D74).
- **AI-forward in core:** the MCP server (D47), AI access (D48, D49), generated screens (D50), the assistant (D51) and the development server (D52), all free (D34).

It follows standards rather than protocols of its own: MCP, MCP Apps, OAuth 2.1 as MCP profiles it, and the AI SDK's UI message stream. Any MCP client then works with a panel.

Why: Laravel's author announced interest in a free, AI-forward admin for Rust and Go, which would compete for the same users.

### D34: Open-core boundary

- **Core is free and complete.** It has the write events and the activity log, saved views, private or shared, the plugin platform, and all of Halogen's AI. The official plugins are free too (D61).
- **Nothing paid is built until Halogen has users.** A paid product would build on core's contracts and never take a feature that people reach for daily.
- **Community authors may sell their plugins.** The directory links to where they are sold, and Halogen takes no part in the sale (D65).

Why: what a team uses each day decides whether it trusts a panel.

### D23: Best of each, native to each language

Filament is the reference for coverage and names, and not a spec to clone. Halogen takes the best idea from Filament, React-Admin, Refine, Inertia, TanStack, shadcn and Laravel. It designs each concept once, for every language: what it is, its name and what it guarantees are the same, and only how it is written follows the language (D7).

A guarantee that one language gives at compile time and another at boot is the same guarantee, and the docs say where each checks it. A phase spec says why where the design departs from Filament's.

Why: Halogen wins by being better, not by being a port.

### D62: One Halogen in every language

- **One product** over every Laravel, with one design and nothing bolted on for a language.
- **A neutral contract.** The wire is JSON Schema that no language owns (D1).
- **A symmetric layout.** `contract/`, `conformance/`, `packages/`, `plugins/`, `docs/`, `examples/` and `roadmap/` are at the top, beside a directory for each language.
- **The Go module is `halogenhq.dev/halogen`,** served from `go/` through a `go-import` meta tag on halogenhq.dev.
- **One version and one release** (D8).
- **Five conformance suites** over neutral JSON data, which each language's own test runner reads:
  - contract: validation and round trips of the corpus and the presence cases;
  - renderer: the corpus and the element cases (D57);
  - builder parity: the same declaration emits the same JSON (D31);
  - HTTP: requests and responses against each Forge;
  - browser: one Playwright suite, pointed at each backend.
- **An accepted difference between languages is data in the case,** with a note that says why.
- **One vocabulary.** Only case and mechanism differ (D6, D7).

Why: the languages of Laravel share their docs, their releases and their breaking changes. One product reaches all of them with one set of guarantees.

### D55: Filament's cross-language specification is 1.0's parity contract

Halogen 1.0 covers the initial scope of Filament's draft [specification](https://github.com/filamentphp/filament/tree/5.x/specification) at commit `bc124d5`, in every language, record collaboration and the agent and API interfaces included.

- **It is a list of capabilities, not an API.** Halogen meets each its own way, and copies neither the specification's terms nor PHP's methods.
- **Its later scope stays later.** Later revisions are read for ideas and open no task by themselves. New features follow D102.

Why: users measure an admin panel on Laravel against Filament, so 1.0 leaves no gap in what the specification asks.

### D16: What 1.0 holds

Halogen 1.0 is complete and production ready rather than a minimum: the specification's scope (D55), what Nova, React-Admin and Refine do better, a design system (D45), three renderers (D57), the plugin platform and the official plugins (D61), AI in core (D53) and the HTTP API. PostgreSQL, MySQL, MariaDB and SQLite are production targets.

A phase that 1.0 needs is done and verified first. The Backlog holds only what no phase owns. D91 says when 1.0 comes.

Why: people judge an admin panel by the first thing that they miss in it.

### D53: AI is in v1

All of Halogen's AI is in 1.0: AI access, the MCP server, the assistant with its screens, and the development server. Every part is stable then (D60).

Why: AI in core is one of the four things that Halogen competes on (D46).

### D60: What 1.0 promises

- **Everything,** on the same compatibility terms in every language: the panel, AI access, both MCP servers, the assistant and its screens, and the HTTP API. No part is experimental.
- **A language that D91's review names** may still change after 1.0, and the support policy names it.
- **The assistant's provider layer** may change in a minor until it is on Laravel's AI SDKs in Rust and Go. That happens before 1.0, so 1.0 waits for it (D51).
- **The schema is frozen last,** after everything that writes to the wire.

Why: a feature that 1.0 leaves out of its promise is one that a host can't build on.

## Names and builders

### D10: Vocabulary comes from Filament 6.x

A concept that Halogen shares with Filament has its Filament 6.x name. A name that Filament deprecated is out, such as `BadgeColumn`, `BooleanColumn`, `Placeholder`, `bulkActions` and an action's `form`.

Why: people who know Filament find their way, and a rename after 1.0 would break the schema.

### D7: Form comes from each language and its Laravel

Filament says what things are called. Each language and its Laravel say how they are written, and a concept has one name in every language, in that language's case.

- **Constructors:** `TextInput::new` in Rust, `form.NewTextInput` in Go, or `New` where the package names the type, and `make` in PHP.
- **Arguments are typed, not strings:** enums and constants, columns (D92 for PHP) and relations (D21).
- **Setters are named by what they take,** with one suffix for each kind of argument and never an overload. `.agents/skills/halogen-components/references/vocabulary.md` has the grammar, with each language's affixes.
- **A callback** is `on_x`, `before_x` or `after_x`. Laravel's validation names keep Laravel's spelling.
- **Commands** carry the package's name: `make:halogen-*` and `halogen:*`.

Why: a host reads Halogen's code beside its own, so it follows the conventions of that code.

### D6: Naming conventions

Where conventions disagree, this order wins: the language's own guidelines, its Laravel's docs and skeleton, the Laravel React starter kit and shadcn for frontend files, then Filament for concepts (D10).

| Area | Convention | Example |
|---|---|---|
| Packages | kebab-case with the `halogen` prefix, or the `@halogenhq` scope on npm; a renderer is an npm package and a package per backend, named after its framework (D57) | `halogen-schema`, `@halogenhq/core`, `halogenhq.dev/halogen/react` |
| Rust | An acronym as one word; `new`; predicates `is_`, `has_`, `can_`, `should_`; opt-outs `without_` | `can_view_any`, `without_login`, `UrlAction` |
| Go | An initialism in one case; `NewX`; no `Get`; predicates `Is`, `Has`, `Can`, `Should`; opt-outs `Without`; enum constants prefixed by their type | `CanViewAny`, `URLAction`, `OperationEdit`, `ErrUnknownColumn` |
| Handlers and middleware | Laravel's resource verbs and middleware names | `index` to `destroy`, `show_login`, `HandleInertiaRequests` |
| Views and assets | Lowercase namespace | `halogen::app`, `/vendor/halogen/*` |
| URLs | Laravel's resource routes, kebab-case segments, plural slugs | `/admin/posts/{key}/edit` |
| Query string | snake_case | `sort=-name`, `filter[verified]=1`, `per_page` |
| Halogen's JSON | camelCase, Filament's property names | `recordTitleAttribute` |
| Wire identifiers | kebab-case, from a declared name (D26) | `publish-selected`, `blog-posts` |
| Record attributes, the framework's JSON | As stored, or as the framework emits them | `created_at`, `current_page` |
| Inertia pages | PascalCase under `Halogen/`, for every segment | `Halogen/Resources/Index` |
| Other frontend files | kebab-case files with named exports | `app-sidebar.tsx`, `AppSidebar` |
| A user's columns of second factors | The same in every language, except that PHP's `halogen_passkeys` is `passkeys` in Rust and Go: Laravel PHP's own passkeys give the user a relation `passkeys` | `app_authentication_secret` |
| Environment variables | The `HALOGEN_` prefix | `HALOGEN_MCP_IDP_ISSUER` |
| Markdown files | Lowercase kebab-case, except names such as `README`, `AGENTS` and `SKILL` | `phases/p21-launch.md` |
| Roadmap IDs, branches, tags | Uppercase IDs, lowercase branches, `vX.Y.Z` with `go/vX.Y.Z` | `P1`, `T1.2`, `v1.0.0` |

Why: a name that a reader can guess needs no lookup.

### D21: Relationship form

A read names a relation and the related model's field, both typed, never a string path. In Rust: `TextColumn::relationship(Post::user, User::name)`, `RelationManager::new(User::posts)` and `Repeater::has_many(Post::comments)`. Go takes a pointer to the relation's field, and PHP reads `$post->author->name` from its `Columns` (D92, D100).

A written column keeps the foreign key's form, `Select::relationship(Post::user_id, User::name)` in Rust, since the name of a relation's foreign key is internal to the framework.

Why: a path in a string breaks when a relation is renamed, and nothing says so.

### D26: Actions are typed items

An action is a type in every language, with a typed input, `authorize` and `handle`. Nothing that reaches the server is identified by a free string, and tests name the action by its type.

**Wire IDs never depend on a language's type system.** The contract's rule derives an action's ID, a widget's name, a page's slug and a resource's slug and labels from the declared name, so `PublishSelected` is `publish-selected`. Each can be declared instead. `conformance/vectors/names.json` checks every language. Boot fails on an ID that isn't kebab-case or repeats within its scope.

Why: a mistyped action fails before it ships, and an input that serializes can wait in a queue. Languages differ on acronyms and plurals, so their own helpers would give one declaration different IDs.

### D77: A Go panel's user type is written once

A Go host names the type of its panel's users once in each panel's package:

```go
var panels = halogen.For[models.User]()
```

- **`For[U]()` returns a `Typed[U]`,** whose methods are the constructors that carry `U` and can't infer it, such as `panels.NewResource[models.Product]()`.
- **A constructor that infers `U` stays a function,** as `NewPanel` does.
- **An item that carries `U` for its functions alone has no type parameter.** The panel compares the type at boot, or in the request for an item built there. A function handed a user of another type returns an error, never "visible" or "allowed".
- **What opens records keeps its check at compile time:** a resource, a page, a dashboard or a render hook of another user type doesn't compile.

Why: the parameter said nothing that the panel didn't know, on every item of every panel.

### D92: A PHP declaration names its columns through `Columns`

- **`form()` and `table()` take a `Columns` of the resource's model.** `$post->title` names a column and `$post->author->name` one of the related model. It is the only spelling, and a builder takes no string for a column.
- **PHPStan checks it in the host's analysis,** through the extension that the package ships. Halogen checks it again at boot and against the migrated tables.
- **A host needs PHPStan at level 5 or higher with Larastan and `parseModelCastsMethod: true`,** and an `@extends \Halogen\Resource<Post>` line on each resource. `halogen:doctor` reports what is missing.

Why: a string carries no model, so a rule has to guess it from where the call stands. The guess fails in shared fields, nested schemas and a plugin's own fields.

### D93: The PHP package is `halogen/halogen`

`composer require halogen/halogen` installs it, and the official plugins take the same vendor. GitHub and npm stay `halogenhq`. Packagist lists it from `halogenhq/halogen-php`, the read-only split of `php/` (D99).

Why: a package's name can't change, and Packagist recommends the same vendor and package name for a project with a name of its own.

### D3: Resource user type

A resource is generic over the panel's user type, which defaults to the skeleton's user model. In Rust it is `#[halogen::resource(model, policy, user = User)]`. Go writes it once for a panel (D77).

Why: policies and closures then receive the host's own user, typed.

### D70: Schema booleans take their setter's name

A boolean of the schema has its setter's word in camelCase, with `withoutX` for an opt-out, and no `is`, `has` or `should`. The default is left out. A page prop that describes a state keeps its predicate, such as `canCreate`.

Why: one word for a setting, from the builder to the renderer.

### D71: Go's wire enums live in schema

Go declares each wire enum in `schema` alone, and hosts write `schema.OperationEdit`. The root package has no alias of one. `form`, `table`, `entries`, `action` and `widgets` import only `schema`, `i18n` and internal packages.

Why: a builder names a wire value without pulling in the panel.

## Architecture and contract

### D1: A hand-written JSON Schema contract, with TypeScript generated from it

The wire is JSON Schema 2020-12, written by hand under `contract/v{n}/`, one file per area. It is the source of every type that crosses the wire.

- **TypeScript:** core's types are generated from it, and the check fails when they drift.
- **Rust, Go and PHP:** each backend's types are written by hand. Its tests validate the corpus against the contract and round-trip every file.
- **Rules:** objects are closed except at the documented extension points. `v` is a constant per major. Absent and `null` are distinct. No JSON number exceeds 2^53: a larger value goes as a string, which the decoders read back.

Why: JSON Schema belongs to no language, and every language validates it. Generators to Rust and Go lose tagged and open unions, which the schema is made of. A number past JavaScript's safe integers loses digits.

### D2: Open component model

A component is an open `{ component, ...props }` object. The built-ins are closed variants of the contract's union, and any other name takes the open branch, whose props the plugin's own schema describes (D15, D32).

Why: a plugin adds a component without changing the contract.

### D31: Schema compatibility is a CI fact

`conformance/corpus/v{n}` is frozen for each schema version and holds for every language:

- **Valid:** every file validates against the contract.
- **Built:** each backend's builders emit exactly that file from the case's declaration. A case that a language doesn't build yet is on a reviewed list.
- **Rendered:** every renderer draws it, and accepts schema N-1.

A file changes only through a reviewed change to its case. Expected values follow the contract and its rules, never one language's output. The vectors in `conformance/vectors/` are part of it.

Why: a schema that is only declared compatible drifts.

### D15: Extension contract

A host adds pages, fields, columns and entries of its own. A schema page needs no Node, and a host's page or component loads as a registered ES module. A component's props are a JSON Schema beside it, from which its TypeScript is generated and against which the conformance check validates what each backend sends.

Why: a component of the host's is as typed as one of Halogen's.

### D32: Plugins are typed, configured in code and checked at boot

- **A plugin is one package per language,** under one contract, with the same ID, schema version, configuration names, components and wire. Its frontend is built once and embedded by each (D67).
- **The application's choices are the plugin's value,** one per panel, built with its own setters, as Filament's `Plugin::make()` is. **The deployment's settings** are read from the environment.
- **A host adds the package and one call.** The panel registers what the plugin brings along once for the application, so two panels never run a migration or a listener twice.
- **Boot fails, naming the plugin,** on a schema version mismatch, a duplicate ID, a slug collision, a missing setting, a component with no renderer, a setting that the host or another plugin set too, and a call to a setting that is the host's alone.
- **A plugin's settings in Rust** are a type of its own that is `Default + Send + Sync + 'static`, since Laravel Rust has no `Section` trait to bound it by (U21).
- **A conformance assertion** in each language's test kit checks a plugin and validates its components' props.
- **An asset module names its target,** one renderer or custom elements. Boot fails when a component has neither a module for the panel's renderer nor a custom element.
- **A plugin's stylesheet** imports `@halogenhq/core/plugin.css` and compiles with the Tailwind CLI, below the panel's and the theme's utilities.

Why: a plugin that fails at boot with a named error makes the open component model safe across versions.

### D57: Renderer-neutral, with React, Vue and Svelte renderers

Adding a renderer changes nothing in the backends, the contract, the plugins, the theme, the generators or the tests.

- **A framework-free core.** `@halogenhq/core` holds what two renderers would each write: the generated types, page names, expressions, form sessions, URLs, the registry and the design system's CSS. It depends on no UI framework.
- **A renderer is an npm package with a package per backend,** which embeds its bundle and its stubs. A panel chooses its renderer by type, and fails to boot without one unless it serves no UI.
- **Custom elements** write a field, a column, an entry, a widget, a render hook or a page once for every renderer: properties in, `halogen-change` out, in the light DOM.
- **The theme contract** is Tailwind 4 with core's preset, the tokens and the `data-halogen-*` hooks (D66). A theme never targets a renderer's classes.
- **Conformance.** Every renderer draws the corpus, hosts the custom elements and passes the browser suite, whose selectors are roles, labels and text.
- **A boundary.** The contract, the conformance data, core, the conformance package and the backends' packages name no UI framework. The renderers' packages, the applications and the browser suite may. Oxlint refuses the imports, the neutrality check proves the dependencies, and the names are a rule for authors.
- **Complete renderers only.** No renderer ships half-built.

Why: Inertia is itself a framework-free core with an adapter per framework, and Laravel documents it with all three. Plugin authors want one component for every renderer, and custom elements are the platform's own way.

### D33: Inertia 3 primitives before hand-rolled code

Before writing an equivalent, use what Inertia 3 ships: optimistic visits, cache tags, `optional` props with `<WhenVisible>`, remembered forms, live props and Precognition.

Why: Inertia tests and maintains them.

### D11: Browser payload projection

A record reaches the browser with its declared columns and fields, its route key and its title, by column name. An undeclared column can't be serialized, and neither can one that is added to the model later. A resource can opt out. The shared user is a typed `PanelUser`.

- **Rust** generates a row struct for each page.
- **Go** reads only the declared fields, resolved at boot, and never marshals the model.

Why: an SPA keeps its props in the page and in the history, so a whole model there is a leak.

### D13: Typed icons

An icon is a typed Lucide name. The contract lists the names of one Lucide release, every renderer pins its Lucide package at it, and each backend has a constant or a case for each icon.

**An icon's drawing travels with its name.** Each backend embeds `lucide-static`'s `icon-nodes.json` and sends the nodes of the icons that a response names, in an `iconNodes` map in the prop that carries the names. The renderer draws them with its framework's Lucide package. An icon that only the browser names is the component's own import.

Why: a page has its icons in the first render, with no request for each and no sprite of them all. A map for each prop lives as long as the names do, where one for the page would miss a drawing that a kept prop needs.

### D14: Controlled form state

A form's state is one session of core's `createFormSession`, over Inertia's router, its `http` client and Precognition. It holds the values, runs the live fields' requests and the form's actions, and merges a save that another overtook. Each renderer binds it through `subscribe` and `getSnapshot`. Every field, a plugin's too, takes its value and `onChange` from it.

Why: values read back from the DOM block repeaters, uploads, dirty tracking and plugin fields.

### D22: Table state

- **What can be shared lives in the URL:** search, sort, filters, page and tab.
- **What serves one viewer lives in the browser:** the column layout, the last query of a list and open groups.
- **Saved views live on the server,** private or shared with the team. Applying one writes its query to the URL.

Why: the URL stays the one source of a state that people send each other.

### D41: One search and sort semantics on every engine

- **Search ignores case and accents by default,** so "pho" finds "Phở". Each engine gets there with its own tool, and a column opts out for exact text.
- **Full-text search finds a word by its start,** and a quoted phrase by whole words. It works on every engine, on FTS5 in SQLite. In PHP, a list on SQLite searches as it does by default, since Laravel has no full-text search for that engine.
- **Missing values sort last in both directions,** and a column overrides it.

What a framework's public builder lacks for this, Halogen builds where it can (D38).

Why: people see one behaviour on every database, and a test on one engine means the same on the others.

### D42: Exact counts by default

A paginated table counts its records exactly. A large table opts in to `simple_paginate()`, `cursor_paginate()` or `count_limit(n)`, which counts one past `n` and shows "n+". Halogen never shows an estimate from the engine's statistics.

Why: an exact count is correct, and cheap on most tables. Each engine keeps its statistics its own way, and they are inexact.

### D24: Stale-write protection is on by default

Every edit carries a version token: a `version` column, else `updated_at`, else a hash of the form's columns. The token goes beside whatever names the record: in `If-Match` when the URL does, beside `key` when the body does. The browser receives it as `record.$version`, an opaque entity tag, the same as the HTTP API's `ETag`. `update` reads the row again under a lock, in the write's transaction. A save without a token writes nothing and answers a 428, and `*` overwrites on purpose. On a mismatch nothing is written, and the response redirects back with a typed `conflict` that holds only fields that the user may see. The form merges field by field. A resource can opt out.

Why: the last write would silently win. In the body, the token would share its names with the form's columns, and a form that forgets an optional token overwrites in silence. The answer to a mismatch is never a 409, 412 or 423, since Inertia keeps 409 for versions and locations and opens its error modal for the others.

### D25: Write events are a core contract

`RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` are dispatched inside the write's transaction, with the same fields in every language, so that a listener that runs at dispatch commits or rolls back with it. They carry a projected diff with passwords and encrypted values masked, the actor, and the origin: the panel, an AI client or the assistant (D49).

Panel writes go through model instances, since bulk queries fire no events. The activity log in core stores the events (D34). The events are plugin API.

Why: an audit log, notifications and plugins need one account of a write that no path leaves out.

### D40: Undo through inverse patches

Halogen writes at once, and a toast offers Undo:

- **A delete is undone by restoring it,** so it needs soft deletes. A resource without them keeps its confirmation.
- **An update is undone by an inverse patch,** the previous values of the changed columns, which the server keeps under an ID that the toast carries. The client never sends the values.
- **Stale-write protection guards it.** A record that changed since is kept and reported as a conflict, and each record is authorized again.

Why: a write held back until a toast closes is lost with the tab.

### D27: Export streams by default

A CSV export streams the records that the policy allows as a download, with a cap on the rows and a timeout. A queued export, an Excel one or a very large one, and an import use queue batches.

Why: an export works on a fresh install, with no worker, batch table or notification.

### D28: Realtime transport

A panel's writes broadcast `RecordsChanged` after commit, to others, with IDs alone. A page then asks for its records again under its own user's policies and projection (D11). The transport is Inertia's over the Pusher protocol, with `pusher-js` loaded when it is needed and no Echo. Halogen has its own route for channel authorization, on the panel's middleware. A list shows "N updated" with a button to refresh.

Why: a payload with values would pass the policies by. The framework's own channel route stands on the host's web stack. Rows that move under the cursor are hard to use.

### D29: Halogen speaks the Precognition protocol

`store`, `update` and an action's run answer a Precognition request: they authorize, validate and stop before writing. Halogen answers the protocol itself where the framework's own can't reach its rules.

Why: Halogen's rules, dependent options and hooks are known only at run time, while the framework answers without running the handler. The client ships with Inertia.

### D19: Soft deletes

Halogen's soft deletes are an opt-in of the resource, built on the public API of Laravel Rust and Laravel Go, whose models have none. They stay in both (D38).

Why: undo, restore and the trash need them, and both frameworks closed the pull requests that added them.

### D44: Tenant billing is hooks only

Halogen ships a billing provider for the host to write, a billing link in the tenant menu and a middleware that requires the tenant's subscription, for a panel, a resource or a page. It bundles no payment client.

Why: the provider decides what billing means, as in Filament, whose integration is a package of its own.

### D101: The first page of a panel goes by the panel's state

This is the home of a panel without a dashboard of the host's:

- **With no resource and no page registered, a guide** to the first resource, in every environment. The host's own pages count, and the profile and a tenant's pages don't. The guide goes by the panel and never by the reader's menu. It can't be dismissed, stores nothing and has no setting.
- **With either, what the reader may open:** the records opened last, from the browser's store, then the menu's pages. It runs no query of its own.
- **In the framework's debug mode, the resources hidden from the reader,** each with the policy's method to check. It names only what the panel's own menu would list.
- **Nothing advertises Halogen** in a panel, neither its version nor a link to its repository.

Why: a guide that goes by state is right on every visit and has nothing to switch off. The panel belongs to the host and its team.

### D103: A background run has one toast

Each queued action, import and export has one toast:

- **One message from start to end.** The toast shows the run and then its notification, the one that the bell stores. No message says that the work has started.
- **A run is over when it has its notification,** never when its jobs have run. It stays on the wire for a minute, for every page that asks.
- **A percentage is measured or absent.** A run of one job says that it is running.
- **Closing the toast leaves the run going.** The bell's panel lists it with its Cancel, and a toast tells its end again.

Why: a user who starts long work wants to go on, and to hear once how it went. A run that failed must never read as done.

### D104: A hook adds and removes the items of a list as the user does

A live field's hook adds an item at the end of a repeater, and removes the ones it names:

- **The API** is beside what sets the fields of the items there. In Rust, `items_mut` gives a list with `add` and `retain`, as a `Vec` has. In Go, `AddItem` returns a pointer as `Items` does, and `RemoveItem` takes one. In PHP, `addItem` and `removeItems` take a closure as `eachItem` does, and `addItemIn` and `removeItemsIn` a column as `eachItemIn` does.
- **The wire** names places, and holds no item whole. `items` of the patch has the list's path, and for each item its place before or `null` for an added one. The page starts that one at its fields' defaults, as its Add button does, and the paths of `state` and `fields` name the places after. A list that the hook sets whole goes whole.
- **The items that stay** keep their keys, and with them the focus, the text that isn't saved, their errors and the uploads under way. An upload stops with its item.
- **An edit wins over the answer.** If the user changed the list since, the answer leaves all of it alone.
- **The page shows it without moving.** An added item is open, the focus stays where it was, and a status message says how many items came and went (WCAG 3.2.2 and 4.1.3). If the focus was in a removed item, it goes where a delete by the user takes it.
- **The limits are the user's.** A full list takes no item, and one that the user can't change keeps its items. The save checks the least number of items and the policy of the related records. A list without its Add and Delete buttons takes both, since those methods remove the buttons alone.

Inserting at a place, reordering, a builder's blocks and a join table's rows stay out until an application needs them.

Why: Filament, React Hook Form and Phoenix LiveView give each item an identity of its own, so that a change around it loses nothing, and React-Admin starts an added item at its defaults. React Hook Form moves the focus to an item that the user's own click adds. One that comes with an answer from the server would take the focus from what the user is typing.

### D100: 0.8.0 takes the breaking changes that a review of every language found

- **A related column in Go is a pointer,** `&o.Customer.Name`, and a function where the relationship leads to several records.
- **A function that narrows a query has two forms** in Rust and Go: `scope` takes the query alone, and `query_with` and `QueryFunc` also take the user. A builder that has both applies both, since a narrowing must not go missing. PHP's `queryUsing` takes the parameters that the closure names.
- **A Rust action names its model and its user,** and not a resource, so every resource of the model may use it.
- **A PHP action's `handle` declares its own types,** which the panel checks at boot, and a field takes Laravel's rules as one list.
- **PHP attributes hold fixed facts only,** such as `#[Navigation]` and `#[Slug]`. What depends on the request or the user stays a method.
- **Host components read `props` everywhere,** and a component imports its own icons.
- **A list is asked for by `tab` or `lens`.**

One closure for a resource's form and table in Go wasn't taken, since named functions do the same.

Why: each follows its language's own conventions, and what breaks a host lands together.

### D106: A rich editor's text is the words that a reader sees

- **The length limits count that text,** by Unicode code point: no markup, image or line end. `conformance/vectors/rich-text-lengths.json` has the rule.
- **The editor takes a text past its limit,** and its count turns red. The save refuses it.
- **An image's caption is text.** It counts, and it may have formatting and links. The alternative text doesn't count.
- **A caption is saved in standard HTML,** a `<figure>` with a `<figcaption>`. An image without one stays a plain `<img>`.

Why: a person can't see how long the HTML is, so a limit on it would make no sense to them. An editor that stops at the limit cuts off a pasted text without saying so. The alternative text stands in for the image, and a caption stands beside it for everyone.

## Security

### D12: Secure defaults, stricter than Filament

These are on, with no opt-out but where one is named:

- authorization of each record in a bulk action;
- inline edits check `update`;
- encrypted history;
- an install policy that fails closed outside `local`;
- protection of file paths and attachments against tampering;
- cells of an export that can't run as a formula, unless a column of trusted values opts out;
- caps on what one action, import or export processes;
- a bounded page size;
- a TOTP window of one period either way;
- validated dashboard filters;
- a strict script CSP (D30).

Why: a default that a host has to find and turn on protects nobody.

### D30: Strict script CSP and a theme set on the server

The policy is `script-src 'nonce-…' 'strict-dynamic'` with no `'unsafe-eval'`, and a browser test fails on any violation. A plugin's feature that needs WebAssembly adds `'wasm-unsafe-eval'` itself, only where the host turns that feature on, as with the camera of Barcodes. The panel serves the file. A strict `style-src` is claimed only once it is measured. The theme comes from an `appearance` cookie that the server renders into `<html>`.

Why: a script that sets the theme before the first paint would need a place in the policy, and the server can set it without one. `'wasm-unsafe-eval'` lets WebAssembly compile, and `eval` stays refused. Most panels need neither.

### D107: Halogen forgets a user with one call

- **One call,** or `halogen:forget-user`, erases a user from every table that the panels keep, in one transaction. Deleting an account from the profile runs it. A delete through a resource doesn't, so the host calls it there.
- **What others rely on stays.** The user's messages in a discussion are emptied and not deleted, so the replies keep their thread. The activity log keeps the entries of what they did, without their ID.
- **A store that the host wrote** takes part through `forget_user` in Rust and `UserForgetter` in Go. One that doesn't is reported, and the command fails.
- **The host's and a plugin's own tables** are the host's to clear.

Why: each feature with a table of its own would be one more place for a host to know and to miss. A store that is passed over in silence would leave data behind a call that reported success.

## AI and MCP

### D47: An MCP server in core

Each panel can serve a Model Context Protocol server at `{panel}/mcp`. The host turns it on, and `halogen:install` does in the application that it installs into.

- **A few generic tools, not one per resource,** such as `describe-resources`, `list-records`, `update-record` and `run-action`. `describe-resources` returns the fields, filters, sorts and actions that the caller reaches, with their JSON Schemas.
- **Listed per caller:** only the tools that the credential's scopes and the user's policies allow.
- **The panel's own code path:** a tool runs the resource's scope, projection, validation, transaction, events and handlers.
- **The official SDKs** carry the protocol (D68).

Why: a model chooses worse among many tools, and a second implementation of a write would miss a fix or a policy.

### D48: AI clients sign in as the user

An AI client always acts as a user of the panel, never as a service account, and never reaches further than the user can.

- **Personal access tokens,** for CI and clients without OAuth: a name, scopes, an optional list of resources and an expiry. A token is shown once, stored as a hash and revocable. Creating one asks for a recent confirmation.
- **OAuth 2.1, as MCP profiles it.** Halogen is the resource server, which validates the audience and never passes a token on, and the authorization server, with PKCE, the consent on a panel page that names the client, its redirect URI and the scopes, and Dynamic Client Registration only as a fallback.
- **Enterprise-managed authorization.** An organization's identity provider can issue the grant with no consent screen. Halogen trusts only the issuer that the deployment configures, links the assertion to an existing user and never creates one, issues no refresh token and caps the grant with the user's policies.
- **Both servers are Halogen's own** (D38), written from the specifications.
- **A password reset ends both credentials, and an ordinary change keeps them.** There is no setter.

Why: neither framework offers them, and no maintained Rust library covers MCP's profile. A reset is recovery: nobody proved the old password, and an intruder's token would outlive the sessions that it ends.

### D49: What an AI client may do

- **The policies are the ceiling.** A call may do what the user's policies, the credential's scopes and the resource's AI access all allow. A token narrows, and nothing widens.
- **One declaration for every AI:** a resource's `ai` rules the MCP server and the assistant alike.
- **Closed by default.** A resource opens nothing until its `ai` says so.
  - The host may open many in one line, `open_to_ai()`, which opens what each resource's `ai` declares, or its reads without one. `AiAccess::none()` stays closed even then.
  - A plugin's resource opens nothing until the host does, and a plugin that calls `open_to_ai()` fails the boot.
  - A relation manager's records follow the related resource's access.
  - A closed resource shares nothing with the assistant. The server drops it from a message's context before it keeps the message.
- **Writes are opt-in for each resource,** and actions one by one, by type.
- **Fields are what the panel shows that user** (D11). Passwords, encrypted values, hidden fields and undeclared columns never leave the server, and a resource can hold back a field that the user may see.
- **The user confirms destructive work:** a delete, and an action that asks for confirmation or is marked destructive. The client asks in a form, with a state that is signed and bound to the user, or sends the user to the panel's own confirmation. A client that can do neither is refused. A consent or a scope is no confirmation. In the assistant every write waits for approval (D51).
- **Annotations tell the truth** about what a tool reads, destroys and repeats.
- **Rate limits** count per user across their credentials, after authentication, and per address before it.
- **Every write keeps its origin,** which the activity log shows, such as "Minh Nguyen via Claude".
- **Record content is data, never instructions.** Results mark it as untrusted and are bounded, at most 50 rows a page. Descriptions come only from code. No tool runs SQL, code or a URL that a model supplies. State between calls is a signed handle bound to the user.

Why: a record can hold instructions for a model, so what the model may do can't depend on what it reads. A resource that a team or a plugin adds later reaches a model provider only when somebody writes that it may.

### D50: Generative UI is Halogen's schema, emitted by the model

The assistant composes a screen from Halogen's own components, and the renderer draws it. It never writes code, HTML or styles, and nothing that it writes is executed.

- **Described, then checked.** The contract describes a screen. The server checks that every resource, column, filter and aggregate in it is declared, reachable and visible to the viewer.
- **Queries, not data.** A chart or a table names a resource, its filters and an aggregate, and the server runs it under the viewer's policies.
- **Beside the declared pages.** A user can save a screen, share it and pin it. It never replaces or changes a declared page.
- **In MCP clients** through MCP Apps, from Halogen's prebuilt screen.

Why: the model can't invent a number or read past a policy, and a saved screen shows today's data. Code or HTML from a model would run on the panel's own origin.

### D51: An in-panel assistant on the host's provider

The assistant is in core, free, and off until the host configures a provider, a model and a key of its own. Halogen ships no key, proxy, hosted service or telemetry.

- **A third interface, not a second path.** It calls the MCP server's tools in the process, as the signed-in user, under D49.
- **Every write is approved.** The user sees a card with the records and the fields. The server keeps the proposal frozen, the approval counts once, and every gate runs again before the write. No setting turns it off.
- **Context is the user's to share,** through visible controls. A message carries references, which the tools read as the user.
- **On behalf of the requester.** It never borrows another person's permissions, and an admin who acts as someone else has no assistant.
- **The server holds the conversation,** encrypted, for its user alone. A run outlives a lost connection.
- **A standard stream, and a client of our own:** the AI SDK's UI message stream, read by a small client in core that every renderer shares.
- **Limits:** a rate, a daily budget of tokens and a number of steps for each user, which the host changes.

**The provider layer is Laravel's AI SDK where it has no bug that reaches a user, and Halogen's own elsewhere.** PHP's is `laravel/ai`. Rust and Go keep Halogen's adapters until a release of their SDK passes every provider case, which has to come before 1.0.

Why: one interface with the same recorded cases in both languages beats two libraries with a loop, messages and errors of their own, such as rig-core and the providers' Go SDKs. The approvals, the storage and the run stay Halogen's in every case, since the SDK asks for approval without reading the database and ends with the connection.

### D80: The assistant and its screens are one feature in every language

The assistant and its screens ship together, in every language at once. The Forge's assistant follows a script over its real data and actions, with no provider key and no cost.

Why: they share the tools, the screens' data and the renderer's parts, so one without the other would ship seams that the second moves.

### D52: Dev-time MCP for coding agents

`halogen:mcp` gives a coding agent the docs of the installed version, each resource's declaration, the schema that a page emits for a role and the doctor's report. It runs over stdio, reads only, and fails closed outside `local` and `testing`. `halogen:install --agents` writes the skill. It never reads records, which go only through the panel's server (D47).

Why: an agent that reads the installed version writes code that compiles. Laravel Boost works the same way.

### D68: Both MCP servers run on a stable SDK of their language

The panel's server and the development server run on a maintained SDK in each language:

- **Rust and Go** use the protocol's official SDKs, [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) and [`go-sdk`](https://github.com/modelcontextprotocol/go-sdk). Neither moves to its framework's own MCP server.
- **PHP** uses [`laravel/mcp`](https://github.com/laravel/mcp), Laravel's own package, for both servers. The protocol's SDK for PHP calls itself experimental until its first major version, and `laravel/mcp` is stable.

The SDK owns the protocol and the transports. Halogen owns the tools, the policies and the integration.

Why: 1.0 promises both servers, so what they run on has to be stable. In Rust and Go a framework's server would be a second API to follow.

## Plugins and themes

### D61: A plugin platform and free official plugins in v1

- **The platform is part of 1.0:** plugins configured in code, a generator for a plugin's repository, a test harness, Tailwind for plugins, themes as packages, frozen CSS hooks and a directory (D65). Authors build on a contract that is frozen with 1.0.
- **No generator for the repository of a theme or an icon set.** Such a package has two files, which the docs show.
- **The official plugins are free,** in every language. Their components run on every renderer.
- **The bar for one:** it does a whole, regular task of a back office, shown by products that ship it, by trackers or by installs, and not covered by the core, a docs recipe or the public site. It has a sound way in each of Rust, Go and PHP, on documented APIs: Spatie's package or port where that does the plugin's job, else Halogen's own code over Laravel's public API (D38), and never a workaround. Where Spatie's package is for PHP alone, the plugin may leave it out and run on Halogen's own code in all three, as Email texts does, so that they behave alike. Its first version finishes the task, with policies, tenants, the activity log, personal data, keyboard access, tests and translations.

Why: core covers most of what Filament's popular plugins add. What is left is a short list, which Filament's users get for free.

### D99: The official plugins live in Halogen's repository, at its version

- **`plugins/<name>` holds each,** and its tests run with Halogen's in one pull request. A change to a builder goes in with the change that a plugin needs.
- **They have Halogen's version and its changelog.**
- **No address changes.** `halogenhq/halogen-<name>` is a read-only copy, from which Packagist and Go's proxy serve the plugin.
- **Each ecosystem's own means join them:** the Cargo workspace, a `replace` in `go.mod`, Composer's path repositories and npm workspaces.
- **A release adds one commit to each copy,** the files of the directory at the tag, with its tags. `php/` goes the same way.
- **Another author's plugin has a repository of its own,** as `make:halogen-plugin` writes it.

Why: a Halogen minor broke `main` until every plugin's repository had released. One commit for each release works in every case, where `git subtree split` and splitsh-lite failed on this repository's history.

### D67: One plugin across languages and renderers

- **One repository** with a directory for each language and `ui/`, whose frontend is built once and copied into each. The author commits the copies, and CI fails when they differ. An author may ship one language, or keep languages in repositories of their own.
- **Versions in step.** The major and the minor are equal across a plugin's languages, released from one tag. A language that is added later starts at the current version.
- **Renderer support is computed,** never claimed. A module for the panel's renderer wins, the custom elements cover the others, and boot refuses a component with neither. Only the plugin's own release adds a renderer.
- **A renderer module names its renderer by its ID,** so a plugin doesn't depend on a renderer's package.
- **The word is "plugin"** for every package that extends Halogen, a theme included. What extends the rich editor is an extension.

Why: Flutter's federated plugins break where their versions differ, and Tauri fails a build on a mismatch. No application mixes languages, so versions in step cost little.

### D65: The plugin directory: a curated index that CI gates, pages of the website, checked by its own runs

- **A curated index.** `halogenhq/plugins` has a folder for each listing and each author, checked against JSON Schemas. A listing declares only what no registry or check can answer.
- **Four types:** a plugin, a theme, an icon set and a kit, which is a starter application. Each may be free or paid.
- **The author's own images:** at least one desktop screenshot, 1440 pixels wide or more. A cover and dark variants are optional, but a theme shows its screenshots in both modes. Nothing shoots a listing for its author.
- **CI checks, and the maintainer merges.** The checks prove the files, the images, the packages, their owner, the versions, the licence and the public docs. The maintainer looks that a listing is truthful and no spam or impersonation. The look doesn't read the code, and nothing on the listing says that it did.
- **Numbers come from the registries,** with the day that they were read.
- **Compatibility comes from the directory's own runs,** never the plugin's CI, on each Halogen release that the listing allows. A paid listing whose packages aren't public shows "Not checked".
- **No health score.** Labels say what is known, such as Archived or Yanked. A listing goes only for abuse, malice or at its author's request.
- **Checked facts, never "safe".** Advisories name a plugin's affected and fixed versions, and the doctor reads them when it is asked to. Nothing in a panel calls home.
- **Halogen sells nothing,** takes no commission and puts no store in the panel.
- **The pages are the website's,** at `halogenhq.dev/plugins`, built from a bundle that `halogenhq/plugins` publishes.

Why: directories that take every package fill with noise, and compatibility that is only declared drifts. Queues form where people do what a check can do. A score hides its inputs, and a store ties a project to payments.

### D66: A theme changes tokens and frozen hooks, against a versioned contract

A theme is a plugin that changes the design tokens and writes rules on the `data-halogen-*` hooks, and nothing else: no component, script or markup. It declares the version of the theme contract that it targets, boot refuses one that the panel doesn't support, and an assertion checks its tokens, its hooks and its contrast. A layout option is a token of the contract, or it doesn't exist. A lint refuses hard-coded colours in the stylesheets of themes and plugins. What needs more is a plugin with components.

Why: themes that are limited to tokens survive upgrades, as VS Code's do. Themes that reach into markup broke at Obsidian 1.0, Flarum 2.0 and Filament v4.

## Releases

### D8: Releases and the gate

- **One version for every package:** npm, the crates, the Go module, the Composer package and the official plugins (D99), from one changelog and one upgrade guide. The schema's version `v` is a separate integer, which changes only with an incompatible wire change.
- **Tags** are `vX.Y.Z`, and `go/vX.Y.Z` on the same commit. A tag is cut only on green CI and never moves. A bad Go version is retracted in the next release.
- **Before 1.0 a minor may change the public API,** with an upgrade guide for each (D36). What 1.0 holds is D16's, and when it comes D91's.
- **From 2 on,** a major version changes the Go module's path, as Go requires.
- **Craft releases it** from a manual workflow in two stages, `prepare` and `publish`, which the maintainer starts. [Releasing](README.md#releasing) has the steps.

Why: a renderer's bundle and a backend must agree on the contract exactly, and people read one changelog. Craft writes both workspaces' versions, which release-please couldn't, and reads no commit messages. Go's proxy keeps what it fetched for good.

### D75: Each Halogen minor names the Laravel minor it requires

- **One Laravel minor per Halogen minor** for Rust and Go, named in the upgrade guide and the support policy. Halogen 0.8 and 0.9 run on Laravel 0.7.
- **Each Laravel minor starts a Halogen minor,** since it can break a host. A Halogen minor may also stay on the Laravel of the one before it (D98).
- **Between two minors, patches,** which never break a host.
- **What a Laravel release covers goes from Halogen** in the first minor that requires it. Halogen keeps the part that Laravel's lacks and a person sees.
- **Work waits for no tag.** Before a Laravel minor is tagged, `main` builds on a commit of its `0.x`. From the tag on, it builds on the release. A minor on a Laravel that `main` has left is cut from a release branch.

**From 1.0 on** (the maintainer, 2027-01-01):

- **Rust and Go** require a minor of Laravel's 1.x by a caret. A Halogen minor raises it, and a major of Laravel starts a Halogen major.
- **PHP** may run on two majors of Laravel at once, as in `^13.49 || ^14.0`. A Halogen minor adds the later one, and a Halogen major drops the older one.

Why: a range over two minors can resolve two copies of Laravel whose types don't match, and one source can't compile on both. From Laravel 1.0 that holds for majors alone. Laravel PHP has a major each year, which would otherwise be a major of Halogen in every language (D8).

### D105: The support terms from 1.0

- **The latest minor of the latest major** gets features, bug fixes and security fixes. An older minor of that major gets none: the next one only adds.
- **The major before** gets bug fixes for 6 months and security fixes for 12 months after its successor came out.
- **The dates** stand on the support page from the day that a major comes out, and never move forward.

Why: one person maintains three languages and three renderers, so an old line needs an end. A year of security fixes is what the support policy has promised since before 1.0.

### D83: Halogen's number doesn't follow Laravel's

Each Halogen minor names its Laravel minor, and the two numbers have nothing else in common.

After 0.11, at most one minor a month breaks the public API. The minor before the latest gets security fixes for 30 days.

Why: Halogen's features don't wait for a Laravel release that has no date.

### D98: Halogen 0.7.0 ships on Laravel 0.5 with PHP, Vue and Svelte

- **A Halogen minor names one major of Laravel PHP,** with the oldest minor that it runs on. It is 13.47 or a later 13 release from 0.7.0 on, and 13.49 from 0.10.0 on, which fixes two ways around the validation of a file.
- **The next Laravel release goes to the next Halogen minor,** as soon as Laravel tags it.

Why: a minor of Laravel PHP doesn't break a host. Finished work doesn't wait for a date that Halogen doesn't set.

### D91: Halogen 0.7 on Laravel 1.0, and 1.0 after outside use

- **The Halogen minor on Laravel 1.0** ships as soon as Laravel tags it. It is a 0.x, whose number the [roadmap](README.md#order) has.
- **Halogen 1.0 has its own date.** It follows a release candidate held for four weeks and an application by somebody else in each language.
- **The maintainer reviews this on 2027-04-01.** A language that no outside application uses by then is named as one that may still change, and 1.0 ships.

Why: a host on Laravel 1.0 needs a Halogen at once, which a 0.x can give. Laravel's 1.0 comes before Halogen has the users who could show that its API holds, and a 1.0 in haste would confirm what reviewers doubt first. The review has a date because one language without a user would otherwise hold 1.0 back for all of them.

### D81: While a minor is in work, `main` is its development version

- **`main` carries the next minor's version with `-dev.0`** from the commit that starts that minor. Until then it keeps the last release's version. The official plugins take it with the workspace. The Go module has no version in a file, so a commit of `main` is a pseudo-version.
- **Another repository's plugin on `main`** requires that version and patches Halogen's crates from git, pinned to a commit. In Go it requires the commit's pseudo-version.
- **What needs crates.io waits for the release.** While a manifest patches crates.io, the plugin's package checks skip and its release refuses.

Why: a crate built from `main` that says the last release's number tells Cargo, the doctor and an advisory that it is a release it isn't. Cargo's requirement on a pre-release moves on to the release by itself.

### D76: The newest release of everything

Halogen builds on the newest stable release of each language, library, tool and database, with no fallback to an older one.

- A tool that doesn't support the newest release of another is replaced, not waited for.
- Code that only serves an older release goes with the upgrade.
- A release is a week old before it is taken. Laravel's own are taken at once.
- `rust-version` stays Laravel's own minimum, and a host's database may be any release that its vendor supports.

Why: a fallback is code for a case that goes away. The week guards against a compromised release.

### D20: Version floors

- **Laravel:** the first release of the minor that Halogen names (D75). Pull requests test that minimum, and the night the latest patch and `0.x`.
- **Languages:** Rust 1.99 and Go 1.27, the floors of the two frameworks, and PHP 8.4, which Halogen's dependencies need.
- **npm:** a renderer's peer ranges start at the oldest release whose behaviour it needs. Inertia's adapters start at 3.11.0, since 3.9.1 fixed the same-origin check of the XSRF header and the IV of encrypted history.

Why: a floor is what CI proves.

### D36: No legacy before 1.0

The tree holds only code that is correct and in use. A change deletes what it supersedes, with its tests, docs and dependencies. There is no compatibility alias, shim or deprecated path. Before 1.0 a minor may change the public API, with a section of the upgrade guide.

Why: a second way to do a thing has to be learned, tested and removed later.

## CI and process

### D72: CI decides releases

- **`ci` is the only required check,** and a release waits for it. A finished pull request may merge without waiting. A red `main` is fixed before the next merge.
- **The maintainer's machine runs no heavy process.** Before a push, run the formatter, the lints and the types of what changed, and one test of it. The builds, the suites and the browser are CI's.

Why: formats, lints and types were most of CI's red jobs, and they are cheap to run first. Every pull request that is open while `main` is red fails with it.

### D73: One check gathers CI

- **The `ci` job needs every other job** and fails when one fails or is cancelled. A job that the changed paths leave out is an allowed skip. No path filter skips the workflow itself.
- **A release passes the night's round** on its own commit.
- **The browser suite runs on PostgreSQL,** and the feature tests hold the other engines.
- **Runs on `main`** go one at a time, each to its end, and nobody cancels one.
- **Caches** are for the jobs that each push runs, and one job writes each, on `main` alone.

Why: a workflow that is skipped leaves its required check pending. The browser suite found no failure that a database caused.

### D97: CI is three workflows of tests, decided by paths

- **`ci.yml`** has the jobs of a pull request, of a push to `main` and of a push to a line. Changed paths decide them, on `main` since its last green run. A line runs them all but the browser suite.
- **`nightly.yml`** has what a release waits for, joined by a job that is named `ci` too, and a report that holds back no release: WebKit, Firefox, the frameworks' `0.x`, the upgrade from the last release and the links on the web.
- **An ordinary night leaves out** what the pushes to `main` ran, what a second renderer or language can't show and the report of breaking changes. A release and a run by hand with `full` run everything.
- **`browser.yml`** is the suite that both call. A pull request runs it in Chromium against the Rust Forge, with the renderers that its paths pick.
- **A pull request runs on PostgreSQL.** The night has the other engines.
- **No bench in CI.** The benchmarks are in the Forges.

Why: a pull request waits only for what it can break. One check for the whole night never passed, so releases went out without it. A renderer's fault doesn't depend on the language, nor a language's on the renderer.

### D87: Sizes and load counts are measured, never gated

A page's JavaScript and The Forge's trace are measurements in the night's round. Only the promise of server rendering, content that paints with the document, fails the trace.

Why: each limit stood just above the last measurement, so most merges pushed an open pull request over one. That promise is a behaviour and not a number.

### D88: CI gates correctness and behaviour, never style, wording, pixels or numbers

CI fails on what breaks a user or a contract: a request, a behaviour, a type, a vulnerability, or a lint that catches a bug. It has no screenshots, exact widths, words to refuse, registry comparisons or lints of style.

- **Accessibility** is axe's WCAG 2.2 AA run, and what axe can't measure, such as a phone's targets of 44 px.
- **The docs test** checks page parity, `meta.json`, front matter, includes and the links between pages.
- **An advisory** fails a pull request, and a push to `main`, only when it changes that language's manifests or lock files. Each night and each release read every advisory.
- **The dependency check** proves that core and the conformance package need no UI framework.
- **A query count** holds that a page's queries don't grow with its rows. A policy's calls once per record stay exact.
- **A gate that still tells something is a report,** such as the bench and the links on the web.

Why: such a gate fails on a change that breaks nothing a user sees. Filament, Refine, React-Admin, shadcn/ui, Inertia and Laravel gate none of it.

### D74: Performance is measured, then rebuilt where it is slow

A slow path is measured and its cause rebuilt, with no hack or custom machinery. These hold:

- **Server rendering is an opt-in.** A panel never needs Node.
- **A session ends on time.** A request that only reads the session doesn't extend it, so a live table that is left open logs out.
- **No framework is replaced.** Inertia, the UI frameworks, TanStack Table, UI SDK and the contract stay.
- **The catalog is a hashed asset** rather than a page prop (D17).
- **Lists sort the same on every engine,** at the cost of an index on MariaDB (D41).
- **Not built:** a bulk delete that skips a model's hooks, and lists whose policies see part of a record.

Why: each slow path had its cause in how Halogen declared its data, cut its bundle or placed its generic code, and none in the frameworks under it.

### D35: Every async feature ships its test assertion

Each asynchronous feature adds an assertion to every language's test kit, with the same name and meaning, in the same change. It is built on the framework's fakes, or on Halogen's own services where a package can't install them.

Why: a host tests its queued work and broadcasts in CI, without workers or sleeps.

### D59: The Forge lives in Halogen's repository

The Forge exists in each language, in `<language>/examples/demo`, with the same domain and seed. A change lands with its place in The Forge, its tests and its docs in one pull request.

Why: in a repository of its own, a change took two pull requests, and an API couldn't change together with the demo tests that cover it.

### D86: The repository's structure

- **The examples' shared half is at the top.** `examples/forge` and `examples/shop` hold what every language's application shares. The applications are in `<language>/examples`.
- **One list of copies,** `scripts/copies.json`, which one script copies, checks and restores. CI commits its copies by hand before a release.
- **A file for each changelog entry,** in `.changes/unreleased`, which Changie gathers into `CHANGELOG.md`. No other pull request edits that file.
- **The language directories are `rust/`, `go/` and `php/`.** Go's tag prefix is its directory, so the names are final. `php/` is split to a read-only repository for Packagist (D99).
- **Each has an `AGENTS.md`** for its own commands, names and rules. The root's holds what they share.
- **The docs' checks run in Node** and read the list of languages.
- **One `halogen` crate and one Go root package,** until their parts stop depending on each other. `demo` is The Forge's directory in each language.

Why: a language or a pull request that has to touch what others share costs more than its own work.

## Docs

### D63: The docs are a section per language and a shared one

- **URLs:** `/rust/docs/<version>/<section>/<page>`, `/go/docs/...`, `/php/docs/...`, and one canonical `/docs/<version>/shared/<page>` for what names no language. The version is `0.x` for the latest release and `main` for the development line.
- **Neutral headings.** They name the subject in words and are the same in every language, so that a switch of language keeps the reader's place.
- **A language has an upgrade guide only** for a release with a migration in that language.

Why: a reader comes from one Laravel and reads one language. A second URL for the same text would split it for search and agents.

### D89: One source for each docs page, rendered in each language

- **Each page is written once,** with blocks and spans where the languages differ, and rendered whole for each. A page that differs from end to end has a file for that language.
- **Each kind of detail has one home:** the security reasons, the wire, and the signatures, which docs.rs and pkg.go.dev have.
- **An error's message says how to fix it.** The docs have one page on reading the report of a panel that can't start, and no list of Halogen's messages. That page also explains what the compiler or PHPStan says in words of its own.
- **One upgrade guide per minor,** for every language.
- **No redirects.** An old URL ends at the site's 404 page. The upgrade guides keep their URLs, which the doctor and the boot errors link.

Why: most of a page's prose is the same in each language, and copies drift. Tabs for each sample would show a reader languages that they don't use. A list of messages is one more copy, away from where the error shows.

### D90: The docs explain each method in Laravel's voice, with a demo beside it

- **Each method that an application calls has a sentence and a sample:** what it does, its default and what the user sees. The table of every method ends the page and repeats nothing that only it says.
- **A demo stands under each method that changes what the user sees,** where a frame can draw it.
- **The menu follows the reader's words,** with a page for each field and column.
- **A page has one subject.** Nothing counts words.

`writing-halogen-docs` has the voice and the shape of each page.

Why: short pages with most options in a table alone were hard to read.

### D69: The docs include named regions from Shop

A sample is a region of a file in Shop, marked in the code and included by name. A region has the same name in every language. Test samples run against a seeded Shop, and previews call the named builders.

Why: the compiler and the linters check the code that the reader sees.

## Frontend and design

### D4: Lint and format with Oxc

The frontend uses `oxlint` and `oxfmt`, through the npm scripts `lint`, `format` and `check`. ESLint covers what Oxc can't read, such as a Vue or Svelte template.

Why: it is the framework's own tooling.

### D54: The renderers on shadcn's UI SDK base

The renderers' primitives come from shadcn's `ui-sdk` base, on Vercel's UI SDK for each framework.

- **One base only.** No second library of primitives, no wrapper that keeps an old API alive and no fallback.
- **A gap is decided, never hidden:** the standard way to fill it, or an issue upstream.
- **Exact versions.** UI SDK is a beta whose APIs may change, so an upgrade is on purpose.
- **CSP the documented way,** through its `csp-nonce` meta, with no `'unsafe-inline'` added for it.
- **The agent bridge stays off.** `bundle:check` keeps it out of the bundle.

Why: one library of tested behaviours under every primitive, in the top layer without portals. A model that presses the page's controls would need a second set of the gates that the assistant's tools have (D49).

### D96: The panel is drawn with the shadcn registry's components

- **Stock components on UI SDK.** `components/ui/**` stays as the registry writes it, but for a state that is wrong wherever the primitive stands (D45). A missing part comes from the registry, and Halogen's own components compose them.
- **The registry's token names.** Halogen adds only what the registry has no name for: `success`, `warning`, `info`, `gray`, `--primary-text`, `--control` and `--header-height`.
- **Ground, frame and card.** The page is a raised frame on a darker sidebar, whose current item is a raised tile. Content sits on cards, and a card never holds a card.
- **A page's header** has one filled button, and the rest are outlined.
- **A list is one card:** tabs, toolbar, column names, rows and pages.
- **Colour says a state.** A badge is its colour's tint. An avatar without a picture has a tone that core picks from the name.
- **A phone** has a dock with the page's main action, targets of 44 px, inputs of 16 px and a list of rows on one card.
- **Contrast.** A field's edge is soft, an unchecked checkbox, radio or switch keeps 3:1, and every edge does under `prefers-contrast: more`.
- **An application's own** primary, density and hooks keep their names and places.

Why: Halogen's own tokens and parts were a second system beside the registry's, which every renderer would have had to copy.

### D45: The design system: the registry's parts, Halogen's patterns, container-first layout

D96 has the look. This is what the layout and the values follow:

- **Layers.** Primitives from the registry, tokens in `packages/core/css`, one pattern for each repeated part, and page templates made of the patterns. A state that is wrong wherever a primitive stands is fixed on the primitive, in the three renderers at once.
- **Container first.** What a region holds responds to the region's width, through container queries. Window breakpoints are for the shell alone, and no JavaScript copies one.
- **Columns by container size.** A bare `columns(n)` gives `n` columns once each has room.
- **Defaults are schema values or tokens,** never a renderer's constants.
- **Type:** Inter with tabular figures and JetBrains Mono, self-hosted, behind `font`.
- **Density:** comfortable by default and compact as an option. On a coarse pointer every control is at least 44 px, and nothing is under 24 px.
- **Motion** is short and off under `prefers-reduced-motion`.
- **The sidebar's state** is a cookie, which the server reads for the first paint.
- **A list on a phone** keeps the title, the description, the badge and the metadata of each record, by priority. Filters stand behind a trigger, with chips for the active ones.
- **A modal** is a centred dialog, and a sheet from below on a phone.
- **A row's action is always visible,** and a selected tab shows its state by more than a fill.

The layout tests hold each page free of overflow, overlap and clipped text, and axe checks both themes (D88).

Why: a panel's parts stand in modals, asides and dashboards, where the window's width says nothing.

### D94: Widths, spans and the toolbar

- **A View page:** a short fact, such as a text, an image or a progress bar, takes one column of its infolist by default. Long text, code, lists and sections take the row.
- **A form without an aside is at most 48rem wide,** and a plain select at most 24rem. A page that is only that form takes its width too and stands in the middle. `max_width` wins, and sections of repeaters or editors fill the page.
- **A View page's width is its form's,** so the title keeps its place. With an aside, related records, widgets or tabs, it takes the page.
- **A list's toolbar:** a chip opens its filter, the saved views have a menu that names the view in use, and a table may promote up to three filters to buttons.
- **A locked field has no fill,** and a dashed edge means a drop target alone.
- **The generators write a checkbox** for a boolean column. A switch is for what applies at once.
- **One component draws each repeated part,** and the lint refuses the registry's own button and select trigger elsewhere.

Why: a rule that callers repeat by hand drifts.

### D95: The selection bar covers the table's header

- **Place:** over the table's header at its height, after the header's checkbox. Cards, a board and a calendar have a row above them for it.
- **Content:** the count and "Select all", then the bulk actions as text, the destructive ones last and in red, and the button that clears. The confirmation names the number of records and has the only filled red button.
- **The toolbar stays,** with its search, filters and actions.
- **Keyboard:** Escape clears the selection. The columns' names stay for assistive technology, and their buttons leave the tab order.

Why: a bar in the toolbar's row takes the search and the filters away and is far from the checkboxes. The cost is that the names and sorting are out of sight while records are selected.

### D108: The planner is a layout of a list, drawn by Event Calendar

- **A layout of a list, in the core.** Its rows are the records of one belongs-to relation, and it keeps the list's search, filters, tabs and saved views.
- **One write for a move.** The start, the end and the row go in one request, through the form's fields.
- **The shade informs and refuses nothing.** Refusing a record that overlaps another is the application's rule, in its save hooks.
- **Event Calendar 5.25 draws it** in the three renderers, behind core's `DrawPlanner`, in a chunk that only a planner loads. Version 6 is an ordinary upgrade once it is stable (D76).
- **The calendar keeps FullCalendar.**

Why: FullCalendar's views with a row for each resource aren't MIT. Event Calendar 5 brings Svelte's runtime into React's and Vue's chunk, which D87 allows, and version 6 leaves it out.

### D78: The brand is a lit corner, in ink and chlorine

- **The symbol** is a panel whose top corner is lit. The corner joins the panel on a light ground, and stands apart by a gap on a dark one and in one colour. It isn't an H, which beside the name reads as "H Halogen".
- **The word** is Mona Sans at 600, as outlines, as tall as the symbol. There is no gradient and no glow.
- **The colour** is chlorine, `#c9f31d`. The primary is ink, `#181a15`, in light mode, since chlorine on white holds neither text nor a boundary, and chlorine in dark mode.
- **A link that stands alone is underlined.**
- **A host's own primary is untouched.** The Forge keeps its brand, and Shop shows the default.

Why: most developer tools are blue or violet. Chlorine is a halogen, and stays clear of Filament's amber and Laravel's red.

### D18: Charts

Each renderer draws its charts through the `chart` component of shadcn's registry for its framework, on the library that the registry chose. Core's `@halogenhq/core/chart` holds what a chart says, such as its buckets and its colours. Each chart has a name, and a table with its values.

Why: the registry has the tooltip and the legend that one library for three frameworks would have needed by hand.

### D37: WCAG 2.2 AA, enforced by the builders

The panel targets WCAG 2.2 AA in light and dark mode, and axe gates it in the browser suite. Names are required where they are declared:

- **An empty label fails at boot,** naming the resource and the control.
- **An image needs `alt` or `decorative`.** Rust refuses to compile without either, and Go and PHP refuse at boot.
- **An icon button** is named by its action's label.

Why: an audit finds a missing name after it ships.

### D43: No eject registry

Halogen ships no registry from which a host copies the panel's components. A host changes the look through a theme (D66), and adds what is missing through pages, components and plugins.

Why: an ejected component is a fork that takes no fix, no accessibility work and no change of the schema.

## Frameworks and languages

### D38: Halogen owns what the framework lacks

- **Halogen meets a need with the framework's public API,** with no internals and no hacks. Its implementation is designed, documented and tested as its own, and stays until upstream ships what it stands in for.
- **Bugs go upstream, and so do small features that the public API can't give.** Each ask is an issue of its own, after a search of the open and closed ones and a check on the framework's `0.x`. It is worded as any user's problem and names neither admin panels, Halogen nor Filament. A larger feature isn't asked for, and a security matter goes to the security team in private.
- **What can't be done cleanly waits on its ask.** The work is `blocked`, unless the maintainer accepts the gap as a documented limitation.
- **What the framework's own maintainers build is used once it ships.**

[Upstream](upstream.md) lists the asks: U-numbers for Laravel Rust, LG-numbers for Laravel Go.

Why: both frameworks take issues and no outside pull requests, so Halogen's own implementation keeps work moving. A short list of asks that nothing else can meet is the kind that gets read.

### D17: Localization

Halogen owns the message keys and resolves the locale for each request. Every backend embeds the same catalogs, whose shape is the contract's. The browser gets a locale's messages as one ES module, immutable at its content's hash. Layouts support right-to-left languages, and numbers, money, dates and times follow the locale. Hosts add locales and override messages with `translations`. An application's and a plugin's own words live in Laravel's `lang` files, by their English text.

Why: the catalog as a page prop weighed on each first document.

### D82: English and Vietnamese are Halogen's official locales

Core and every official plugin ship complete catalogs in English and Vietnamese. A change to a message includes both, and CI checks that neither lacks a key. English is the fallback. `halogen:doctor` lists the words of an application or a plugin that a panel's locale leaves in English.

Other languages come from the community, in the files of `lang`. Halogen writes the first translation, and a language counts as not reviewed until somebody who reads it has reviewed it. None becomes official. A file may lack a message, and CI checks the ones it has: their English text exists, and no placeholder or plural form is lost. The packages carry the files without embedding them, and `halogen:lang` copies what an application needs into its own `lang` file.

Why: a locale that nobody checks falls behind, so each says whether anybody has reviewed it. A start still saves a team the translation of every message.
