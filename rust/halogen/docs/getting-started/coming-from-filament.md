# Coming From Filament

Compare a Filament resource with its Halogen version, and see what works differently.

## Introduction

If you have built panels with [Filament](https://filamentphp.com), you already know most of Halogen. Both have panels, resources, forms, tables, infolists, actions and widgets, and they use many of the same names.

They differ in what runs them. Filament runs on PHP and Livewire. Halogen runs on Laravel Rust and draws its pages in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.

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

```rs title="src/admin/resources/customers.rs" preview="A list of three customers with their email under the name and how many orders each has placed."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name)
                .description(Customer::email)
                .sortable()
                .searchable(),
            TextColumn::count(Customer::orders)
                .label("Orders")
                .sortable(),
        ))
    }
}
```

Two things are different, and you meet both on every page you build.

### Fields come from your model

Filament finds a column by its name, as in `'email'`. In Halogen you pass the model's column, as in `Customer::email`. If you misspell it, the code doesn't compile. If you use a field that doesn't suit the type of the column, you [find out early](how-it-works.md#type-safety) too.

### The policy is part of the resource

In Filament, a model without a policy is open to everyone who can use the panel, unless you turn on strict authorization. In Halogen, a resource always names its [policy](../users/policies.md). The generator writes one that refuses everyone, unless you choose otherwise.

## Finding what you know

| In Filament | In Halogen |
|---|---|
| A panel provider | A function that returns a `Panel<User>`, added as a provider |
| `canAccessPanel()` on the user | The rule you pass to `Panel::new` |
| A resource class | An `impl halogen::ResourceHooks` with `#[halogen::resource]` |
| `Select::make('category_id')->relationship('category', 'name')` | `Select::relationship(Product::category_id, Category::name)` |
| `Action::make('ship')` | A type that implements `Action` |
| `$get('featured')` in a closure | An [expression](../forms/conditional-fields.md), such as `field(Product::featured).is_true()` |
| `getEloquentQuery()` | `query` |
| A plugin class | A [plugin](../plugins/index.md), registered with `plugin` |

The [Filament Map](../reference/filament-map.md) has the full list, with the commands and the methods of each builder.

## Things that work differently

### Conditions

In Filament, most methods accept a closure. In Halogen, the end of a method's name tells you what it takes:

| You want to hide a field | Use |
|---|---|
| On one page, such as Edit | `hidden_on(Operation::Edit)` |
| Depending on another field | `visible_when`, with an expression |
| Depending on the user | `visible_for`, with an ability |

An expression runs in the browser as well as on the server, so the field appears at once, without a request. [Method Names](../reference/method-names.md) explains the other endings.

:::warning
Only an ability protects a value. A field hidden in any other way is hidden from view, and its value is still sent to the browser.
:::

### Live updates

Filament sends a request when a `live()` field changes. In Halogen, showing, hiding and requiring a field needs no request. When you need the server, such as to look up a price, use `after_state_updated`.

### Custom components

Filament's views are written in Blade. Halogen's are drawn in the browser, so a [component of your own](../customization/custom-components.md) is written in JavaScript or TypeScript.

### Deployment

The panel is compiled into your application's binary, with its frontend. There is nothing to publish or to cache when you deploy.

## Deciding whether to move

Halogen doesn't convert a Filament panel. You would write your models, policies and resources again in Rust. If your PHP application serves you well, that is a good reason to stay.

If you're considering it, build one resource first and choose one that your team uses every day. Check these before you decide:

- **Plugins.** List the Filament plugins you use, and look for each feature in these docs and in the [plugin directory](https://halogenhq.dev/plugins).
- **Your own views.** Each Blade component has to be written again.
- **Languages.** The panel comes in English and Vietnamese. You may add [another language](../panels/languages.md) yourself.
- **Roles.** Sign in as each role and open an address that the menu doesn't show. A record that the policy refuses answers `403`, and one that your query leaves out answers `404`. Try a bulk action on a mixed selection too, because each record is checked.

You may also want to compare other admin panels for Rust, such as [laravel-rust-admin](https://docs.rs/crate/laravel-rust-admin/0.1.1/source/), [navis](https://docs.rs/navis) and [larakit](https://docs.rs/larakit). Check which version of Laravel each one supports, and whether it uses your own models and policies.
