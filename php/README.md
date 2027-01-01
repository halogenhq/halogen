# halogen/halogen

**Open-source admin panels for Laravel.** This package is for Laravel PHP.

Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them. They are drawn by Inertia with React, Vue or Svelte, and there is nothing to build.

[Documentation](https://halogenhq.dev/php/docs) · [Demo](https://demo.halogenhq.dev) · [Plugins](https://halogenhq.dev/plugins)

## Install

```sh
composer require halogen/halogen
php artisan halogen:install --renderer=react
php artisan migrate
php artisan make:halogen-user
```

Then run `php artisan serve` and sign in at the address that the last command printed. The [installation guide](https://halogenhq.dev/php/docs/0.x/getting-started/installation) covers the `vue` and `svelte` renderers, and how to choose who gets in before you deploy.

## A resource

A resource describes one model: its form and its table. `php artisan make:halogen-resource Product` writes one from your model:

```php
/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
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

PHPStan checks every column's name through Larastan. The model's policy decides who can open the list and who can save, and what it leaves out is denied.

The [quickstart](https://halogenhq.dev/php/docs/0.x/getting-started/quickstart) builds a whole resource, with a test. Each field and column has a page under [Forms](https://halogenhq.dev/php/docs/0.x/forms) and [Tables](https://halogenhq.dev/php/docs/0.x/tables).

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](LICENSE.md)
