# The Forge in Go

The Forge is Halogen's reference app, a software magazine and its community, and it uses every feature where the magazine needs it. This is its Go edition, written with Laravel for Go and Halogen's Go module. It runs on the same domain and seed as the Rust edition in `rust/examples/demo`, so every HTTP case of `conformance/http` outside `smoke/` names the same records, keys, slugs and counts in both. Its admin panel holds what Halogen's Go edition can declare so far, and each wave of P70 adds to it until it matches the Rust edition.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, and the packages, which are the React renderer and the admin panel |
| `models` | The whole domain, as the Rust edition's models and enums: the staff (`User` with its `Role`, and the titles each works for) and the titles (`Publication`); the newsroom's `Category`, `Tag`, `Post` (whose hooks keep its slug in step with its headline) and `Comment`; the events desk's `Venue`, `Meetup` and `AgendaItem`; the audience desk's `Subscriber` and `Issue`; the `Setting` row, the website's `Redirect` and the lists' `SavedView`. `Slug` writes a slug the way Laravel's `Str::slug` does |
| `policies` | What each `Role` may do in the panel, with the posts, the sections and the tags, and with the post form's fields, as the Rust edition's policies say it |
| `database/migrations` | Every table of the Rust edition, in its order and with its indexes: the domain's tables, the framework's sessions, cache, queue and workflow tables, Halogen's activity log, notifications, saved views, imported rows, collaborative drafts and discussions, and the search indexes on each engine |
| `database/seeders` | The seed: the Rust edition's rows in its order, with dates at fixed offsets from the day it runs |
| `admin` | The admin panel at `/admin`, with each title's pages under its slug, such as `/admin/forge`, and the posts, the sections and the tags |
| `tests` | The test client on the seed, with the fixed application key that the seed's encrypted columns decrypt under; the HTTP cases' runner in `tests/conformance`; and the feature tests that only the Go edition shows, by area, in `tests/posts` and `tests/taxonomy` |

## Logins

Every staff member logs in at `/admin/login` with the password `password` and opens the titles they work for. When a case names a role as its persona, the conformance runner acts as the first staff member who took that role.

| Name | Email | Role | Titles |
|---|---|---|---|
| Linh Tran | `test@example.com` | admin | every title, without a row |
| Minh Nguyen | `editor@example.com` | editor | The Forge, The Anvil |
| An Pham | `author@example.com` | author | The Forge |
| Bao Le | `contributor@example.com` | contributor | The Forge |
| Chi Vo | `moderator@example.com` | moderator | The Forge, The Anvil |
| Dung Hoang | `viewer@example.com` | viewer | The Forge, The Anvil |
| Hai Do | `invited@example.com` | author, unverified | The Forge |

The admin's and the editor's authenticator apps use the Rust edition's demo secrets, which the seed encrypts with the application's key.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, either in the environment or in `.env`. It can be a SQLite file, as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/halogen_demo`. Open `/admin` and sign in as a staff member, and the panel opens the first title they joined.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database. Each test gets a database of its own on The Forge's seed, which `laraveltest.SeedOnce` seeds once beside `RefreshDatabase`.

The conformance runner in `tests/conformance` sends every case of `conformance/http` outside `smoke/` through `halogentest`'s runner, to the host of the application's URL, as a browser on the panel sends them. It acts as the seeded staff member who first took the case's persona (`halogentest.ActAsFirst`) and checks every page against the contract. `tests/conformance/known-missing.json` lists each case that the Go edition doesn't pass yet, with the phase that makes it pass. The runner skips a listed case while it fails, fails a listed case that passes, and fails every other case that doesn't pass.

What only the Go edition shows is a feature test in the area where the feature lives: `tests/posts` reads a post's form as a contributor and as an admin, and `tests/taxonomy` creates sections whose names the top-level ones keep to themselves.

## Coverage map

### The domain and the seed

| Feature | Place | Why it belongs there |
|---|---|---|
| Every migration, in the Rust edition's order | `database/migrations` | The HTTP cases and the browser suite read the same tables in both editions |
| Engine-specific DDL (`unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, the redirects' binary collation on MySQL and MariaDB) | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do |
| A deterministic seed with the Rust edition's keys | `database/seeders` | A case names record keys, slugs and counts that hold in both editions |
| Laravel's slug rule | `models.Slug`, used by the seed and the post's hooks | `str.Slug` splits a word at an apostrophe or a dot, where `Str::slug` drops them (LG14) |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy left by an earlier run still decrypts in the next one |
| Discussions' rows keyed by their moment | `database/seeders/newsroom.go`, `audience.go` | The review and planning threads keep the Rust edition's ULIDs |

### The panel

