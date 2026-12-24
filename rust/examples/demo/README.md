# The Forge in Rust

[The Forge](https://demo.halogenhq.dev) is a software magazine and Halogen's reference application, with a panel for the staff at `/admin` and a portal for the writers at `/write`. This directory is the Rust Forge, on [Laravel Rust](https://laravel.com/rust), with the plugin, the theme and the tests that are Rust's. See `LICENSE.md` for the skeleton's MIT license.

[`examples/forge`](../../../examples/forge/README.md) holds what every Forge shares:

- [the domain](../../../examples/forge/README.md#the-domain), its roles and the publisher's two titles;
- [the logins](../../../examples/forge/README.md#logins), each with the password `password`;
- [the frontend](../../../examples/forge/README.md#building-the-frontend), which `public/build` links to;
- [the coverage map](../../../examples/forge/README.md#coverage-map), which says where the magazine uses each feature and why.

## Serving the app

Use PostgreSQL by default. For another engine, select its preset in `.env.example` and pass its feature to Cargo, as in `cargo run --no-default-features --features sqlite -- serve --port 8001`.

```sh
cd rust/examples/demo
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Open `http://localhost:8001/admin` or sign in as a writer at `/write`. Use `localhost` for passkeys because WebAuthn refuses an IP address.

- React draws the panels. `FORGE_RENDERER=vue` or `svelte` picks another renderer.
- Run `cargo run -- queue:work --queue=default,mail,search,backups,media` for exports, imports, actions, email, indexing, backups and photo thumbnails.
- Run `cargo run -- schedule-monitor:sync` after migrating and whenever the schedule changes. Run `cargo run -- schedule:work` for minute-by-minute health checks, hourly file cleanup and nightly backups. Install the engine's dump utility, such as `pg_dump` or `sqlite3`. Backups go to `storage/app/backups`.
- For live updates, configure `BROADCAST_CONNECTION=reverb` and `REVERB_*` as in the [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting#configuration), then run `cargo run -- reverb:start`. Without Reverb the lists poll.

### The public deployment

`.github/workflows/deploy.yml` deploys `main` daily to [demo.halogenhq.dev](https://demo.halogenhq.dev). The [Cloudflare deployment guide](deploy/cloudflare/README.md) describes the container and its checks.

`DEMO_LOGIN_EMAIL` and `DEMO_LOGIN_PASSWORD` fill in the shared login. The demo protects that account's email, password and role and skips second factors. `DEMO_RESET_COMMAND` adds **Reset the demo** to the user menu. A reset and each deployment restore the seed.

With a Groq key, the Worker sets `AI_PROVIDER=ollama` and forwards requests to Groq's `openai/gpt-oss-120b`. The key stays in the Worker. Without a provider, the assistant uses the same script as local runs and CI. The staff panel budgets 50,000 tokens per user per day.

## Layout

| Path | What it holds |
|---|---|
| `src/models`, `src/policies` | The records with their enums and factories, and what each role may do |
| `src/admin/mod.rs` | The staff's panel |
| `src/admin/resources`, `relation_managers`, `actions`, `pages`, `widgets`, `dashboard.rs` | Its resources, their related tables, the actions, the pages beside the resources, the dashboards and their figures |
| `src/admin/components`, `blocks.rs` | The Rust half of the application's own field, column, entry and editor block |
| `src/admin/auth`, `profile.rs`, `navigation.rs`, `redirects.rs`, `health.rs`, `backup.rs`, `operations.rs`, `permissions.rs` | The login page, the profile, the desks and the Website and Operations clusters, and the magazine's side of the Redirects, Health, Backup, Operations and Permissions plugins |
| `src/write` | The contributors' portal and its sign-up |
| `src/stores` | Media, a record store over the articles' images |
| `src/routes`, `src/http`, `resources/views` | The website's own pages, its login page, the preview of a post and the mails |
| `src/jobs.rs`, `src/events.rs`, `src/invitations.rs`, `src/console` | The reindex of a saved post, the event of a reader's comment, a colleague's invitation, and the schedule, whose tasks the Operations plugin's monitor follows |
| `plugins/redirects` | The Redirects plugin, a crate of its own with its tests |
| `themes/forge` | The house style of both panels, a theme crate with its test |
| `database` | The migrations, and a seeder for each desk |
| `lang/vi.json`, `public` | Links to the magazine's words in Vietnamese, its logos and icons, and the build of its components and theme |
| `tests` | A test crate for each area of the magazine, with their shared set-up in `tests/support`, and `tests/keys`, a publisher whose records have UUID keys |
| `benches/panel` | The [benchmark](#running-the-benchmark) |
| `deploy/cloudflare` | The public deployment |

## Running the tests

Reserve a database for the run. On a server the test user must be able to create a database for each test.

```sh
cd rust
DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo cargo test -p halogen-demo
DATABASE_URL=mysql://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
DATABASE_URL=mariadb://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
DATABASE_URL='sqlite:///tmp/halogen_demo.sqlite?mode=rwc' cargo test -p halogen-demo --no-default-features --features sqlite
```

Use `--test posts` for one area or `--test conformance` for the [shared HTTP cases](../../../conformance/http), including the resource walks and each role's view of Posts. Use `-p halogen-redirects` for the plugin or `-p halogen-forge-theme` for the theme.

The tests check pages, flash data and JSON responses against the contract. Posts skip full-text search tests on MySQL and MariaDB because those indexes see only committed rows (U49). For a queued export, run `app.job(queue.queued_export_plan::<R, _>())` from the queue fake before inspecting the batch.

The pull request runs on PostgreSQL 19. The night, `.github/workflows/nightly.yml`, adds PostgreSQL 15, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3, and SQLite.

[Running the browser scenarios](../../../examples/forge/README.md#running-the-browser-scenarios) drives this application in a browser.

## Running the benchmark

`benches/panel` measures staff requests at each size in `BENCH_ROWS`. It reports latency, CPU time, queries, policy calls, payload, heap and query plans. It empties the database, whose name must contain `bench`. MySQL and MariaDB need `SET GLOBAL` for the slow query log.

```sh
cd rust
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 cargo bench -p halogen-demo --bench panel
```

See `benches/panel/main.rs` for the variables. `BENCH_OUT` writes a report, and `BENCH_BASELINE` reads one to list where a case's queries, policy calls, sizes or median grew. Only a failed request fails the run. The [Go](../../../go/examples/demo/README.md#running-the-benchmark) and [PHP](../../../php/examples/demo/README.md#running-the-benchmark) benchmarks use the same cases and sizes.

On Linux, profile one case with perf and heaptrack from `rust/`. Reuse the seed and `APP_KEY` after the first run.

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
