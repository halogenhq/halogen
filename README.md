<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="art/halogen-dark.svg">
    <img alt="Halogen" height="64" src="art/halogen-light.svg">
  </picture>
</h1>

**Open-source admin panels for Laravel.**

Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them.

[Documentation](https://halogenhq.dev/docs) · [Demo](https://demo.halogenhq.dev) · [Plugins](https://halogenhq.dev/plugins) · [Discussions](https://github.com/halogenhq/halogen/discussions)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/orders-dark.webp">
  <img alt="The orders list of a Halogen panel, with status tabs, search, badges and two selected rows" src="art/orders-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/product-dark.webp">
  <img width="49%" alt="A product's edit form, with a rich text editor and a side column for its status and category" src="art/product-light.webp">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/dashboard-dark.webp">
  <img width="49%" alt="A dashboard with four stats, a chart of revenue per week and a chart of orders by status" src="art/dashboard-light.webp">
</picture>

## What you get

- **Lists** with search, filters, saved views, inline edits and bulk actions.
- **Forms** with more than 25 fields, from text and uploads to a rich editor and repeaters. The server checks every rule.
- **Dashboards** with stats, charts and tables.
- **Actions** that open a form, ask for confirmation, run on a queue and can be undone.
- **Users**: login, two-factor authentication, passkeys and tenants.
- **Imports and exports**, notifications, an activity log and a search across every resource.
- **AI**: an assistant in the panel, an MCP server and an HTTP API, all under the same policies.

## A resource

A resource describes one model: its form and its table.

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

The model's policy decides who can open the list and who can save. See a resource in [Rust](rust/halogen/README.md#a-resource) and [Go](go/README.md#a-resource).

## Install

| Laravel | Command | Guide |
|---|---|---|
| PHP | `composer require halogen/halogen` | [Installation](https://halogenhq.dev/php/docs/0.x/getting-started/installation) |
| Rust | `cargo add halogen halogen-react` | [Installation](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) |
| Go | `go get halogenhq.dev/halogen@latest` | [Installation](https://halogenhq.dev/go/docs/0.x/getting-started/installation) |

The guide takes you to your first login. The panel ships its own frontend, drawn with React, Vue or Svelte, so you don't need a build step.

## Help and contributing

Ask questions in [Discussions](https://github.com/halogenhq/halogen/discussions/categories/q-a), report bugs in [Issues](https://github.com/halogenhq/halogen/issues/new/choose), and read the [contributing guide](.github/CONTRIBUTING.md) before you open a pull request. Report vulnerabilities [privately](.github/SECURITY.md).

## Credits

Many of Halogen's names and ideas come from [Filament](https://filamentphp.com). Thank you to Dan Harrin and everyone who builds it.

## License

[MIT](LICENSE.md)
