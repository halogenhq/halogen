# Context, Inertia and requests

Paths start at `rust/halogen/src/` unless they name another directory.

## Request context and jobs

Pick storage according to how long the value must live. Put the maintenance hold and a loaded tenant record in request extensions. Use `laravel::context::add_hidden` for values that downstream work needs, including the panel name and URL, tenant identity, locale, time zone, cluster, parent, write origin and changes captured for undo. Laravel can carry hidden context into jobs. Keep request handles and large objects out of those payloads.

In `RequestContext`, set the locale, handle a remembered login and resolve appearance before Inertia. A remember cookie can restore a user even on a request that later fails CSRF. Record `LoggedIn` while that information is available. Read the zone from `i18n::timezone()` and the formatting locale from `i18n::formatting_locale()`. Check `Context::current()` when a caller might run outside a request. Without a context the zone defaults to UTC and there is no identified tenant.

### Catalogs

Change `packages/core/lang/en.json` and `packages/core/lang/vi.json` together. Include accessible names and check the interpolation variables in both locales. CI copies the catalogs to `rust/halogen/resources/lang/`. See `i18n/mod.rs` for the Rust embeds. A host can offer `vi` directly and override individual messages with `Panel::translations`. The Forge's overrides live in `examples/forge/lang/overrides/`.

An application's and a plugin's own words are translated by Laravel's `lang/<locale>.json` files, by their English text. A plugin registers its directory with `app.translations(laravel::embed!("lang"))` in its service provider. Official plugins ship `lang/vi.json`.

Retain each `Label` until the request resolves it. `Label::text` reads the framework's locale, which the panel sets for a request and its jobs carry, so `lang::get!`, a mail and a dispatched job follow the panel. For work in another locale, as a mail to someone else, use `i18n::in_locale`, or `i18n::within_locale` where the work awaits.

### Crossing a queue

Capture `Workplace::current()` in the payload. See `workplace.rs` for the panel name, URL, routing, tenant, origin and locale. Even when the queue propagates context in production, a test can execute a job with a context of its own. Restore the workplace with `enter()`. Use `authorize(&user)` when the work requires admission and membership to be checked again. Wrap work in `scope` when it must restore the caller's context afterwards.

For short-lived state shared across requests, bind a Laravel cache entry to the user and an expiry. Make a single-use operation conditional on winning the removal. The undo path proceeds only for the caller whose `cache::forget` removed the entry.

## Inertia from a package

Read the panel's implementation of `inertia::Middleware` in `http/middleware/handle_inertia_requests.rs`. Trace a page or shared prop through the five methods of `HandleInertiaRequests`.

| Method       | Responsibility                                                                                                                                                                                                                                               |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `root_view`  | Render `rust/halogen/resources/views/app.html`. Place the import map and module preloads before their consumers, then fonts, stylesheets and nonced branding. Preload the messages and opening chunks before the app entry. Prefetch other pages afterwards. |
| `version`    | Use `AnyPanel::asset_version`. Include the app, fonts, selected stylesheet or theme, modules, presets and extra stylesheets. The host's Vite hash describes different assets.                                                                                |
| `share`      | Expect this to run before route middleware, even on partial reloads. Delay work that needs a tenant or the handler's result until the prop resolves.                                                                                                         |
| `configure`  | Encrypt history unless the host calls `without_history_encryption()`. Clear history on logout. Disable the host's SSR gateway unless the panel selects `Panel::ssr`.                                                                                         |
| `error_page` | Render panel failures with `Halogen/Error`.                                                                                                                                                                                                                  |

Let the initial shell read navigation drawings from `iconNodes` and reserve space for drawings the renderer supplies. Keep the login form usable while the bundle loads. Skip the shell when `RootPage::ssr()` indicates server markup. Use `.without_ssr()` for pages that must render in the browser, including guest, custom and error pages.

### Typed pages and props

Declare the name in `halogen_schema::PageComponent`, the props in `halogen_schema::props` and `contract/v1/pages.schema.json`, and the renderer file under `PAGES`. Preserve the typed `panel` and `auth.user` props. Use `schema::PanelUser` to select the allowed user fields. Share the admission decision with authentication through `panel_access`. The browser fetches its interface messages from `panel.catalogUrl`.

- Assemble `heading` from resource hooks. Use `schema::RECORD_TITLE` (`$title`) for the record title. Send breadcrumbs on record and relation pages. Keep a crumb's title without its URL when the user can't open it.
- Limit sub-navigation to reachable entries and authorize the target on its own route. Load `subNavigationBadges` after the page in a separate request.
- Follow `contract/README.md` for props that name icons. Collect drawings with `icon_nodes::of` and defer that work with `icon_nodes::prop`. Give independently loaded props their own drawings. Limit `recordIconNodes` to the dynamic columns and record action states involved.

### Compute only the requested props

Authorize the page on every visit. Put costly work behind `inertia::lazy`, `optional` or `defer`. A partial reload for a notification count should be able to skip the list query and schema. Follow `record_modal_prop` for a simple resource. With `?create=1` or `?edit={key}` the modal belongs on the initial page and uses a lazy prop. Otherwise make it optional.

