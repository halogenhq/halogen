# The Forge in Go

The Forge is Halogen's reference application: a software magazine and its community, with a panel for the staff at `/admin` and a portal for the writers at `/write`. This directory is the Go Forge, on [Laravel Go](https://laravel.com/go). It seeds the same records as the Rust Forge in [`rust/examples/demo`](../../../rust/examples/demo/README.md), whose README holds what both Forges share:

- [the domain](../../../rust/examples/demo/README.md#the-domain), its roles and the publisher's two titles;
- [the logins](../../../rust/examples/demo/README.md#logins), each with the password `password`;
- [the coverage map](../../../rust/examples/demo/README.md#coverage-map), which says where the magazine uses each feature and why, with a column for each language. A task in its Go column is the one that brings the row here.

The application is a module of its own (`replace halogenhq.dev/halogen => ../..`), and so is its Redirects plugin, in `plugins/redirects`.

## Serving the app

Run the commands in `go/examples/demo`, with a database that the seed may empty. `DATABASE_URL` takes SQLite, PostgreSQL, MySQL or MariaDB, from the environment or from `.env`.

```sh
cp .env.example .env
laravel key:generate
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve --port=8001
```

Open `http://localhost:8001/admin`. Admins and editors need a code as well as the password: their authenticator secrets are in `database/seeders/staff.go`, as setup keys for an authenticator app. `APP_KEY` encrypts them in the database, so a new key needs a new seed.

- `FORGE_RENDERER=vue laravel serve` draws the panels with Vue in place of React. The environment sets it, not `.env`, which the application loads after its panels are built.
- Run `laravel queue:work --queue=default,mail,search,backups,media` beside the server for queued exports, imports, actions, mail, the search index, backups and the meetups' photos' thumbnails, and `laravel schedule:work` for the health checks each minute, the hourly sweep of stale files and the nightly backup. `laravel schedule-monitor:sync` gives the Schedule page the schedule's tasks, once after migrating and again when the schedule changes. The backups go to `storage/app/backups`. Dumping the database takes the engine's tool, such as `pg_dump` or `sqlite3`, and a photo's thumbnail takes ImageMagick 7's `magick`.
- To tell the other open panels about each write, set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of the [broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#configuration), and run `laravel reverb:start`. Without Reverb the lists poll.
- "Log in with GitHub" shows once `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` name an OAuth app whose callback URL is `http://localhost:8001/admin/auth/github/callback`. It signs in staff whose verified GitHub address is theirs.
- The Redirects plugin reads `REDIRECTS_POST_PATH`, the path that the website serves posts under, and `REDIRECTS_SEARCH_CONSOLE_PROPERTY`.
- `laravel halogen:doctor` checks the panels, their tables and their storage.

`public/build` is a link to the Rust Forge's theme and asset module. [Building the theme](../../../rust/examples/demo/README.md#building-the-theme) says what builds them.

## Layout

| Path | What it holds |
|---|---|
| `bootstrap/app.go` | The application: its drivers, the panels, the plugin, the jobs and Halogen's commands |
| `admin` | The staff's panel: its resources, pages, actions and widgets |
| `write` | The contributors' portal and its sign-up |
| `models`, `policies` | The records, and what each role may do |
| `stores` | Media, a record store over the articles' images |
| `routes`, `handlers`, `events` | The website's home page, its login page, the email verification, a post's preview, a public post, the readers' comments and the 404 at any other address |
| `services` | The application's own configuration, the address of the partners' feed |
| `database/migrations`, `database/seeders` | The tables and the seed |
| `lang` | The magazine's own words in Vietnamese, a copy of the Rust Forge's |
| `resources` | The views of the website's pages and of the mails, and the magazine's wording of Halogen's messages, a copy of the Rust Forge's |
| `plugins/redirects` | The Redirects plugin with its migration, its embedded files and its tests |
| `themes/forge` | The house style of both panels, a theme with the Rust Forge's stylesheet |
| `tests` | The application's tests, a package for each area of the magazine |
| `bench` | The [benchmark](#running-the-benchmark) |

## Running the tests

```sh
go vet ./...
DATABASE_URL='sqlite::memory:' go test ./...
(cd plugins/redirects && go test ./...)
```

With another `DATABASE_URL`, such as `postgres://postgres@127.0.0.1/halogen_demo`, the tests run on that server, each in a database of its own.

- `tests/tests.go` starts the application on its seed. `tests.As(t, client, models.RoleEditor)` is a browser of the first seeded member of a role, past the second factor, and `tests.Hire` adds a member.
- `tests/conformance` answers the shared cases of `conformance/http`, the walks over every resource among them. `known-missing.json` lists the ones that the Go Forge doesn't answer yet, and a listed case that passes fails the run.
- `tests/posts`, `comments`, `events`, `audience`, `staff`, `panel` and `tenancy` follow the magazine's desks.
- `tests/plugins`, `tests/console`, `tests/comments/fields_test.go` and the domain, billing, prefix and pivot tests of `tests/tenancy` hold fixtures for what the magazine has [no use for](../../../rust/examples/demo/README.md#not-placed).

A pull request runs them on SQLite and on PostgreSQL 19, and the nightly round (`.github/workflows/full.yml`) on the other engines. `HALOGEN_LANGUAGE=go` runs [the browser scenarios](../../../rust/examples/demo/README.md#running-the-browser-scenarios) against this application, which `go build` makes.

## Running the benchmark

The benchmark has the cases and the rows of [the Rust Forge's](../../../rust/examples/demo/README.md#running-the-benchmark). It grows the subscribers, the posts and the comments to each size of `BENCH_ROWS`, 10,000 by default, then times the requests that the staff make most. It reports each one's latency, queries, response size and allocations, and the plans of its queries on PostgreSQL and SQLite. It empties the database, whose name must contain `bench`.

```sh
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    go test -tags bench ./bench -run '^$' -bench . -benchtime 10s -timeout 0
```

The head of `bench/bench_test.go` lists its variables. To profile one case on the rows that a run left, name it and let `go test` write the profile:

```sh
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_REUSE=1 \
    go test -tags bench ./bench -run '^$' -bench '/^10000 rows$/^posts: list$' -benchtime 30s -cpuprofile cpu.pprof
go tool pprof -top cpu.pprof
```

`-memprofile mem.pprof -memprofilerate 1` records every allocation instead, which `go tool pprof -top -sample_index alloc_objects mem.pprof` counts by function.

The `bench` workflow runs it each week on PostgreSQL, and its summary lists where a case's queries, policy calls, response size or median grew since the previous report. Only a failed request fails it.
