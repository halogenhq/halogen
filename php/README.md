# halogen/translatable

A [Halogen](https://github.com/halogenhq/halogen) panel's translatable fields, columns and entries over Spatie's [laravel-translatable](https://spatie.be/docs/laravel-translatable). The package is one class, which reads and writes a record's translations through the model itself.

laravel-translatable already gives your models the JSON columns, the mutators and accessors, the fallbacks and `TranslationHasBeenSetEvent`. Halogen draws the languages in a form, a list and an export. This package joins the two.

## Installation

```shell
composer require halogen/translatable
```

Make the model translatable as Spatie's [installation](https://spatie.be/docs/laravel-translatable/v6/installation-setup) says: a `json` column for each translatable attribute, the `HasTranslations` trait, and the attributes' names.

Then name the panel's languages and the driver in its provider:

```php
use Halogen\Translatable\TranslatableDriver;

return Panel::make('admin')
    ->contentLocale('en', 'English')
    ->contentLocale('vi', 'Tiếng Việt')
    ->translationDriver(TranslatableDriver::class);
```

Call `translatable()` on the fields, columns and entries of those attributes, as Halogen's [guide](https://halogenhq.dev/php/docs/0.x/forms/translatable-fields) shows. The panel's test fails if one of them isn't translatable in its model.

A language is a tag such as `pt-BR`, and it is the key in the column too. If your columns hold `pt_BR`, rename those keys first.

## What a save does

Halogen hands the driver the languages that changed, and the driver sets each with `setTranslation()`, or removes a blank one with `forgetTranslation()`:

- Your mutator runs, and laravel-translatable dispatches `TranslationHasBeenSetEvent`.
- An unchanged language isn't set again.
- A language that the panel doesn't list keeps its value.
- laravel-translatable removes a language by setting the others again, so your mutator and their events run for them too.

Your model's `creating` and `updating` events see the translations.

## What each page shows

| Page | Text |
|---|---|
| List, View page | What `getTranslation()` returns, through your accessor and the fallback |
| Edit form, export, API | What the column stores in each language |

The edit form skips your accessor, since a save would write the accessor's text back.

A list and the View page fall back as laravel-translatable does: to the model's `getFallbackLocale()`, else the locale that `Translatable::fallback()` sets, else `app.fallback_locale`, then with `fallbackAny` to the first language that the record has. They name the language that the text came from. A model whose `$useFallbackLocale` is `false` shows no fallback.

A search looks in the shown language and in the fallback of the package or the application. It reads no record, so it can't know a model's own.

The driver reads and writes text. Leave `translatable()` off an attribute whose translations are arrays.

## Compatibility

| halogen/halogen | halogen/translatable |
|---|---|
| dev-main | dev-main |

## Development

The repository's root holds `composer.json`, which installs into `php/vendor`. No release of Halogen has what the package needs yet, so it reads a checkout of [Halogen's repository](https://github.com/halogenhq/halogen) in `.halogen`, at the commit that the `php` workflow names.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=translatable vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
