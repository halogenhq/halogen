# The Forge in Rust

[The Forge](https://demo.halogenhq.dev) is a software magazine and Halogen's reference application. This is the one on [Laravel Rust](https://laravel.com/rust), and the one that the public demo runs.

[`examples/forge`](../../../examples/forge/README.md) describes what every Forge shares: [the domain](../../../examples/forge/README.md#the-domain), [the seed](../../../examples/forge/README.md#the-seed), [the frontend](../../../examples/forge/README.md#building-the-frontend) and [the coverage map](../../../examples/forge/coverage-map.md), which leads from a feature to its code.

## Serving the app

You need a PostgreSQL database that the seed may empty. `.env` names it.

```sh
cd rust/examples/demo
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Open `http://localhost:8001/admin`. Use `localhost`, since passkeys refuse an IP address.

Log in as `test@example.com`, the admin, with the password `password` and the recovery code `forgeadmin-singlecode`. `author@example.com` needs no second factor, and also opens the writers' portal at `/write`. [Logins](../../../examples/forge/README.md#logins) lists every account.

Start with **Posts**, then the dashboard and the meetups' calendar.

### Options

- **Another database.** Pick its preset in `.env` and pass its feature to Cargo, as in `cargo run --no-default-features --features sqlite -- serve --port 8001`. `mysql` serves MariaDB too.
- **Another renderer.** Set `FORGE_RENDERER` to `vue` or `svelte`.
- **Queued work.** `cargo run -- queue:work --queue=default,mail,search,backups,media` runs the exports, imports, actions, mail, search index, backups and photo thumbnails.
- **Scheduled work.** `cargo run -- schedule:work` runs the health checks, the cleanup and the nightly backup, which goes to `storage/app/backups` and needs the engine's dump tool, such as `pg_dump` or `sqlite3`. Run `cargo run -- schedule-monitor:sync` once after you migrate, and again when the schedule changes, to fill the Schedule page.
- **Live updates.** Set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of the [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting#configuration), then run `cargo run -- reverb:start`. Without Reverb the lists poll.
- **The assistant.** It answers from a script. To ask a model, set `AI_PROVIDER` and the provider's variables.

### The public deployment

[demo.halogenhq.dev](https://demo.halogenhq.dev) runs the latest `main` and deploys once a day. [The Forge on Cloudflare Containers](deploy/cloudflare/README.md) describes it.

- `DEMO_LOGIN_EMAIL` and `DEMO_LOGIN_PASSWORD` fill in the shared login. That account's email, password and role can't change, and the panel asks for no second factor.
- `DEMO_RESET_COMMAND` adds **Reset the demo** to the user menu. It puts the data back to the seed, as each deployment does.

## Layout

| Path | What it holds |
|---|---|
| `src/models`, `src/policies` | The records with their enums and factories, and what each role may do |
| `src/admin/mod.rs` | The staff's panel |
| `src/admin/resources`, `relation_managers`, `actions`, `pages`, `widgets`, `dashboard.rs` | Its resources, their related tables, actions, pages and dashboards |
| `src/admin/components`, `blocks.rs` | The Rust half of the application's own field, column, entry and editor block |
| `src/admin/assistant.rs` | The assistant, its script and its provider |
| `src/admin/auth`, `profile.rs`, `navigation.rs` | The login page, the profile, and the sidebar's desks and clusters |
| `src/admin/redirects.rs`, `health.rs`, `backup.rs`, `operations.rs`, `permissions.rs`, `topics.rs`, `photos.rs` | The magazine's side of each plugin |
| `src/write` | The writers' portal and its sign-up |
| `src/stores` | Media, a record store over the articles' images |
| `src/routes`, `src/http`, `resources/views` | The website's own pages, its login page, the preview of a post and the mails |
| `src/jobs.rs`, `src/events.rs`, `src/invitations.rs`, `src/console` | The reindex of a saved post, the event of a reader's comment, a colleague's invitation, and the schedule |
| `plugins/redirects` | [The Redirects plugin](plugins/redirects/README.md), a crate with its own tests |
| `themes/forge` | [The house style](themes/forge/README.md) of both panels, a theme crate with its test |
| `database` | The migrations, and a seeder for each desk |
| `lang/vi.json`, `public` | Links into `examples/forge`: the Vietnamese words, the logos, the icons and the frontend's build |
| `tests` | A test crate for each area of the magazine, with the shared set-up in `tests/support`. `tests/keys` is a publisher whose records have UUID keys |
| `benches/panel` | The [benchmark](#running-the-benchmark) |
| `deploy/cloudflare` | The public deployment |

## Running the tests

Name a database that the tests may use. On a server, its user must be able to create a database for each test.

```sh
cd rust
DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo cargo test -p halogen-demo
DATABASE_URL=mysql://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
DATABASE_URL=mariadb://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
DATABASE_URL='sqlite:///tmp/halogen_demo.sqlite?mode=rwc' cargo test -p halogen-demo --no-default-features --features sqlite
```

- `--test posts` runs one area, and `--test conformance` the [shared HTTP cases](../../../conformance/http).
- `-p halogen-redirects` tests the plugin, and `-p halogen-forge-theme` the theme.
- Every page, flash and JSON answer is checked against the contract.
- The posts' full-text search tests skip MySQL and MariaDB, whose index sees only committed rows (U49).
- Before you inspect the batch of a queued export, run `app.job(queue.queued_export_plan::<R, _>())` from the queue fake.

A pull request runs the tests on PostgreSQL 19. The night, `.github/workflows/nightly.yml`, adds PostgreSQL 15, MySQL 8.4, MariaDB 10.11 and SQLite, and a release MySQL 9.7 and MariaDB 12.3 too.

To test in a browser, see [Running the browser scenarios](../../../examples/forge/README.md#running-the-browser-scenarios).

## Running the benchmark

`benches/panel` times the requests that the staff make most, at each number of rows in `BENCH_ROWS`. It reports latency, CPU time, queries, policy calls, response size, heap and query plans.

It empties the database, whose name must contain `bench`. On MySQL and MariaDB, the user needs the right to `SET GLOBAL`, for the slow query log.

```sh
cd rust
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 cargo bench -p halogen-demo --bench panel
```

`BENCH_OUT` names the report to write. `BENCH_BASELINE` names an earlier one, and the run lists where a case's queries, policy calls, response size, heap or median grew. Only a failed request fails the run. The head of `benches/panel/main.rs` lists every variable. The [Go](../../../go/examples/demo/README.md#running-the-benchmark) and [PHP](../../../php/examples/demo/README.md#running-the-benchmark) benchmarks use the same cases and rows.

On Linux, you can profile one case with perf and heaptrack. The first run writes the seed, and the later ones reuse it with the same `APP_KEY`.

```sh
export DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_CASES='posts: list'
export APP_KEY="base64:$(openssl rand -base64 32)" RUSTFLAGS='-C force-frame-pointers=yes'
cargo bench -p halogen-demo --bench panel
export BENCH_REUSE=1 BENCH_CASE_SECONDS=30 BENCH_SAMPLES=1000000

CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="perf record -e cpu-clock:u -F 499 --call-graph fp -o $PWD/posts.data --" \
    cargo bench -p halogen-demo --bench panel
perf report -i posts.data

CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="heaptrack --record-only -o $PWD/posts.heaptrack" \
    cargo bench -p halogen-demo --features system-allocator --bench panel
heaptrack_print -f posts.heaptrack.*
```

`benches/build-cost/measure.sh <checkout> <output directory>` measures the application's build on Linux: the LLVM lines, the time and memory of a check and of a build, and what one more resource adds. It needs `cargo-llvm-lines` and GNU `time`. Run it on two checkouts to compare them.

## License

[MIT](LICENSE.md), from Laravel's application skeleton.
