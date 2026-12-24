# The Forge in PHP

The Forge is Halogen's reference application: a software magazine and its community. This directory is the PHP Forge, on [Laravel](https://laravel.com). It seeds the same records as the Rust Forge in [`rust/examples/demo`](../../../rust/examples/demo/README.md), whose README holds what every Forge shares:

- [the domain](../../../rust/examples/demo/README.md#the-domain), its roles and the publisher's two titles;
- [the logins](../../../rust/examples/demo/README.md#logins), each with the password `password`, and the second factors of the admin and the editor;
- [the coverage map](../../../rust/examples/demo/README.md#coverage-map), which says where the magazine uses each feature and why, with a column for each language.

[P78](../../../roadmap/phases/p78-php.md) builds the PHP implementation in waves, and The Forge serves what it has: the staff's panel at `/admin`, the contributors' portal at `/write`, and the magazine's website, with its home page, its posts and the house style. The coverage map leaves the PHP cell of a missing feature empty.

## Serving the app

Run the commands in `php/examples/demo`. The seed empties the database.

```sh
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan storage:link
php artisan migrate:fresh --seed
php artisan serve --port=8071
```

Open `http://localhost:8071/admin`. The package holds the renderer's bundle.

- `FORGE_RENDERER=vue` in `.env` draws the panels with Vue in place of React, and `svelte` with Svelte.
- `php artisan queue:work --queue=default,mail` runs the queued actions, the imports, the exports and the broadcasts.
- The assistant answers from its script. To ask a model, set `AI_PROVIDER` to a provider of [Laravel's AI SDK](https://laravel.com/docs/13.x/ai-sdk#configuration), such as `anthropic`, with its key.
- To draw the first page on the server, run `php artisan halogen:ssr`, set `INERTIA_SSR_ENABLED=true` and run `php artisan inertia:start-ssr`.
- For live updates, set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of the [broadcasting guide](https://laravel.com/docs/13.x/broadcasting#reverb), and run `php artisan reverb:start`. Without Reverb the lists poll.

## Layout

| Path | What it holds |
|---|---|
| `app/Providers` | The staff's panel, its gate and the names of the polymorphic types |
| `app/Admin` | The panel's resources and the desks that group them, with what the staff run (`Actions`), the Settings page and the records' own pages (`Pages`) in its cluster (`Clusters`), and the map's field, column and entry (`Components`) |
| `app/Admin/Items`, `app/Admin/Blocks` | The items of a meetup's lineup and of an issue, and the card that a post shows of a meetup, with its view in `resources/views/blocks` |
| `app/Admin/Assistant` | The assistant's script, which answers its questions without a provider's key, from `resources/assistant/script.json`, a copy of `conformance/assistant/script.json` |
| `plugins/redirects` | The Redirects plugin, a package of its own that Composer installs from its path |
| `themes/forge` | The house style that both panels lay over their stylesheet, a copy of the Rust Forge's |
| `routes/web.php`, `app/Http` | The website: its home page, a post with its readers' comments, a draft's preview, the house style, the login and the link that confirms a reader's address. Their views are in `resources/views` |
| `app/Events` | What the mailing and the website tell the panel's lists |
| `app/Models`, `app/Enums`, `app/Policies` | The records, and what each role may do |
| `lang/vi.json`, `resources/messages` | The magazine's own words in Vietnamese, and what it calls its columns and reworded messages. CI copies both from the Rust Forge |
| `public/build` | A link to the build of the components and the theme that every Forge shares, from `rust/examples/demo/resources` |
| `database/migrations`, `database/seeders` | The tables, a seeder for each desk, and the files that the records name, in `media` |
| `config` | The partners' feed, whose address is `PARTNER_FEED_URL`, the GitHub login's `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET`, whose callback is `/admin/auth/github/callback`, the assistant's `AI_PROVIDER`, the public demo's `DEMO_*`, and the posts whose links the Redirects plugin keeps |
| `tests` | The application's tests |
| `bench` | The [benchmark](#running-the-benchmark), with the servers' configuration |

## Running the tests

```sh
vendor/bin/pint --test
vendor/bin/phpstan analyse
vendor/bin/pest
```

The tests start each time from the seed, on SQLite in memory.

- `ConformanceTest` answers the shared cases of `conformance/http`. `known-missing.json` lists those that the PHP Forge doesn't answer yet, each with the task of P78 that brings what it asks for. A listed case that passes fails the run. `visits/icon-drawings` reads the icons that `npm run copies` writes to the package, as CI does before the tests.
- `RedirectsTest` holds what the plugin keeps, and who reaches it.
- `ActionsTest` and `DeskActionsTest` run the desks' actions, with the services that they call faked.
- `WebsiteTest` reads the website as a guest and as each role, and files a reader's comment.
- `ListsTest`, `RecordPagesTest` and `SubscribersTest` cover Top writers and the archive, a colleague's contact details, and the readers' double opt-in.
- `RealtimeTest` reads what each page follows, and what a write, a send and a published post broadcast.
- `ResourcesTest` holds the magazine's own rules, and `UploadsTest` those of its files. The seed's files are on fake disks, which every test shares.
- `OperabilityTest` runs `halogen:doctor` on the magazine, asks its readiness route, and checks what a reload of a page's shared props reads.

With `FORGE_OCTANE=1`, `ConformanceTest` answers the cases in one worker of Octane's, so that what a request leaves behind reaches the next. The night runs it.

## Running the browser scenarios

The suite of `conformance/browser` runs against the PHP Forge with `HALOGEN_LANGUAGE=php`. It takes `php` from `PATH`, seeds the database that `DATABASE_URL` names, and starts Reverb and PHP's own server with eight workers. Set up `.env` first, as [above](#serving-the-app), and use a database that the suite can empty.

```sh
npm ci
cd conformance/browser
npx playwright install chromium
export HALOGEN_LANGUAGE=php DATABASE_URL=postgres://postgres@127.0.0.1/halogen_e2e
npx playwright test --project='*-chromium'
npm run trace
```

`server-rendering.spec.ts` doesn't run, since the PHP implementation renders no page on the server. [The Rust Forge's README](../../../rust/examples/demo/README.md#running-the-browser-scenarios) has the ports and the other variables.

## Running the benchmark

The benchmark has the cases and the rows of [the Rust Forge's](../../../rust/examples/demo/README.md#running-the-benchmark), but for the query plans, the summaries and the search in the posts. It times each case under PHP-FPM and under Octane, with one worker each and Laravel's caches on, and reports its latency, CPU time, queries, policy calls and response size. It empties the database, whose name must contain `bench`.

```sh
DB_CONNECTION=pgsql DB_DATABASE=halogen_bench BENCH_ROWS=10000 bench/run.sh
```

It takes `php-fpm` and [`frankenphp`](https://frankenphp.dev) from `PATH`. Stop the tests first, since it caches the application's configuration in `bootstrap/cache` until it ends.
