# Reads and pages

Paths start at `go/` unless they name another directory.

## Read records for a viewer

`scope(ctx)` applies tenant ownership, the host's `Scope`, then its `QueryFunc`. An error of a host's function travels in the query's arguments, so whatever reads the query returns it: see `rows.NarrowedOr`. An owned resource yields no records outside a tenant. Use `scoped(ctx)` for ordinary reads and respect the relation and trash scopes. The host can call `ScopedQuery` to get an error for a missing tenant. Put SQL that varies by engine in `internal/dialect` and inspect the connection's dialect. Leave driver selection to the application.

Project only the route key, title and attributes a viewer needs. Withhold denied data even when a hidden field refers to it. Let `encoding/json/v2` apply embedding, tags and custom marshalers. In `internal/wire`, `Writer` encodes the record and picks the requested members with a `jsontext.Decoder`. The page writer represents integers outside JavaScript's safe range as strings. Give a changed record a fresh writer. Never share one across goroutines.

### Reuse a decision within a read

`asksOnce` marks GET and HEAD requests. In `user_decisions.go`, `decidedOnce` distinguishes the policy or page, ability, user, tenant and panel. Inertia can share props before the tenant is known. Obtain the page request via `pageOf` before evaluating a policy in shared props.

Start a page read with `pg.reading()`. Then `pg.authorize` can reuse its answer for the same record and ability. Give relation managers, sub-navigation and discussions the record that the page loaded. Ask again on a write. A decision can depend on a value or count the write changes.

### Give each schema its key

Follow `schema_answer.go` when adding anything that changes what the viewer sees.

1. Start with the booted declaration. `userTables` resolves the table for this viewer. Use that view for rows, counts, exports, actions, the HTTP API and MCP. Collect request-dependent labels, policies, field adjustments and action settings in `schemaAnswer`.
2. In `schemaProp` collect page-specific `schemaChanges`. `schemaKey` uses `onceKey` to hash the revision, answer, changes and whether the panel broadcasts. Instances of one deployment must agree on the hash. Navigation and user menu keys also depend on content.
3. Build the schema inside the once prop when the client lacks that key. Derive its icon drawings from the result. If a callback here could return different answers for two users, evaluate it before computing the key. Cover personas and locales in `examples/demo/tests/panel/schema_keys_test.go`.

## Send the page

Define props in `internal/pages`. Name the struct after the contract definition without its `Props` suffix. Render a typed page with `inertia.RenderPage`. Use `pages.Render` when the page needs keys such as `widget:{name}` that only exist at render time (LG22).

Use the contract's `schema` type for an ordinary prop and `schema.Nullable[T]` where absence differs from JSON null. A lazy, deferred, optional, once or live prop takes `*inertia.Prop` with `omitzero`. A nil prop must be left out. Check that a page doesn't declare a shared prop again, since the page value would overwrite it.

Registration encodes the fixed portion of `panel`. In `share` withhold user data until admission, including on error pages. When two props read the same data, let both call a function built with `sync.OnceValues`. Reloading one badge should leave an unrelated list query untouched.

Send icon drawings alongside the props that refer to them. `icons.Of` in `internal/icons` visits the properties the contract names. `icons.Named` takes a list of icons and `icons.Prop` builds the page's `iconNodes`. Include drawings with each independently loaded prop. For a row, `recordIconNodes` combines icons from its cells and action states.

### Labels and notifications

Keep core and official plugin catalogs complete in English and Vietnamese (D82). Change both `packages/core/lang/en.json` and `packages/core/lang/vi.json` at the repository root when adding a core message. English defines the keys and fallback. Vietnamese uses `.other` for every count, so the English `.one` form doesn't require a Vietnamese counterpart.

CI copies the files to `go/internal/lang` so the published module can embed them. Edit the sources. `internal/lang/lang.go` embeds each file, and `messages.New` loads `lang.English()` and `lang.Vietnamese()` and checks coverage before the host's overrides. See `TestTheVietnameseCatalogWordsEveryMessageOfHalogens` in `examples/demo/tests/panel/languages_test.go`. CI also copies The Forge's own words and overrides from `examples/forge/lang`.

- Offer Vietnamese with `Locale("vi")` or `Locales`. `Translations` adds another locale or overrides core messages. Unspecified keys keep their translation or use the fallback.
- An application's and a plugin's own words are translated by Laravel's `lang/<locale>.json` files, by their English text. A plugin registers its embedded files with `Registrar.Translations` in `Install`. Official plugins ship `lang/vi.json`. `halogen:doctor` lists what a panel's locale leaves in English.
- Resolve notification titles in the request's locale. Return any error from `halogen.NewNotification(title).Send(ctx)`. The collector flashes the notifications together under `toasts`.

### Renderer, view and assets

`Renderer` embeds `laravel.Package`. Its `Bundle` method supplies a `RendererBundle` with an ID, npm package, styles, built files, shared modules and generator stubs. `RendererBundle.Check` compares the schema version in `version.json` with the module's. The panel registers the renderer, whose `Register` calls `RendererBundle.Serve` to serve `/vendor/halogen-<id>/`. A renderer's package declares its bundle and leaves the rest to that. Keep framework names within renderer packages and examples (D57). Check that boundary with `npm run neutrality:check` and the bundle with `halogentest.AssertRendererConforms`.

`views/app.html` calls `layout.Of` for the panel or login shell during loading. Supply navigation groups with their own `iconNodes`. Use the manifest through `Bundle.Preloads` in `internal/bundle` for the entry and initial page chunks. Preload the locale module too. `Bundle.Prefetches` supplies other pages. The import map lets asset modules share core, the registry and the renderer's framework.

Follow `currentVersion` in `assetmodules.go` for the Inertia version. It combines the renderer bundle hash with the theme, stylesheets and asset modules. Check changes to a host file in debug mode. The shared asset cases live in `conformance/http/assets/` at the repository root.

| Asset             | Serving rules                                                                                                                                                                                                                                                                                                                  |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Embedded renderer | `RendererBundle.Serve` in `renderer.go`. It uses `bundle.Brotli` for a client accepting Brotli when the build contains a compressed copy. Other files can use gzip on demand.                                                                                                                                                  |
| Public host file  | Register themes, styles, asset modules and their chunks through `assets.ServePublic`. Cache compressed data and serve a matching content hash as immutable. Debug mode rereads files. `assets.CurrentURL` supplies the current hash.                                                                                           |
| Locale module     | In `locale.go` encode the merged catalog as a deterministic ES module. `assets.Generate` hashes and compresses it. `panel.catalogURL` returns `{panel}/lang/{locale}.js?id={hash}`. Include tenant domains. Serve a matching hash as immutable and return the current module with `no-cache` for an absent or mismatched hash. |

`Panel.SSR` opts into the application's Inertia rendering server with `INERTIA_SSR` configured. Decide whether to render in the browser before returning a response. Laravel attempts server rendering in the response's `Then` after middleware returns.

- In `stack.go`, `rootView` calls `inertia.WithoutSSR` when SSR is off. Guest and custom pages use `pages.RenderInBrowser` even when it's on.
- Paint the shell in `views/app.html` only when `.SSR` is false. That covers a failed server render too.
- `ServerRendering` returns an `ssr.Rendering` containing the renderer's server module, which the host passes to `SSR` from a package of its own (`react/ssr`), locale messages and the asset version. `halogen:ssr` and the doctor use `internal/ssr` to write and check the files in `bootstrap/ssr`.
