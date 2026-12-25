# halogen/settings

Settings pages for a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-settings](https://github.com/spatie/laravel-settings). You keep your settings classes, and a page edits one of them.

laravel-settings already gives your application the typed classes, their migrations, repositories, casts, encryption, locks and cache. This package adds the page, and settings of each tenant.

## Installation

Install the package, and publish laravel-settings' migration if your application hasn't yet:

```shell
composer require halogen/settings
php artisan vendor:publish --provider="Spatie\LaravelSettings\LaravelSettingsServiceProvider" --tag="migrations"
php artisan migrate
```

## Add a page

Let your settings class implement Halogen's `Input`, so that a form can name its properties:

```php
use Halogen\Action\Input;
use Spatie\LaravelSettings\Attributes\ShouldBeEncrypted;
use Spatie\LaravelSettings\Settings;

final class PaymentSettings extends Settings implements Input
{
    public string $provider = 'stripe';

    #[ShouldBeEncrypted]
    public ?string $api_key = null;

    public static function group(): string
    {
        return 'payments';
    }
}
```

Then write the page, and add it to the panel with `pages([PaymentsPage::class])`:

```php
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Settings\SettingsPage;

/** @extends SettingsPage<PaymentSettings> */
final class PaymentsPage extends SettingsPage
{
    protected string $data = PaymentSettings::class;

    public function ability(): string
    {
        return 'viewPayments';
    }

    public function submitAbility(): string
    {
        return 'managePayments';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            TextInput::make($settings->provider)->required(),
            TextInput::make($settings->api_key)->password(),
        ]);
    }
}
```

Define both abilities in your gate. A user with the first alone reads the form and can't save it. The page is a Halogen `FormPage`, so it takes header actions, widgets and a place in the sidebar like any other.

A page takes the names and types of its fields from the class's public properties. A text field whose property may be null saves an empty string, unless you add `nullable()`.

## Secrets

A property that laravel-settings encrypts never reaches the browser. Its field needs `password()`, and a page that would show it in another field or an entry fails with an error that names the property. A blank field keeps the stored secret, and the activity log records that it changed, without its value.

The page's data isn't in the panel's API or in the tools that AI clients call.

## What a save does

- The page reads the repository, never the cache.
- Two people who save at once don't overwrite each other: the second one's form shows what the first saved and asks which value to keep. In the database repository, the save locks the group's rows to compare them. The Redis repository has no such lock, so two saves in the same instant may both pass.
- It fires laravel-settings' events, and its cache gets the saved values. If the save rolls back, the cache gets the stored ones again. Keep the settings on the database connection that your application uses by default, whose transaction the save runs in.
- A property that [you locked](https://github.com/spatie/laravel-settings#locking-properties) refuses a change with an error on its field.
- A property with a default that no settings migration added is added by the page's first save. Your own code's `save()` still needs the migration.

## Settings of each tenant

On a panel with tenants, a settings class belongs to the whole application, so give its page an ability that only your own staff have. To give each tenant settings of its own, use `PerTenant` and name the group in `name()` instead of `group()`:

```php
use Halogen\Settings\PerTenant;

final class StoreSettings extends Settings implements Input
{
    use PerTenant;

    public string $theme = 'light';

    protected static function name(): string
    {
        return 'store';
    }
}
```

Give every property a default, since a tenant starts from those. The tenant's group is `store-` and its key.

Your code reads the settings of the request's tenant from the container. Elsewhere, such as in a command, run it for a tenant:

```php
use Halogen\Tenancy\CurrentTenant;

$theme = app(CurrentTenant::class)->run('admin', $store, fn () => app(StoreSettings::class)->theme);
```

Outside a tenant, reading or saving them is an error, and so is saving under one tenant what you read under another. `settings:clear-cache` doesn't reach the tenants' entries, so set a `ttl` in `config/settings.php` if you cache.

## Languages

The package's one text, the error of a locked setting, is in English and Vietnamese. To change it, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys).

## Compatibility

| halogen/halogen | halogen/settings |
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
DB_CONNECTION=pgsql DB_DATABASE=settings vendor/bin/phpunit
```

The tests run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
