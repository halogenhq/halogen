# The Forge in PHP

[The Forge](https://demo.halogenhq.dev) is a software magazine and Halogen's reference application. This is the one on [Laravel](https://laravel.com), with the staff's panel at `/admin`, the writers' portal at `/write` and the magazine's website.

[`examples/forge`](../../../examples/forge/README.md) describes what every Forge shares: [the domain](../../../examples/forge/README.md#the-domain), [the seed](../../../examples/forge/README.md#the-seed), [the frontend](../../../examples/forge/README.md#building-the-frontend) and [the coverage map](../../../examples/forge/coverage-map.md), which says where the magazine uses each feature.

## Serving the app

The seed empties the database, which is SQLite unless `.env` names another.

```sh
cd php/examples/demo
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan storage:link
php artisan migrate:fresh --seed
php artisan serve --port=8071
```

Open `http://localhost:8071/admin`. Log in as `test@example.com`, the admin, with the password `password` and the recovery code `forgeadmin-singlecode`. `author@example.com` needs no second factor, and also opens the writers' portal at `/write`. [Logins](../../../examples/forge/README.md#logins) lists every account.

Start with **Posts**, then the dashboard and the meetups' calendar.

### Options

- **Another renderer.** Set `FORGE_RENDERER` to `vue` or `svelte` in `.env`.
- **Queued work.** `php artisan queue:work --queue=default,mail,search,backups,media` runs the queued actions, imports, exports, broadcasts, mail, search index, backups and photo thumbnails. A list shows the photo itself until its thumbnail is ready.
- **Scheduled work.** `php artisan schedule:work` runs the health checks each minute, the cleanup each hour and the backup each night, which goes to `storage/app/backups` and needs the engine's dump tool, such as `pg_dump` or `sqlite3`. Run `php artisan schedule-monitor:sync` once after you migrate, and again when the schedule changes, to fill the Schedule page.
- **Fee statements.** An admin opens a writer's from the Staff list. Chromium prints them, or the browser that `LARAVEL_PDF_CHROME_BINARY` names.
- **Live updates.** Set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of the [broadcasting guide](https://laravel.com/docs/13.x/broadcasting#reverb), then run `php artisan reverb:start`. Without Reverb the lists poll.
- **The assistant.** It answers from a script. To ask a model, set `AI_PROVIDER` to a provider of [Laravel's AI SDK](https://laravel.com/docs/13.x/ai-sdk#configuration), such as `anthropic`, with its key.
- **Server rendering.** Run `php artisan halogen:ssr`, set `INERTIA_SSR_ENABLED=true`, then run `php artisan inertia:start-ssr`.
- **Log in with GitHub.** Set `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` to an OAuth app whose callback is `/admin/auth/github/callback`.
- **The partners' feed.** `PARTNER_FEED_URL` is its address.

## Layout

| Path | What it holds |
|---|---|
| `app/Providers` | The two panels, the gate and the names of the polymorphic types |
| `app/Admin` | The staff's panel: its resources, and in their folders its actions, pages, clusters, filters, relation managers, widgets and dashboards |
| `app/Admin/Items`, `app/Admin/Blocks` | The items of a meetup's lineup and of an issue, and the card that a post shows of a meetup, with its view in `resources/views/blocks` |
| `app/Admin/PersonaRoles.php` | The roles that the Permissions plugin gives each member for their persona, and the editor-in-chief's |
| `app/Settings` | The publication's settings, a group of Spatie's laravel-settings |
| `app/Admin/Assistant` | The assistant's script. It reads `resources/assistant/script.json`, a copy of `conformance/assistant/script.json` |
| `app/Write` | The writers' portal and its sign-up |
| `app/Models`, `app/Enums`, `app/Policies` | The records, and what each role may do |
| `app/Stores` | Media, a record store over the articles' images |
| `app/Events` | What the mailing and the website tell the panel's lists, and what the syndication partners hear |
| `routes/web.php`, `app/Http`, `resources/views` | The website: its home page, a post with its readers' comments, a draft's preview, the house style, the login and the link that confirms a reader's address |
| `plugins/headline-notice` | [The Headline notice plugin](plugins/headline-notice/README.md), a package that Composer installs from its path |
| `themes/forge` | The house style of both panels, a copy of `examples/forge/theme/theme.css` |
| `lang/vi.json`, `public` | Links into `examples/forge`: the Vietnamese words, the logos, the icons and the frontend's build |
| `database/migrations`, `database/settings`, `database/seeders` | The tables, the settings' first values, and a seeder for each desk. The seed's files are in `examples/forge/media` |
| `config` | The settings of the services above, and of Spatie's backup, permission and media library packages |
| `tests` | The application's tests |
| `bench` | The [benchmark](#running-the-benchmark), with the servers' configuration |

## Running the tests

```sh
vendor/bin/pint --test
vendor/bin/phpstan analyse
vendor/bin/pest --parallel
```

Each test starts from the seed, on SQLite in memory. `--parallel` starts a process for each core, with a database and disks of its own.

- `ConformanceTest` answers the [shared HTTP cases](../../../conformance/http). A case listed in `known-missing.json` that passes fails the run. `visits/icon-drawings` reads the icons that `npm run copies` writes to the package.
- With `FORGE_OCTANE=1`, `ConformanceTest` answers the cases in one Octane worker, so whatever a request leaves behind reaches the next. The night runs it.
- `HostTest`, `RolesTest`, `WebhooksTest`, `FeatureFlagsTest`, `TopicsTest`, `MeetupPhotosTest` and `RoomReturnTest` cover what The Forge takes from [the official plugins](../../../plugins), which Composer installs from their paths.
- `UploadsTest` covers the magazine's files. Every test shares the seed's files, on fake disks.
- `ActionsTest` and `DeskActionsTest` run the desks' actions, with the services that they call faked.
- `OperabilityTest` runs `halogen:doctor` on the magazine and asks its readiness route.

The other tests are named for what they cover, such as `WebsiteTest`, `RealtimeTest` and `RedirectsTest`.

## Running the browser scenarios

Set up `.env` as [above](#serving-the-app), start Docker, and name a database that the suite can empty. The suite takes `php` from your `PATH`, and starts Reverb and PHP's own server with eight workers.

```sh
npm ci
cd conformance/browser
npx playwright install chromium
export HALOGEN_LANGUAGE=php DATABASE_URL=postgres://postgres@127.0.0.1/halogen_e2e
npx playwright test --project='*-chromium'
npm run trace
```

[The shared README](../../../examples/forge/README.md#running-the-browser-scenarios) has the ports and the other variables.

## Running the benchmark

The benchmark times the requests that the staff make most, with the cases and the rows of [the Rust Forge's](../../../rust/examples/demo/README.md#running-the-benchmark), except the query plans, the summaries and the search in the posts. It runs each case under PHP-FPM and under Octane, with one worker each and Laravel's caches on. It reports latency, CPU time, queries, policy calls and response size.

It empties the database, whose name must contain `bench`.

```sh
DB_CONNECTION=pgsql DB_DATABASE=halogen_bench BENCH_ROWS=10000 bench/run.sh
```

It needs `php-fpm` and [`frankenphp`](https://frankenphp.dev) in your `PATH`. Stop the tests first: until it ends, it keeps the application's configuration cached in `bootstrap/cache`.
