# S6: the Go edition (2026-12-11)

- **Task:** P69 T69.12
- **Question:** can Halogen's panel, its builders and Shop's products resource be written for Laravel for Go with its public API alone, in Go's own spelling, emitting the same schema as Rust and answering Shop's smoke case the same? What does each Rust shape become, and what does Laravel for Go lack?
- **Tested against:** `go.laravel.com` v0.3.0 (the minor the module requires; its source under `~/go/pkg/mod/go.laravel.com@v0.3.0`, its guides in that tree's `docs/`), Go 1.27.0 (the toolchain that `go 1.27` selects), `github.com/gertd/go-pluralize` v0.2.1. The spike's code was checked with `go build` and `go vet` in `go/` and `go/examples/shop`; its tests are written, and CI's `go` job runs them.
- **Result:** GO, with three changes to the plan (below): forms validate through Laravel for Go's own validator, the renderer is a package that the application lists, and a builder's setter owns a concept's name where Go can't overload. LG1 stays an ask; LG2 shrinks to the forms that have no struct.

## What the spike built

- `halogen` (the module's root package): `Panel[U]`, `Resource[M, U]`, `Policy[M, U]`, the capability interfaces, the naming rule (`names.go`), the panel's middleware stack and routes, the resource pages, the shared props, toasts (`Notification`), the `Renderer` interface and the root view (`views/app.html`).
- `form`: `Form`, `TextInput` (`NewTextInput[V Scalar](field *V)`) with `Label`, `Required`, `RequiredOn`, `Disabled`, `DisabledOn`, `HiddenOn`, `MaxLength`, `Placeholder` and `HelperText`.
- `table`: `Table`, `TextColumn` (`NewTextColumn[V any](field *V)`) with `Label`, `Sortable` and `Searchable`, the table's defaults and the card's places, as Rust gives them.
- `internal/bind` (the probe and the bound form and table) and `internal/grid` (the columns of a grid by container size), which only the module's packages import.
- `halogentest/parity`: Go's half of builder parity, with `resources/resource-names` built and every other case in `conformance/parity/known-missing.json` for P70.
- `examples/shop`: Go Shop, with Rust Shop's team, categories and products, their seed and the products resource, and the smoke runner over `conformance/http/smoke/`, whose other cases are in `tests/smoke/known-missing.json` for P70.

## Builder spelling

- **Constructors are `NewX`** in the builder's package: `halogen.NewPanel`, `halogen.NewResource`, `form.New`, `form.NewTextInput`, `table.New`, `table.NewTextColumn`, `halogen.NewNotification`. The type keeps the concept's name.
- **Builders chain through pointer receivers** that return the same pointer, with no functional options, as `routing.Router` and `schema.Column` do.
- **A field is a pointer into the probe**, typed by a generic constructor: `form.NewTextInput(&p.Name)`. `TextInput` takes `V Scalar` (strings and numbers, and pointers to them for a nullable column); `TextColumn` takes any `V`. The compiler checks that the field exists and that a text input edits text or a number; Rust's `Post::title` gives the same check through the column's type.
- **Generic methods (Go 1.27) carry the form and table functions.** `Resource.Form[F FormSchema](build func(p *M) F)` lets a host write `func(p *models.Product) *form.Form { … }` with no interface in its signature: a plain `func(*M) FormSchema` parameter would refuse `func(*M) *form.Form`, since Go's function types aren't covariant.
- **Setters follow T69.14's grammar in Go's form:** `X(value)`, `X()` for a flag, `XOn(operations...)`. No setter takes a `bool`. Enum constants carry their type's name: `halogen.OperationEdit` (an alias of `schema.Operation`, so the schema's constants and the builders' are one type), `halogen.StatusSuccess`.
- **Go has no overloading, so a builder's setter owns a concept's name.** `Resource.Slug(string)`, `ModelLabel`, `PluralModelLabel` and `NavigationLabel` are setters, and the capability interfaces read them through `Labels()`, which returns all four, and `NavigationItem(base)`. Rust's `slug()` getter and `slug` setter live on different types (the trait and the macro's input), which Go's one-type builder can't do.
- **Problems are returned, not panicked.** A builder resolves its fields at boot and returns every problem; the resource joins them, and `Panel.Register` returns them all with `errors.Join`, so the application fails to start with the whole list (`panel_test.go`).

## The probe and its boot errors

A resource hands its form and table functions a probe, `new(M)`. At boot (`Resource.Boot`, which `Register` calls) each field pointer is matched by type and address against the fields that `db.Fields(reflect.TypeFor[M]())` reads, the same public function that Laravel for Go's scanner uses, as `rule.Field`'s pointers are matched by address in its validator. A pointer resolves to the field's column, its index path and its Go type. Boot fails with:

- a pointer outside the probe, or to a field that isn't a column (`db:"-"`, or a relation's `model:"…"` field): `the form's component 3: a string isn't a column of post: pass a pointer to one of its columns' fields, such as &p.Name`;
- a column whose JSON name isn't the column's (`post's body column is "content" in JSON: tag it json:"body"`), since a form reads a field's value from the request under its column's name and a record's attributes keep their column names;
- two fields or two columns of one column, a resource with no table, a slug or a panel ID that isn't kebab case, two resources with one slug, and a panel with no renderer or no access ability.