Choose where a result can be reused.

- Within a request, use `http::memo::once` over `laravel::once_for`. Include each input that changes the result in the key. Use `once_borrowed` for borrowed computations that should allow another attempt after a failed lookup.
- Between visits, Inertia once props let the browser retain navigation, the user menu and resource schemas. Use content hashes that agree across application instances. Keep record data out of these props. Let `PageResponse` share navigation once the route establishes access and tenancy. Skip the work on a partial visit that doesn't need navigation.

### Schema answers and policy decisions

The same declaration and answer must always produce the same schema. Evaluate a request-dependent closure while collecting the answer. Calling it later during construction could put two schemas under one key.

1. Use `ResourceSchema::table_answer` and `schema_answer` for user and request decisions. Follow `TableAnswer`, `SchemaAnswer` and `UserTable` in `resource/answer.rs`. Reuse that table for rows, counts, exports, actions and programs. Reading rows shouldn't repeat the column policy checks.
2. Construct the table and resource with `table_schema_for` and `schema_for`. Pass resolved field access into `form_schema_for`. When a closure's input can't go into the key, include the output it determines in the answer.
3. Include the page's form, infolist access and live settings in `PageAnswer`. Its `key` hashes the revision, surroundings and answer. Account for panel, locale, form defaults and content locales. In `http/handlers/resources.rs`, `schema_prop` defers construction until the browser needs the result. Compare two users and two locales as in `rust/examples/demo/tests/panel/schema_keys.rs`.

For user decisions, `http/user_decisions.rs` marks GET and HEAD through `user_decisions::enter`. Use the policy and page authorization helpers so `decided_once` can distinguish user, tenant, panel, resource or page and ability. A write can change the decision during the request. Ask again on each write.

For record decisions, follow `resource/decisions.rs`. Generated checks use `decided` within `reading(user, &record, future)`. Pass the `ReadRecord` retained by `Seen<PageReader>` to the other props. Wrap their checks in `ReadRecord::reading` to reuse decisions for the same record and user. Find and authorize the record again for a write, under the applicable lock or version check.

### Toasts

Call `Notification::send()` for feedback on a page. In `notification/mod.rs`, accumulate the toasts in hidden context and flash the whole `toasts` array in order. Check that feedback from two hooks and a save can arrive together. Use a delivery channel available to the recipient for a background job, which has no Inertia flash.

Use `NotificationAction` for the action on a toast. Preserve its identifier `undo` across locales. Check `schema::Flash` for other response state such as `conflict` after a stale save.

## Requests and validation

Choose extraction according to when access must be checked. Put a body consumer such as `Request`, `Valid<T>`, `ValidRequest<T>` or `Json<T>` last. Middleware can call `load_input` for parsed values. When a refusal must precede validation, take `Request`, authorize the caller and then call `request.validate::<T>()`. Parse credentials with `Password` fields early to keep passwords out of flashed input.

**Keep the check with the submission.** Read `Precognition::current()` in the handler. A single request can lead to several operations, each with its own input and check. The engine and generated code must never infer the check from the surrounding request.

- Use `Write::new(kind, values, version)` for a save, with `ExpectedVersion::of_request` of `version.rs` for the version that its `If-Match` names, and `Write::unversioned(kind, values)` for a create. `asking` adds the check. In `resource/write.rs`, `WriteKind` distinguishes the whole form, section, cell, program, undo, import and replica. A write at `ExpectedVersion::Missing` answers a 428. Follow `http/handlers/pages.rs` and `registrations.rs` for forms outside a resource.
- Use `RunInput::sent(values, check)` for an action. Keep the modal values and optional check together through validation, preparation and execution. In `action/run.rs`, `RunInput::new(values)` runs normally. Programs can request whole-input checks with `RunInput::checking(values)` and `Write::checking(kind, values)`. Check `records/mod.rs` for callers that validate before confirmation.
- Pass `&RunInput` to a relation manager's `BoundRelation::link` and generated `join_values`. Match the signature in `relation_manager/nested.rs` too. Follow `rust/halogen-macros/src/relation_manager.rs` into `validate_join_row` in `resource/engine/managers.rs`. It builds a form write with the same values and check, so a field check returns only the requested errors. When `input.is_check()`, verify the linkable keys and authorize the records. Call `input.stop_check()?` before any link changes. A successful check answers 204.

Use a Laravel `Ability` for synchronous or asynchronous policy functions. Await `check` and propagate the refusal with `authorize()` or read the decision with `allowed()`. Build dynamic `Rules` with `field`, use `sometimes` for a partial update and attach additional failures by field with `InvalidInput`. Return validation errors through Laravel so Inertia receives the error bag and JSON clients get 422 with `message` and `errors`.

Use `request.current_route()?.param(name)` for a path or domain parameter in an optional lookup and `form_urlencoded::parse` for the raw query. Give a database conversion its target, as in `let value: Value<'static> = x.into();`. Preserve the intended destination across a browser gate. For JSON, keep the status and error body. Route API problems through the API responder so router and middleware failures have the same shape.