| Feature | Place | Why it belongs there |
|---|---|---|
| A panel that every staff member enters, with its login, logout and login throttle | `admin/panel.go`, `policies.ViewPanel` | The magazine's whole staff work in it |
| The user's name with their role, such as "An Pham (Author)" | `admin/panel.go` (`UserNameFunc`), `models.Role`'s `Label` | A screenshot of the user menu tells a section editor from a writer |
| Policies by `Role` | `policies` | A persona is a role, never an address |
| Tenants: each title's pages under its slug, the titles a staff member works for, every title for an admin, and the first title they joined as the one the panel opens | `admin/panel.go`, `models.User`'s `Tenants`, `CanAccessTenant` and `DefaultTenant` | The publisher runs two titles, and a writer for one never reaches the other |
| Records owned by their title | `admin/posts.go`, `admin/categories.go`, `admin/tags.go` (`TenantOwnershipRelationship` on `publication_id`) | Each title has its own posts, sections and tags |
| Simple resources, created and edited in the list's modal | `admin/tags.go`, `admin/categories.go` | A tag is a name and its hashtag, and a section is a name and its slug, so neither needs a page of its own |
| Unique fields, unique within the title | the tag's name and handle, the section's slug | Two tags with one name, or two sections at one URL, would confuse the title's website, and another title may use the same words |
| A unique rule over the rows that a callback keeps, with its own message (`UniqueWhere`, `ValidationMessage(form.RuleKindUnique, ..)`) | the section's name, unique among the top-level sections; `tests/taxonomy` | News › Releases and Events › Releases share a name, and two top-level sections may not |
| A field derived from another, with its own rules | the tag's handle, from its name in lowercase, `alpha_num`; the section's slug, from its name, with its pattern and `NotOneOf` the website's reserved paths; the post's SEO title, a copy of its headline until edited | Editors paste the handle as a hashtag, the slug is the section's URL, and the SEO title follows the headline unless an editor writes one for search engines |
| Live validation over Precognition (`LiveValidation`), and a precognitive request that validates the fields its `Precognition-Validate-Only` names and writes nothing | the section's slug; the case `precognition/validate-only` | A taken slug shows its error as the editor leaves the field, through one request that writes nothing, before the name is typed |
| A copyable column with a prefix | the tags' handle, `#` | Editors copy the hashtag into a social post |
| A count column, sortable by the count (`NewCountTextColumn`, with `PostsCount` tagged `model:"count"`) | the tags' and the sections' Posts | An editor sees which topics and sections hold the most posts, and which sit empty |
| The posts' query scope | `admin/posts.go` (`QueryFunc`) | A writer reaches only their own posts, and anyone else's post is a 404 to them |
| A default sort of two levels (`DefaultSortBy`, `NewSort`) | the posts, by stage, then the newest published | An editor reads the list in the workflow's stages, the latest first within each |
| Version tokens and the conflict flash | `admin/posts.go` (`Version` on `lock_version`) | An editor and a writer co-edit a post, and neither overwrites the other's save |
| A ternary filter and a multiple select filter | the posts' published and stage filters | Editors list the drafts, or what is live |
| The posts' list, by key, headline, slug, stage and dates | `admin/posts.go` | The list cases sort, search and page it |

### The post form

| Feature | Place | Why it belongs there |
|---|---|---|
| A value that a create writes for the user, whatever the request sends (`Hidden`'s `FillOnCreateFunc`), beside a read-only select of the same column that the create page hides | the post's author | A new post is the creating staff member's, and the edit page shows whose it is without letting anyone change it |
| A relationship select within its related resource's scope, whose forged choice of another title's record is a validation error | the post's category; the case `protected-state/relationship-scope` | A post files under a section of its own title, never under the other title's section of the same name |
| A select whose options follow another field's value, its choice checked again on the save (`OptionsFunc` over `&p.CategoryID`, with `halogen.TenantKey`) | the post's subcategory | The subsection belongs to the chosen section, within the request's title |
| A field that a policy's ability hides (`VisibleFor`): left out of the form, the record and the write | the fee (`policies.ViewFee`, admins) and the featured flag (`policies.FeaturePosts`, editors); the case `protected-state/forged-values`, `tests/posts` | Only an admin sees what the magazine pays a writer, and featuring a post is the editors' call |
| A field that a policy's ability locks (`EditableFor`): read-only on the form, never written | the category and subcategory (`policies.ViewAnyCategories`), the published flag and its date (`policies.PublishPosts`); the case `protected-state/forged-values`, `tests/posts` | A contributor sees where their draft is filed and whether it is out, and an editor files and publishes it |
| A field that an expression shows (`VisibleWhen`), never written while it is hidden | the publication date, while the post is published; the case `protected-state/hidden-by-expression` | A draft has no publication date, whatever a save sends |
| A disabled field with a Markdown hint in a color, its icon and the icon's tooltip | the canonical URL, "Set on **import**" in the info color, with a lock | Only the posts import sets the original's URL, and a writer who wonders why the field is locked reads the reason beside it |
| Number inputs with bounds and a suffix, and a money input | the reading time ("min"), the fee in đồng | A reading time is between one minute and ten hours, and a fee is never negative |
| A toggle with icons and a color, a date and time picker with a minimum, a date picker, and checkboxes and inputs with helper text | the published flag, its date from the magazine's first issue, the last day shown, the featured flag and the fee | Each says what it changes where the editor sets it |

### Not placed

These are what the Rust edition's panel has and the Go edition doesn't place yet, each with the place it lands in and the task that brings it:

- **The tenant menu and the tenant's name in the shared props**: `admin/panel.go`, T70.38.
- **Navigation without an item** (the tags, which editors curate from a post): `admin/tags.go`, T70.15.
- **The relationship filters** (the posts' author and category), which need the staff resource in the panel to scope their options: `admin/posts.go`, with the staff resource's wave of P70.
- **The post form's other fields and its layout** (the stage, tags, reviewer, excerpt, content, cover and visibility, the "Publishing" section with `PublishNow` beside its heading, and the form's sections and grid): `admin/posts.go`, T70.5, T70.7, T70.9 and T70.13.
- **A live field that the server fills** (`AfterStateUpdated`, a meetup's capacity from its venue): the meetups resource, T70.42.
- **A field's default computed for the user** (`DefaultFunc`, an issue's send time on the next Monday morning): the issues resource, T70.42.
- **The comments, staff, venues, meetups, subscribers, issues, settings and redirects resources**, with their policies: their waves of P70.
- **The seed's media files** (avatars, the logo, covers, venue photos, slides): the rows name their paths, and the files come with uploads, T70.13.
- **The AI tables and Bao Le's forgotten access token** (`halogen_oauth_*`, `halogen_access_tokens`): P54 and P55, after 1.0.
