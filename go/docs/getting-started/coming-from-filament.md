# Coming From Filament

Compare a Filament resource with its Halogen version, and see what works differently.

## Introduction

If you have built panels with [Filament](https://filamentphp.com), you already know most of Halogen. Both have panels, resources, forms, tables, infolists, actions and widgets, and they use many of the same names.

They differ in what runs them. Filament runs on PHP and Livewire. Halogen runs on Laravel Go and draws its pages in the browser. It is a separate project, so a Filament plugin or a Blade component doesn't run in it.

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

```go title="admin/customers.go" preview="A list of three customers with their email under the name and how many orders each has placed."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lists the shop's customers with how many orders each placed,
// and writes their name, email and country.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
				table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			)
		})
}

```

Two things are different, and you meet both on every page you build.

### Fields come from your model

Filament finds a column by its name, as in `'email'`. In Halogen you pass a pointer to the model's field, as in `&c.Email`. If you misspell it, the code doesn't compile. If you use a field that doesn't suit the type of the column, you [find out early](how-it-works.md#type-safety) too. Always point to the model that Halogen passes to your function, here `c`. A pointer to any other value stops the application at boot.

### The policy is part of the resource

In Filament, a model without a policy is open to everyone who can use the panel, unless you turn on strict authorization. In Halogen, a resource always names its [policy](../users/policies.md). The generator writes one that refuses everyone, unless you choose otherwise.

## Finding what you know

| In Filament | In Halogen |
|---|---|
| A panel provider | A function that returns a panel, listed in `Packages` |
| `canAccessPanel()` on the user | The rule you pass to `halogen.NewPanel` |
| A resource class | A function that returns `panels.NewResource[models.Product]()` |
| `Select::make('category_id')->relationship('category', 'name')` | `form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name)` |
| `Action::make('ship')` | A type with `Definition`, `Authorize` and `Handle`, passed to `action.NewRecordAction` |
| `$get('featured')` in a closure | An [expression](../forms/conditional-fields.md), such as `form.Field(&p.Featured).IsTrue()` |
| `getEloquentQuery()` | `Scope`, `QueryFunc` |
| A plugin class | A [plugin](../plugins/index.md), registered with `Plugins` |

The [Filament Map](../reference/filament-map.md) has the full list, with the commands and the methods of each builder.

## Things that work differently

### Conditions

In Filament, most methods accept a closure. In Halogen, the end of a method's name tells you what it takes:

| You want to hide a field | Use |
|---|---|
| On one page, such as Edit | `HiddenOn(schema.OperationEdit)` |
| Depending on another field | `VisibleWhen`, with an expression |
| Depending on the user | `VisibleFor`, with an ability |

An expression runs in the browser as well as on the server, so the field appears at once, without a request. [Method Names](../reference/method-names.md) explains the other endings.

:::warning
Only an ability protects a value. A field hidden in any other way is hidden from view, and its value is still sent to the browser.
:::

### Live updates

Filament sends a request when a `live()` field changes. In Halogen, showing, hiding and requiring a field needs no request. When you need the server, such as to look up a price, use `AfterStateUpdated`.

### Custom components

Filament's views are written in Blade. Halogen's are drawn in the browser, so a [component of your own](../customization/custom-components.md) is written in JavaScript or TypeScript.

### Deployment

The panel is compiled into your application's binary, with its frontend. There is nothing to publish or to cache when you deploy.

## Deciding whether to move

Halogen doesn't convert a Filament panel. You would write your models, policies and resources again in Go. If your PHP application serves you well, that is a good reason to stay.

If you're considering it, build one resource first and choose one that your team uses every day. Check these before you decide:

- **Plugins.** List the Filament plugins you use, and look for each feature in these docs and in the [plugin directory](https://halogenhq.dev/plugins).
- **Your own views.** Each Blade component has to be written again.
- **Languages.** The panel comes in English and Vietnamese. You may add [another language](../panels/languages.md) yourself.
- **Roles.** Sign in as each role and open an address that the menu doesn't show. A record that the policy refuses answers `403`, and one that your query leaves out answers `404`. Try a bulk action on a mixed selection too, because each record is checked.

You may also want to compare other admin panels for Go, such as [GoAdmin](https://github.com/GoAdminGroup/go-admin/tree/master/adapter) and [QOR5 Admin](https://github.com/qor5/admin). Check whether each one uses your own sessions, models and policies.
