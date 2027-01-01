# Halogen for Laravel PHP

What is particular to the PHP implementation. The [root guide](../AGENTS.md) holds everything that the languages share and applies here too. Run Composer in this directory, the package `halogen/halogen`. A release publishes it to Packagist.

## Layout

| Path | Contents |
|---|---|
| `src` | The package, a directory for each area. The [layout](../.agents/skills/writing-halogen-php-packages/references/layout.md) says what each holds |
| `stubs`, `resources` | The generators' stubs, and the views, the contract, the codes and the development server's data that the package ships |
| `react`, `vue`, `svelte` | A namespace for each renderer, such as `Halogen\React`, and its test. Nothing else in the package names a UI framework, but for the installer |
| `dist`, `mcp`, `ssr` and `stubs` of each renderer, `resources/lang`, `resources/icon-nodes.json`, `docs` | CI's copies. Pull requests leave them out |
| `examples/demo` | The Forge in PHP, an application of its own with its `composer.lock`, on the package in this directory. It reads what every Forge shares from [`examples/forge`](../examples/forge/README.md). Its `tests` run `conformance/http` and `conformance/dev-mcp/cases.json` |
| `examples/shop` | Shop in PHP, another application, with the docs' samples in `docs/`. Its `tests` run `smoke/` and `samples/` of `conformance/http` and compare each sample with its scene |
| `tests` | Pest, under Testbench |

## Commands

| Area | Command |
|---|---|
| Install | `composer install` |
| Format and lints | `vendor/bin/pint --test`, `vendor/bin/phpstan analyse`, `composer validate --strict` and `composer audit`. `vendor/bin/phpstan analyse --configuration=tests/Fixtures/Faults/phpstan.neon` finds each fault of the fixtures by the error that its line names in `@phpstan-ignore` |
| Tests | `vendor/bin/pest` with a file's path. The whole suite runs in several processes, each with its own database: `vendor/bin/testbench package:test --parallel` in the package, `vendor/bin/pest --parallel` in The Forge, `php artisan test --parallel` in Shop. A process loads its own files alone, so a function that two of them call goes in the package's `tests/Helpers` or an application's `tests/Pest.php` |
| The Forge and Shop | The same Pint, PHPStan and Pest in `examples/demo` and `examples/shop`, each after its own `composer install` |
| The official plugins | In `../plugins`, as the [root guide](../AGENTS.md#the-official-plugins) says |
| After a change to the contract's icons | `composer icons` |

`tests/Http`, `react/tests`, `vue/tests` and `svelte/tests` read CI's copies. Write them with `npm run copies` at the root, and run `npm run copies:restore` before a commit.

Before a push, run Pint, PHPStan and the tests of what you changed.

A pull request runs them on PostgreSQL and PHP 8.4, with the versions of `composer.lock`. The night runs them on the other engines, SQLite among them, on the oldest versions that `composer.json` allows, and on the latest with PHP 8.6.

## Rules

- **Never use what `laravel/framework`, PHPStan or Larastan marks `@internal`,** and never reach private state through reflection or `Closure::bind`. All of Larastan is internal.
- **Mark a method `@internal` where the one that it overrides is.** CI's check of breaking changes and an editor read each method's own mark. `tests/InternalMethodsTest.php` finds one without it.
- **Pin Laravel's floor in `composer.lock`.** Raise it, `composer.json`, and The Forge's and Shop's two together. PHPStan, Larastan and Pint are exact in `composer.json`, since a release of each changes what it reports.
- **Take a release once it's a week old,** unless the older ones have an advisory.
- **Keep the panel's routes on Halogen's middleware group.** Never add the host's `web` group.
- **Hold no request's state** in a singleton or a static property, since Octane keeps both for the next request. Take the `Request` as a parameter of the controller's method, and never in a constructor.
- **Build what the request asks for.** A page's prop is a closure, or stands behind `Reload::asks()` where its value decides whether it's there. A reload of the bell draws no form. The boot and `PanelRoutes` build none either.
- **Ask the gate through `Answers`,** which keeps an answer for a request that reads and asks again in a write, a job and a command.
- **Read a file of the package through `JsonFiles`,** which `halogen:cache` compiles.

## Names

| A setter takes | Name |
|---|---|
| A fixed value, or nothing for a flag | `x($value)`, `x()` |
| Nothing, to turn off a default | `withoutX()` |
| An `Operation` | `xOn` |
| An expression, evaluated in the browser and on the server | `xWhen` |
| A closure, run on the server | `xUsing` |
| A policy's ability | `xFor` |
| A container's size | `xFrom` |

- Construct with `make()` or a named constructor such as `Select::relationship`.
- Name a callback `onX`, `beforeX` or `afterX`.
- A parameter's name is API, since a host may pass it by name.

## Code style

- Follow Pint's Laravel preset, with `declare(strict_types=1)` in every file but a migration.
- Keep PHPStan at its highest level in the package, and at level 8 in The Forge, Shop and the plugins, with no baseline.
- Write a doc block only for a type that PHP can't express.
- **Write `@extends \Halogen\Resource<Post>`** in full. Pint turns `Resource<Post>` into `resource<Post>`.

## Skills

Load `writing-halogen-php-packages` before you change `src`. It names the class that each read, write, file and action must go through, and those rules guard access and tenants. Laravel PHP's skeleton ships no skills, so read the framework's docs for the version in `composer.lock`.
