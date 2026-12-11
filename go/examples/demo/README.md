# The Forge in Go

The Forge is Halogen's reference app: a software magazine and its community, which uses every feature where the magazine needs it. This is its Go edition, written with Laravel for Go and Halogen's Go module, on the same domain and seed as the Rust edition in `rust/examples/demo`, so that every HTTP case of `conformance/http` outside `smoke/` names the same records, keys, slugs and counts in both. Its admin panel holds what Halogen's Go edition declares so far, and grows with each wave of P70 until it is the Rust edition's whole.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, and the packages, the React renderer and the admin panel |
| `models` | The whole domain, as the Rust edition's models and enums: the staff (`User` with its `Role`) and the titles (`Publication`); the newsroom's `Category`, `Tag`, `Post` (whose hooks keep its slug to its headline) and `Comment`; the events desk's `Venue`, `Meetup` and `AgendaItem`; the audience desk's `Subscriber` and `Issue`; the `Setting` row, the website's `Redirect` and the lists' `SavedView`. `Slug` writes a slug as Laravel's `Str::slug` does |
| `policies` | What each `Role` may do in the panel and with the posts, the sections and the tags, as the Rust edition's policies say it |
| `database/migrations` | Every table of the Rust edition, in its order and with its indexes: the domain's, the framework's sessions, cache, queue and workflow tables, Halogen's activity log, notifications, saved views, imported rows, collaborative drafts and discussions, and the searches' indexes on each engine |
| `database/seeders` | The seed, the Rust edition's rows in its order, with dates at fixed offsets from the run's date |
| `admin` | The admin panel at `/admin`, with the posts, the categories and the tags |
| `tests` | The test client on the seed, with the fixed application key that the seed's encrypted columns decrypt under, and the HTTP cases' runner in `tests/conformance` |

## Logins

Every staff member logs in with the password `password`. The conformance runner acts as the first staff member of each role when a case names that role as its persona.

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

`DATABASE_URL` names the database, in the environment or in `.env`: a SQLite file as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/halogen_demo`. The Go edition has no login pages yet, so the panel is reached through the tests, which sign in as a staff member.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database, each in a database of its own on The Forge's seed, seeded once with `laraveltest.SeedOnce` beside `RefreshDatabase`. The conformance runner, `tests/conformance`, sends every case of `conformance/http` outside `smoke/` with `halogentest`'s runner, as the seeded staff member who first took the case's persona (`halogentest.ActAsFirst`), and checks every page against the contract. `tests/conformance/known-missing.json` lists each case that the Go edition doesn't pass yet, with the phase that passes it: the runner skips a listed case while it fails, fails a listed case that passes, and fails every other case that doesn't pass.

## Coverage map

### The domain and the seed

| Feature | Place | Why it belongs there |
|---|---|---|
| Every migration, in the Rust edition's order | `database/migrations` | The HTTP cases and the browser suite read the same tables in both editions |
| Engine-specific DDL (`unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, the redirects' binary collation on MySQL and MariaDB) | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do |
| Deterministic seed with the Rust edition's keys | `database/seeders` | A case names record keys, slugs and counts that hold in both editions |
| Laravel's slug rule | `models.Slug`, used by the seed and the post's hooks | `str.Slug` splits a word at an apostrophe or a dot, where `Str::slug` drops them (LG14) |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy that an earlier run left decrypts in the next |
| Discussions' rows keyed by their moment | `database/seeders/newsroom.go`, `audience.go` | The review and planning threads keep the Rust edition's ULIDs |

### The panel

| Feature | Place | Why it belongs there |
|---|---|---|
| A panel that every staff member enters | `admin/panel.go`, `policies.ViewPanel` | The magazine's whole staff work in it |
| Policies by `Role` | `policies` | A persona is a role, never an address |
| The tags: name and handle, searched and sorted by name | `admin/tags.go` | The cases' writes and lists act on the tags |
| The sections: name and slug, found by slug | `admin/categories.go` | The Rust edition's sections are found by slug |
| The posts: the headline and the SEO title, listed by key, headline, slug, stage and dates | `admin/posts.go` | The conflict case edits a post's headline |

### Not placed

What the Rust edition's panel has and the Go edition can't declare yet, each with the place it lands in and the task that brings it:

- **The title in the URL** (`/admin/{tenant}`, the tenant menu, membership): the panel's path, T70.1.
- **The login, logout and throttle pages, and the user's name with their role** ("An Pham (Author)"): the panel, T70.1.
- **Simple resources** (the tags' and the sections' modals) and **navigation without an item** (the tags): `admin/tags.go`, `admin/categories.go`, T70.1.
- **Version tokens** (the post's `lock_version` and its conflict flash): `admin/posts.go`, T70.1.
- **The posts' query scope** (writers reach their own posts) and **default sort** (stage, then the newest published): `admin/posts.go`, T70.1.
- **Relationship counts** (the tags' and the sections' posts) and **filters** (the posts' stage and published filters): `admin/tags.go`, `admin/categories.go`, `admin/posts.go`, T70.2.
- **Unique fields** (the tag's name and handle, the section's slug): `admin/tags.go`, `admin/categories.go`, T70.2.
- **The handle derived from the name, and its `alpha_num` rule**: `admin/tags.go`, T70.6.
- **The other fields of the post's form** (author, category, reviewer, content, cover, publishing): `admin/posts.go`, G2 and G3.
- **The comments, the staff, the venues, the meetups, the subscribers, the issues, the settings and the redirects resources**, with their policies: their waves of P70.
- **The seed's media files** (avatars, the logo, covers, venue photos, slides): the rows name their paths, and the files come with uploads, T70.13.
- **The AI tables and Bao Le's forgotten access token** (`halogen_oauth_*`, `halogen_access_tokens`): P54 and P55, after 1.0.
