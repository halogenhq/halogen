# The Forge in PHP

The Forge is Halogen's reference application: a software magazine and its community. This directory is the PHP Forge, on [Laravel](https://laravel.com). It seeds the same records as the Rust Forge in [`rust/examples/demo`](../../../rust/examples/demo/README.md), whose README holds what every Forge shares:

- [the domain](../../../rust/examples/demo/README.md#the-domain), its roles and the publisher's two titles;
- [the logins](../../../rust/examples/demo/README.md#logins), each with the password `password`. The PHP panel asks for no second factor;
- [the coverage map](../../../rust/examples/demo/README.md#coverage-map), which says where the magazine uses each feature and why, with a column for each language.

[P78](../../../roadmap/phases/p78-php.md) builds the PHP implementation in waves, and The Forge serves what it has: the staff's panel at `/admin`, with the lists, the forms, the View pages, the actions and the policies of nine resources, the website's settings, and the pages of the Redirects plugin.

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

## Layout

| Path | What it holds |
|---|---|
| `app/Providers` | The staff's panel, its gate and the names of the polymorphic types |
| `app/Admin` | The panel's resources and the desks that group them, with what the staff run (`Actions`), the Settings page (`Pages`) in its cluster (`Clusters`), and the map's field, column and entry (`Components`) |
| `app/Admin/Items`, `app/Admin/Blocks` | The items of a meetup's lineup and of an issue, and the card that a post shows of a meetup, with its view in `resources/views/blocks` |
| `plugins/redirects` | The Redirects plugin, a package of its own that Composer installs from its path |
| `themes/forge` | The house style that both panels lay over their stylesheet, a copy of the Rust Forge's |
| `routes/web.php`, `app/Http` | The website's preview of a post, with its view in `resources/views/posts` |
| `app/Models`, `app/Enums`, `app/Policies` | The records, and what each role may do |
| `lang/vi.json`, `resources/messages` | The magazine's own words in Vietnamese, and what it calls its columns and reworded messages. CI copies both from the Rust Forge |
| `public/build` | A link to the build of the components and the theme that every Forge shares, from `rust/examples/demo/resources` |
| `database/migrations`, `database/seeders` | The tables, a seeder for each desk, and the files that the records name, in `media` |
| `config` | The partners' feed, whose address is `PARTNER_FEED_URL`, and the posts whose links the Redirects plugin keeps |
| `tests` | The application's tests |

## Running the tests

```sh
vendor/bin/pint --test
vendor/bin/phpstan analyse
vendor/bin/pest
```

The tests start each time from the seed, on SQLite in memory.

- `ConformanceTest` answers the shared cases of `conformance/http`. `known-missing.json` lists those that the PHP Forge doesn't answer yet, each with the task of P78 that brings what it asks for. A listed case that passes fails the run. `visits/icon-drawings` reads the icons that `npm run copies` writes to the package, as CI does before the tests.
- `RedirectsTest` holds what the plugin keeps, and who reaches it.
- `ActionsTest` runs the desks' actions, with the services that they call faked.
- `ResourcesTest` holds the magazine's own rules, and `UploadsTest` those of its files. The seed's files are on fake disks, which every test shares.
