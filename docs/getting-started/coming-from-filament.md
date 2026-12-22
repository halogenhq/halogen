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

What differs is what sits underneath. Filament runs on PHP and Livewire. Halogen runs on Laravel :rust[Rust]:go[Go], and its pages are a single-page application drawn in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.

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

The shape is the same. Two things are different, and both come up on every page you build.

### Fields come from your model

Filament finds a column by its name, as in `'email'`. In Halogen you pass :rust[the model's column, as in `Customer::email`]:go[a pointer to the model's field, as in `&c.Email`]. If you misspell it, the code doesn't compile. If you use a field that doesn't suit the type of the column, you [find out early](how-it-works.md#type-safety) too.:go[ Always point to the model that Halogen passes to your function, here `c`. A pointer to any other value stops the application at boot.]

### The policy is part of the resource

In Filament, a model without a policy is open to everyone who can use the panel, unless you turn on strict authorization. In Halogen, a resource always names its [policy](../users/policies.md). A generated policy allows everything until you change it.

## Finding what you know

| In Filament | In Halogen |
|---|---|
| A panel provider | :rust[A function that returns a `Panel<User>`, added as a provider]:go[A function that returns a panel, listed in `Packages`] |
| `canAccessPanel()` on the user | The rule you pass to :rust[`Panel::new`]:go[`halogen.NewPanel`] |
| A resource class | :rust[An `impl halogen::ResourceHooks` with `#[halogen::resource]`]:go[A function that returns `panels.NewResource[models.Product]()`] |
| `Select::make('category_id')->relationship('category', 'name')` | :rust[`Select::relationship(Product::category_id, Category::name)`]:go[`form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name")`] |
| `Action::make('ship')` | :rust[A type that implements `Action<OrderResource>`]:go[A type with `Definition`, `Authorize` and `Handle`, passed to `action.NewRecordAction`] |
| `$get('featured')` in a closure | An [expression](../forms/conditional-fields.md), such as :rust[`field(Product::featured).is_true()`]:go[`form.Field(&p.Featured).IsTrue()`] |
| `getEloquentQuery()` | :rust[`query`]:go[`QueryFunc`] |
| A plugin class | A [plugin](../plugins/index.md), registered with :rust[`plugin`]:go[`Plugins`] |

The [Filament Map](../reference/filament-map.md) has the full list, with the commands and the methods of each builder.

## Things that work differently

### Conditions

In Filament, most methods accept a closure. In Halogen, the end of a method's name tells you what it takes:

| You want to hide a field | Use |
|---|---|
| On one page, such as Edit | :rust[`hidden_on(Operation::Edit)`]:go[`HiddenOn(schema.OperationEdit)`] |
| Depending on another field | :rust[`visible_when`, with an expression]:go[`VisibleWhen`, with an expression] |
| Depending on the user | :rust[`visible_for`, with an ability]:go[`VisibleFor`, with an ability] |

An expression runs in the browser as well as on the server, so the field appears at once, without a request. [Method Names](../reference/method-names.md) explains the other endings.

:::warning
Only an ability protects a value. A field hidden in any other way is hidden from view, and its value is still sent to the browser.
:::

### Live updates

Filament sends a request when a `live()` field changes. In Halogen, showing, hiding and requiring a field needs no request. When you need the server, such as to look up a price, use :rust[`after_state_updated`]:go[`AfterStateUpdated`].

### Custom components

Filament's views are written in Blade. Halogen's are drawn in the browser, so a [component of your own](../customization/custom-components.md) is written in JavaScript or TypeScript.

### Deployment

The panel is compiled into your application's binary, with its frontend. There is nothing to publish or to cache when you deploy.

## Deciding whether to move [#alternatives]

Halogen doesn't convert a Filament panel. You would write your models, policies and resources again in :rust[Rust]:go[Go]. If your PHP application serves you well, that is a good reason to stay.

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
