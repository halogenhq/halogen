# The Forge in Go

[The Forge](https://demo.halogenhq.dev) is a software magazine and Halogen's reference application. This is the one on [Laravel Go](https://laravel.com/go), a module of its own that uses the Halogen of this repository.

[`examples/forge`](../../../examples/forge/README.md) describes what every Forge shares: [the domain](../../../examples/forge/README.md#the-domain), [the seed](../../../examples/forge/README.md#the-seed), [the frontend](../../../examples/forge/README.md#building-the-frontend) and [the coverage map](../../../examples/forge/coverage-map.md), which says where the magazine uses each feature.

## Serving the app

The seed empties the database that `DATABASE_URL` names. It can be SQLite, PostgreSQL, MySQL or MariaDB, set in the environment or in `.env`.

```sh
cd go/examples/demo
cp .env.example .env
laravel key:generate
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve --port=8001
```

Open `http://localhost:8001/admin`. Log in as `test@example.com`, the admin, with the password `password` and the recovery code `forgeadmin-singlecode`. `author@example.com` needs no second factor, and also opens the writers' portal at `/write`. [Logins](../../../examples/forge/README.md#logins) lists every account.

Start with **Posts**, then the dashboard and the meetups' calendar.

`APP_KEY` encrypts the second factors in the database. After you change the key, seed again.

### Options

- **Another renderer.** `FORGE_RENDERER=vue laravel serve`, or `svelte`. Set it in the environment: the application builds its panels before it reads `.env`.
- **Queued work.** `laravel queue:work --queue=default,mail,search,backups,media` runs the exports, imports, actions, mail, search index, backups and photo thumbnails. A thumbnail needs ImageMagick 7's `magick`.
- **Scheduled work.** `laravel schedule:work` runs the health checks each minute, the cleanup each hour and the backup each night, which goes to `storage/app/backups` and needs the engine's dump tool, such as `pg_dump` or `sqlite3`. Run `laravel schedule-monitor:sync` once after you migrate, and again when the schedule changes, to fill the Schedule page.
- **Fee statements.** An admin opens a writer's from the Staff list. Chromium prints them, or the browser that `LARAVEL_PDF_CHROME_BINARY` names.
- **Live updates.** Set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of the [broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#configuration), then run `laravel reverb:start`. Without Reverb the lists poll.
- **Log in with GitHub.** Set `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` to an OAuth app whose callback URL is `http://localhost:8001/admin/auth/github/callback`. It signs in a member of staff whose verified GitHub address is theirs.
- **The Headline notice plugin** reads the two variables that [its README](plugins/headline-notice/README.md#configuration) lists.
- **A check of the whole application.** `laravel halogen:doctor` reads the panels, their tables and their storage.

## Layout

| Path | What it holds |
|---|---|
| `bootstrap/app.go` | The application: its drivers, the panels, the plugins, the jobs and Halogen's commands |
| `admin` | The staff's panel: its resources, pages, actions and widgets |
| `write` | The writers' portal and its sign-up |
| `renderers` | What `FORGE_RENDERER` picks |
| `models`, `policies` | The records, and what each role may do |
| `features` | The feature flags that the editor-in-chief opens to the staff by steps |
| `stores` | Media, a record store over the articles' images |
| `routes`, `handlers`, `events` | The website: its home page, its login, the email verification, a post, its preview and its readers' comments |
| `services` | The application's own configuration, the address of the partners' feed |
| `database/migrations`, `database/seeders` | The tables and the seed, with its copy of `examples/forge/media` |
| `public` | Links to the logos, the icons and the frontend's build in `examples/forge` |
| `lang` | The magazine's own words in Vietnamese, CI's copy of `examples/forge/lang/vi.json` |
| `resources` | The views of the website and of the mails, and CI's copy of `examples/forge/lang/overrides` |
| `plugins/headline-notice` | [The Headline notice plugin](plugins/headline-notice/README.md), a package of the magazine's own with its embedded files |
| `themes/forge` | The house style of both panels, a copy of `examples/forge/theme/theme.css` |
| `tests` | The application's tests, a package for each area of the magazine |

## Running the tests

```sh
go vet ./...
DATABASE_URL='sqlite::memory:' go test ./...
```

With a server's `DATABASE_URL`, such as `postgres://postgres@127.0.0.1/halogen_demo`, each test gets a database of its own on that server.

- `tests/tests.go` starts the application on its seed. `tests.As(t, client, models.RoleEditor)` is a browser of the first member of a role, past the second factor, and `tests.Hire` adds a member.
- `tests/conformance` answers the [shared HTTP cases](../../../conformance/http), with the walks over every resource. A case listed in its `known-missing.json` that passes fails the run.
- `tests/posts`, `comments`, `events`, `audience`, `staff`, `panel` and `tenancy` follow the magazine's desks.
- `tests/plugins`, `tests/console`, `tests/comments/fields_test.go` and the domain, billing, prefix and pivot tests of `tests/tenancy` cover features that the magazine has no use for.

A pull request runs the tests on SQLite and PostgreSQL 19, and the night, `.github/workflows/nightly.yml`, on the other engines.

To test in a browser, see [Running the browser scenarios](../../../examples/forge/README.md#running-the-browser-scenarios).