The model's ID column comes from `model.KeyField` and `db.Fields`; its route key from the model's `RouteKeyName() string`, as `model.FromRoute` reads it.

## The resource's type parameters

`NewResource[M, U]()` names both: Go infers a type parameter from a function's arguments only, and the resource's constructor has none. `Policy[M, U]` is a struct of the policy's abilities as Laravel for Go writes them (`func() auth.Ability[U]` for `ViewAny` and `Create`, `func(*M) auth.Ability[U]` for `View`, `Update` and `Delete`), so a host passes its policy functions as they are (`policies.UpdateProduct`). An ability that a policy leaves out allows everyone whom the panel lets in, as a Filament resource without a policy does. The panel is `Panel[U]` over `auth.Authenticatable`, and its access is an `auth.Ability[U]`.

## The capability interfaces

P67's traits became interfaces of package `halogen`; a record crosses them as an `any` holding the resource's `*M`, where Rust passes `&dyn Any`. Every interface reads the user from the `context.Context`, as `auth.Authorize` does, so none is generic over `U`. An authorization check returns the policy's own error, so a denial keeps its status and message (`auth.DenyAsNotFound()` answers 404, as Rust's `Access::deny_as_not_found` does); a page that only shows what the user may do turns it into a flag.

| Rust trait | Go | Spike |
|---|---|---|
| `Resource<U>` | `AnyResource`: the required capabilities embedded, plus `Boot() error`; an optional capability is an interface that a type may implement, found by a type assertion, as `io.WriterTo` is | built |
| `ResourceIdentity` | `ResourceIdentity`: `Labels`, `RouteKeyName`, `RouteKey(record)` | built |
| `ResourceNavigation` | `ResourceNavigation`: `NavigationItem(base)` | built |
| `ResourceSchema` | `ResourceSchema`: `Declared()` | built |
| `ResourceReads` | `ResourceReads`: `Query(r)`, `Index(r, query)`, `Find(r, param)`, `Attributes(record)` | built |
| `ResourceWrites` | `ResourceWrites` (optional): `Store(r)`, `Update(r, record)`, `Delete(ctx, record)` | built |
| `ResourceAuthorization` | `ResourceAuthorization`: `AuthorizeViewAny`, `AuthorizeCreate`, `Authorize(ctx, ability, record)`, each returning the policy's own `*auth.Denial`, which a page turns into a flag | built |
| `ResourceActions`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog`, `ResourceDiscussions` | optional interfaces of the same shape | P70 |

`*Resource[M, U]` implements them all over a model; a host may implement them over something that isn't one.

## Routes, the stack and the session

- **Route names** are `halogen.<panel>.<slug>.<verb>` with Laravel's resource verbs: `index`, `create`, `store`, `edit`, `update` (PUT and PATCH) and `actions` for `POST {record}/actions/{action}`, plus `halogen.<panel>.home`, which sends the user to the first resource they may list. `Router.Prefix(...).Name(...)` composes them.
- **The panel inside `app.Web` doesn't work without LG3.** The plan was to try Filament's shape first (`laravel-go/filament/panel.go`: a panel in the web group, with a replaceable group). A panel needs its own `inertia.Middleware` value (its root view, its shared props, its asset version); the application's web group carries the host's. `Router.Without(inertia.Middleware{})` matches by concrete type and excludes every middleware of that type, whether inherited or the group's own (`routing/router.go:293-305`), so the panel's own value is excluded with the host's. Two Inertia middlewares nested answer the panel's version with the host's 409, forever, as in Rust.
- **So the panel registers with `Registrar.Bare`** and composes its stack: the application's `EncryptCookies`, `StartSession` and `ValidateCSRFToken` values, then `auth.Session[U]`, the panel's `inertia.Middleware`, its root view's data and its toasts; each route adds `auth.Authenticate` and the panel's access ability. The session's store is built privately and lives only in the web stack's `StartSession` (LG1). The panel reads those values from the application's final `*laravel.Middleware`, which `Registrar.Middleware`'s change receives: Laravel runs package changes before `Options.Middleware`, on the same value, and builds the router after both, so the values the panel reads are the application's final ones, `Except` lists included. This reads only public API, but it depends on the web stack holding values of those types: a host that replaces `StartSession` with its own type leaves the panel without a session. **LG1 stays an ask**: a public accessor for the configured session middleware or store, or a `Registrar` method that groups routes under the web stack's session and CSRF parts alone.
- **One Inertia middleware per panel**, whose version is the hash of the renderer's `app.js`, `app.css`, `fonts.css` and `manifest.json`, and whose root view is the panel's `halogen-<panel>::app`: a views namespace is one package's, so each panel registers its own.
- **The renderer is a package the application lists** (`react.New()` in `Options.Packages`), which serves its bundle under `/vendor/halogen-react/` as Laravel for Go's packages guide documents, and the panel names it with `Renderer(react.New())` to read its ID and bundle. A panel that registered the bundle itself would clash with a second panel on the same renderer, since an assets namespace is taken once.

## Validation, and LG2

The plan was Halogen's own path-keyed rule runner until LG2. A model-backed form needs none: `validation.FieldRules` is an interface (`FieldSpec() (ptr any, rules []Rule, label, invalid string)`), so Halogen builds one per field that the operation writes, pointing at that field of a scratch `new(M)`, and calls `r.ValidateInto(scratch, rules...)`. Laravel for Go binds the body by JSON names, validates, and answers a failure as it answers any form's: back with errors, or 422 JSON. The resource then copies only the fields that the form writes on the operation from the scratch record to the record, so a forged `id`, a column of no field, a hidden field or a disabled one never reaches the database, and an update writes those columns alone (`model.Update` with their `db.Values`). Standard over custom: this is the framework's documented validator, its messages and its error responses.

**LG2 shrinks** to what has no struct: an action's modal, a filter form and a repeater's items, whose fields are known only at run time. It stays an ask for P70.

## Toasts

`collectToasts`, the stack's innermost middleware, puts a request-scoped list on the context; `NewNotification(title).Send(ctx)` appends to it, and once the handler returns the list is flashed as one `toasts` array with `inertia.Flash`, inside `StartSession`, so it reaches the page the request redirects to. The messages come from the `en` catalog that `lang.English()` embeds, which the panel also shares as `translations`.

## The naming rule

`names.go` implements the contract's rule and passes every case of `conformance/vectors/names.json` (`names_test.go`), with `HTTPLogEntry` deriving what Rust's `HttpLogEntry` does. Plurals come from `github.com/gertd/go-pluralize`, the port of the npm package `pluralize` that Laravel for Go's `str` package already depends on, so it adds no module to a host's build. `str.Plural` itself isn't used: it inflects acronyms and non-ASCII words by its own rules, which the contract's rule doesn't have.

## Changes to decisions and the plan

- **T69.12's rule runner:** replaced by Laravel for Go's validator over a scratch record (above); LG2's scope shrinks to forms without a struct.
- **T69.12's `go/react`:** the renderer registers its own assets as a package, and a panel names it.
- **Vocabulary (T69.14):** in Go, a builder's setter owns a concept's name and a capability reads it through another method (`Labels`); the vocabulary's getter rule gains that note.
- **Store's defaults:** `model.Create` inserts every field of the record, so a column that the form doesn't write gets its field's Go zero value, unless the model tags the field `db:",default"`, which Laravel for Go documents for a column with a database default: then a zero value leaves the column to its default. Go Shop's `Product` tags `stock`, `status` and `featured`, so a new product is a draft with no stock, as in Rust, which writes only the form's columns. Its create page still can't save a product until the form has a `Select` of its category (below).

## What Go Shop needs that the spike doesn't have

Each goes with P70, which owns Go's parity; none is faked in Go Shop.

- A `Select` of the product's category (`category_id`, a required foreign key): without it the create page renders but a save fails on the constraint.
- A numeric `TextInput` for `price` (`numeric.Decimal`, with a prefix and a money mask) and `stock` (with a minimum and a suffix), and the slug's `deriveFrom`, `regex` and `unique`.
- A `RichEditor` for the description, a `FileUpload` for the images (Go Shop's products table leaves `images` out until then), a `TextColumn` over a relation (the category) and money and numeric formats, and the `SelectFilter`s.
- The login pages: a guest is sent to the application's route named `login`, which Go Shop doesn't have yet.
- The other smoke cases (`categories`, `customers`, `order-items`, `orders`, `tags`), with their resources.
- The shell that the root view paints before the bundle runs, the import map of the bundle's shared modules, and `head` tags for the bundle's preloads (LG7).
- A record's attributes are the model's JSON, every field; Rust sends the columns that the page shows. An integer past `Number.MAX_SAFE_INTEGER` is already sent as its text, as Rust's `to_wire` sends it, so a large key stays the route key that the record's URLs and abilities name.
- Typed built-ins beyond `TextInput` and `TextColumn`: `go/schema`'s `BuiltinComponent` and `BuiltinColumn` decode those two alone and refuse any other built-in, while forms, infolists and tables carry the open `Component` and `Column`, so every corpus case still round-trips. Each builder that P70 ports adds its typed built-in.
- `ResourcesCreateProps` and the other page props in `go/schema` that embed `SharedProps`: the pages build their props as `inertia.Props` maps through `inertia.Render` (`go/pages.go`), since rendering a typed page struct with `inertia.RenderPage` would override the shared props.
- The request's locale and time zone in the shared props, which are `en` and `UTC` until the panel reads them from the request (`go/share.go`).
- A test of the root view (`go/views/app.html`) in the panel's tests, beside `go/react`'s test of the bundle and the import map.
- A store step in `conformance/http/smoke/products.json` once Go Shop's form can save a product: an admin creates one and reads it back with its defaults, and the staff's store is refused.

## Laravel for Go asks

- **LG1** (session for `Bare` routes): needed, as above.
- **LG2** (rules keyed by input path): needed for forms without a struct only.
- **LG3** (`Without` for inherited middleware only): would make the panel-in-`Web` shape work; optional once LG1 lands.
- **LG9** (escaped `WhereLike` patterns): the list's search sends the user's text inside `%…%`, so a `%` or `_` in it is a wildcard.
- **LG14** (`str.Slug` and apostrophes, minor): `str.Slug("Chef's Knife")` is `chef-s-knife`, where Laravel's `Str::slug` gives `chefs-knife`; upstream closed #208, which asked for it, so it isn't asked again. Go Shop's seed drops apostrophes before `str.Slug` so its slugs match Rust Shop's.
