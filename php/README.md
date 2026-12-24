# halogen/halogen

Open-source admin panels for Laravel.

This package is Halogen for Laravel PHP: the panel, the resource builders and the request handlers. It has no release yet, so Composer installs the `main` branch.

Pass a model's columns and relations into the builders. PHPStan checks each one with Larastan, and the panel checks them against your tables and policies before it opens. The package holds the React renderer's bundle, so the panel runs without Node.

## Install

Use PHP 8.4 or later and Laravel 13.47 or a later 13 release.

```sh
composer require halogen/halogen:dev-main
php artisan halogen:install --renderer='Halogen\React\React'
php artisan migrate
php artisan make:halogen-user
```

Open `/admin` and sign in. The installer's panel lets every user in, but only while you develop and test. Follow the [installation guide](https://halogenhq.dev/php/docs/main/getting-started/installation) to choose who gets in before you deploy.

## Example

`php artisan make:halogen-resource Product` writes a resource and its policy from your model. This one is from [PHP Shop](https://github.com/halogenhq/halogen/blob/main/php/examples/shop):

```php
/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
            TextColumn::make($product->price)->money('USD')->sortable(),
        ]);
    }
}
```

List it in the panel's `resources()`. The model's policy decides each page and each write, and what it leaves out is denied.

The [docs](https://halogenhq.dev/php/docs) cover the rest, from forms and tables to tenants, tests and deployment.

## License

[MIT](LICENSE.md).
