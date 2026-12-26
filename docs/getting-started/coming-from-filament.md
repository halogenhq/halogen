---
title: Coming From Filament
description: Compare a Filament resource with its Halogen version, and see what works differently.
type: explanation
related:
  - getting-started/how-it-works
  - getting-started/quickstart
  - reference/filament-map
  - reference/method-names
  - users/policies
---

## Introduction

If you have built panels with [Filament](https://filamentphp.com), you already know most of Halogen. Both have panels, resources, forms, tables, infolists, actions and widgets, and they use many of the same names.

:::rust
They differ in what runs them. Filament runs on PHP and Livewire. Halogen runs on Laravel Rust and draws its pages in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.
:::

:::go
They differ in what runs them. Filament runs on PHP and Livewire. Halogen runs on Laravel Go and draws its pages in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.
:::

:::php
Both run in your Laravel application too. They use the same models, policies and users.

They differ in where a page is drawn. Filament draws it on the server, with Livewire and Blade. Halogen sends a description of the page as JSON, and draws it in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.

[Both panels can run in one application](#alternatives), so you may try Halogen beside the panel you have.
:::

## Comparing a resource

This is a customer list in Filament:

```php {title="app/Filament/Resources/Customers/CustomerResource.php"}
class CustomerResource extends Resource
{
    protected static ?string $model = Customer::class;

    protected static ?string $recordTitleAttribute = 'name';

    public static function form(Schema $schema): Schema
    {
        return $schema->components([
            TextInput::make('name')->required()->maxLength(255),
            TextInput::make('email')->email()->required()->unique(),
            TextInput::make('country')->required()->maxLength(100),
        ]);
    }

    public static function table(Table $table): Table
    {
        return $table->columns([
            TextColumn::make('name')
                ->description(fn (Customer $record) => $record->email)
                ->sortable()
                ->searchable(),
            TextColumn::make('orders_count')
                ->counts('orders')
                ->label('Orders')
                ->sortable(),
        ]);
    }
}
```

And this is the same list in Halogen:

::include[../../rust/examples/shop/docs/getting-started/src/index.rs#getting-started/index/1]{meta='title="src/admin/resources/customers.rs" preview="A list of three customers with their email under the name and how many orders each has placed."'}

::include[../../go/examples/shop/docs/getting-started/index/admin/customers.go#getting-started/index/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Introduction/CustomerResource.php#getting-started/index/1]{meta='title="app/Admin/CustomerResource.php"'}

Two things are different, and you meet both on every page you build.

### Fields come from your model

Filament finds a column by its name, as in `'email'`. In Halogen you pass :rust[the model's column, as in `Customer::email`]:go[a pointer to the model's field, as in `&c.Email`]:php[the model's column, as in `$customer->email`]. :rust[If you misspell it, the code doesn't compile.]:go[If you misspell it, the code doesn't compile.]:php[If you misspell it, PHPStan reports it. So do the resource's pages in local development, and the [test of your panel](how-it-works.md#when-the-application-starts).] If you use a field that doesn't suit the type of the column, you [find out early](how-it-works.md#type-safety) too.:go[ Always point to the model that Halogen passes to your function, here `c`. A pointer to any other value stops the application at boot.]

:::php
The methods aren't static, and each receives the columns of your model. A list goes straight into `Form::make` or `Table::make`.
:::

### The policy is part of the resource

In Filament, a model without a policy is open to everyone who can use the panel, unless you turn on strict authorization. In Halogen, :rust[a resource always names its [policy](../users/policies.md). A generated policy allows everything until you change it.]:go[a resource always names its [policy](../users/policies.md). A generated policy allows everything until you change it.]:php[a resource always needs a [policy](../users/policies.md), and a method that the policy doesn't have refuses. If the model has no policy, the generator writes one that refuses everyone until you change it.]

## Finding what you know

| In Filament | In Halogen |
|---|---|
| A panel provider | :rust[A function that returns a `Panel<User>`, added as a provider]:go[A function that returns a panel, listed in `Packages`]:php[A class that extends `Halogen\PanelProvider`] |
| `canAccessPanel()` on the user | :rust[The rule you pass to `Panel::new`]:go[The rule you pass to `halogen.NewPanel`]:php[The gate you pass to `accessFor`] |
| A resource class | :rust[An `impl halogen::ResourceHooks` with `#[halogen::resource]`]:go[A function that returns `panels.NewResource[models.Product]()`]:php[A class that extends `Halogen\Resource`] |
| `Select::make('category_id')->relationship('category', 'name')` | :rust[`Select::relationship(Product::category_id, Category::name)`]:go[`form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name)`]:php[`Select::relationship($product->category->name)`] |
| `Action::make('ship')` | :rust[A type that implements `Action`]:go[A type with `Definition`, `Authorize` and `Handle`, passed to `action.NewRecordAction`]:php[A class that extends `Halogen\Action\Action`] |
| `$get('featured')` in a closure | An [expression](../forms/conditional-fields.md), such as :rust[`field(Product::featured).is_true()`]:go[`form.Field(&p.Featured).IsTrue()`]:php[`field($product->featured)->isTrue()`] |
| `getEloquentQuery()` | :rust[`query`]:go[`Scope`, `QueryFunc`]:php[`query`] |
| A plugin class | A [plugin](../plugins/index.md), registered with :rust[`plugin`]:go[`Plugins`]:php[`plugins`] |

The [Filament Map](../reference/filament-map.md) has the full list, with the commands and the methods of each builder.

## Things that work differently

### Conditions

In Filament, most methods accept a closure. In Halogen, the end of a method's name tells you what it takes:

| You want to hide a field | Use |
|---|---|
| On one page, such as Edit | :rust[`hidden_on(Operation::Edit)`]:go[`HiddenOn(schema.OperationEdit)`]:php[`hiddenOn(Operation::Edit)`] |
| Depending on another field | :rust[`visible_when`, with an expression]:go[`VisibleWhen`, with an expression]:php[`visibleWhen`, with an expression] |
| Depending on the user | :rust[`visible_for`, with an ability]:go[`VisibleFor`, with an ability]:php[`visibleFor`, with an ability] |

An expression runs in the browser as well as on the server, so the field appears at once, without a request. [Method Names](../reference/method-names.md) explains the other endings.

:::php
A method such as `required` takes no argument. PHP ignores one that you pass, so a field with `required(false)` is still required. PHPStan reports the call. Leave the method out instead.
:::

:::warning
Only an ability protects a value. A field hidden in any other way is hidden from view, and its value is still sent to the browser.
:::

### Live updates

Filament sends a request when a `live()` field changes. In Halogen, showing, hiding and requiring a field needs no request. When you need the server, such as to look up a price, use :rust[`after_state_updated`]:go[`AfterStateUpdated`]:php[`afterStateUpdated`].

### Custom components

Filament's views are written in Blade. Halogen's are drawn in the browser, so a [component of your own](../customization/custom-components.md) is written in JavaScript or TypeScript.

### Deployment

:rust[The panel is compiled into your application's binary, with its frontend. There is nothing to publish or to cache when you deploy.]:go[The panel is compiled into your application's binary, with its frontend. There is nothing to publish or to cache when you deploy.]:php[Publish the panel's frontend with `php artisan vendor:publish --tag=halogen-assets --force`. Then run `php artisan optimize`, which caches the panels of Halogen and of Filament together.]

## Deciding whether to move [#alternatives]

:::rust
Halogen doesn't convert a Filament panel. You would write your models, policies and resources again in Rust. If your PHP application serves you well, that is a good reason to stay.
:::

:::go
Halogen doesn't convert a Filament panel. You would write your models, policies and resources again in Go. If your PHP application serves you well, that is a good reason to stay.
:::

:::php
Halogen doesn't convert a Filament panel. You would keep your models and policies, and write your resources again. If your Filament panel serves your team well, that is a good reason to stay.

You don't have to choose at once, because both panels can run in one application. Filament often has `/admin`, so give your Halogen panel another name:

```sh
php artisan halogen:install office --renderer='Halogen\{Renderer}\{Renderer}'
```

Your team then opens Filament at `/admin` and Halogen at `/office`, and you may move one resource at a time. This is what to expect with Filament 5:

- **Logging in.** Both panels use your `web` guard and one session unless you change it. A user logs in once and may open both, if each panel's rule lets them in. Logging out of one logs out of the other.
- **Middleware.** Each panel has a stack of its own. If you added a middleware to your Filament panel, add it to Halogen's `middleware` too.
- **Records.** Both read and write the same tables. Filament fills your model from the form, so it needs `$fillable` or `$guarded` on the model. Halogen doesn't.
- **Notifications.** Both keep their messages in Laravel's `notifications` table, and each bell shows only its own. On PostgreSQL, Filament needs the `data` column to be `json`, and Halogen works with that.
- **Excel files.** Filament 5 uses OpenSpout 4, and Halogen needs [OpenSpout 5](../resources/exporting.md) to read or write an `.xlsx` file. Your application can only have one of them, so use CSV in Halogen until Filament accepts OpenSpout 5.
:::

If you're considering it, build one resource first and choose one that your team uses every day. Check these before you decide:

- **Plugins.** List the Filament plugins you use, and look for each feature in these docs.
- **Your own views.** Each Blade component has to be written again.
- **Languages.** The panel comes in English and Vietnamese. You may add [another language](../panels/languages.md) yourself.
- **Roles.** Sign in as each role and open an address that the menu doesn't show. A record that the policy refuses answers `403`, and one that your query leaves out answers `404`. Try a bulk action on a mixed selection too, because each record is checked.

:::rust
You may also want to compare other admin panels for Rust, such as [laravel-rust-admin](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/), [navis](https://docs.rs/navis) and [larakit](https://docs.rs/larakit). Check which version of Laravel each one supports, and whether it uses your own models and policies.
:::

:::go
You may also want to compare other admin panels for Go, such as [GoAdmin](https://github.com/GoAdminGroup/go-admin/tree/master/adapter) and [QOR5 Admin](https://github.com/qor5/admin). Check whether each one uses your own sessions, models and policies.
:::
