# Customers and Orders

Give the team a list of orders to work through and a page for each order.

## Introduction

In the [last chapter](catalog.md) you gave Shop its catalog. In this one you add what Sam works with all day: the customers, their orders and what to pack for each one.

![The orders list of Shop, with customers, items, totals and a tab for each status.](../../art/orders-light.webp)

## Customers

### Creating the model

Create the model, with its migration, factory and policy:

```sh
php artisan make:model Customer --migration --factory --policy
```

Each customer needs a unique email. The phone number is optional:

```php title="database/migrations/create_customers_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('customers', function (Blueprint $table) {
            $table->id();
            $table->string('name')->index();
            $table->string('email')->unique();
            $table->string('phone', 32)->nullable();
            $table->string('country', 100);
            $table->timestamps();

            $table->index('created_at');
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('customers');
    }
};
```

Then add the factory to the model:

```php title="app/Models/Customer.php"
use Database\Factories\CustomerFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;

class Customer extends Model
{
    /** @use HasFactory<CustomerFactory> */
    use HasFactory;
}
```

Fill in the factory:

```php title="database/factories/CustomerFactory.php"
use App\Models\Customer;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Customer> */
class CustomerFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => 'Mia Mitchell',
            'email' => Str::lower(Str::random(8)).'@example.com',
            'country' => 'United States',
        ];
    }
}
```

Both roles may edit a customer, and only an admin may delete one:

```php title="app/Policies/CustomerPolicy.php"
use App\Models\Customer;
use App\Models\User;

class CustomerPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Customer $customer): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Customer $customer): bool
    {
        return true;
    }

    public function delete(User $user, Customer $customer): bool
    {
        return $user->isAdmin();
    }
}
```

Then run the migration:

```sh
php artisan migrate
```

### Creating the resource

The list shows the email under the name, which helps when two customers have the same name:

```sh
php artisan make:halogen-resource Customer
```

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
#[Navigation(icon: Icon::Users, group: 'Sales', sort: 2)]
class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
            TextColumn::make($customer->country)->sortable(),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
        ]);
    }
}
```

Add a **Sales** group to the panel, above **Catalog**, and register the resource. This is the whole file:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\ProductResource;
use Halogen\Form\FormDefaults;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->brandName('Shop')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->favicon('/favicon.svg')
            ->pages([ShopDashboard::class])
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            ->resources([
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
            ]);
    }
}
```

The panel also turns off the seconds in every date and time field. You will use one for the orders.

Sign in as Sam, open **Customers** and add one. Try to add another with the same email, and the form tells you that it is taken.

## Orders

An order belongs to a customer and has a line for each product they bought. Each line keeps the price that the customer paid, so a later price change doesn't touch old orders.

### Creating the tables

Create both models, the orders first:

```sh
php artisan make:model Order --migration --factory --policy
php artisan make:model OrderItem --migration --factory --policy
```

This is the migration of the orders table:

```php title="database/migrations/create_orders_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('orders', function (Blueprint $table) {
            $table->id();
            $table->foreignId('customer_id')->constrained();
            $table->string('number', 20)->unique();
            $table->string('status')->default('pending');
            $table->decimal('total', 10, 2);
            $table->string('shipping_country', 100);
            $table->text('notes')->nullable();
            $table->timestamp('placed_at')->index();
            $table->timestamp('shipped_at')->nullable();
            $table->timestamps();

            $table->index(['status', 'placed_at']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('orders');
    }
};
```

And this one holds the lines:

```php title="database/migrations/create_order_items_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('order_items', function (Blueprint $table) {
            $table->id();
            $table->foreignId('order_id')->constrained()->cascadeOnDelete();
            $table->foreignId('product_id')->constrained();
            $table->integer('quantity');
            $table->decimal('unit_price', 10, 2);
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('order_items');
    }
};
```

### Writing the models

An order goes through five statuses. It is open while it is pending or processing, and you will use `isOpen` in the next chapter to decide what may ship. Create the enum with `php artisan make:enum OrderStatus --string`:

```php title="app/Enums/OrderStatus.php"
use Halogen\HasColor;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string implements HasColor
{
    case Pending = 'pending';
    case Processing = 'processing';
    case Shipped = 'shipped';
    case Delivered = 'delivered';
    case Cancelled = 'cancelled';

    /** Whether the order still waits for its shipment. */
    public function isOpen(): bool
    {
        return $this === self::Pending || $this === self::Processing;
    }

    public function color(): Color
    {
        return match ($this) {
            self::Pending => Color::Warning,
            self::Processing => Color::Info,
            self::Shipped => Color::Primary,
            self::Delivered => Color::Success,
            self::Cancelled => Color::Danger,
        };
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Pending->value => Icon::Clock,
            self::Processing->value => Icon::Package,
            self::Shipped->value => Icon::Truck,
            self::Delivered->value => Icon::PackageCheck,
            self::Cancelled->value => Icon::CircleX,
        ];
    }
}
```

The order casts its status to the enum, and uses its number in addresses:

```php title="app/Models/Order.php"
use App\Enums\OrderStatus;
use Database\Factories\OrderFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

class Order extends Model
{
    /** @use HasFactory<OrderFactory> */
    use HasFactory;

    public function getRouteKeyName(): string
    {
        return 'number';
    }

    /** @return BelongsTo<Customer, $this> */
    public function customer(): BelongsTo
    {
        return $this->belongsTo(Customer::class);
    }

    /** @return HasMany<OrderItem, $this> */
    public function items(): HasMany
    {
        return $this->hasMany(OrderItem::class);
    }

    protected function casts(): array
    {
        return [
            'status' => OrderStatus::class,
            'total' => 'decimal:2',
            'placed_at' => 'datetime',
            'shipped_at' => 'datetime',
        ];
    }
}
```

A line belongs to an order and to a product:

```php title="app/Models/OrderItem.php"
use Database\Factories\OrderItemFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class OrderItem extends Model
{
    /** @use HasFactory<OrderItemFactory> */
    use HasFactory;

    /** @return BelongsTo<Order, $this> */
    public function order(): BelongsTo
    {
        return $this->belongsTo(Order::class);
    }

    /** @return BelongsTo<Product, $this> */
    public function product(): BelongsTo
    {
        return $this->belongsTo(Product::class);
    }

    protected function casts(): array
    {
        return ['quantity' => 'integer', 'unit_price' => 'decimal:2'];
    }
}
```

The whole team may take and change orders, and only an admin may delete one:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;

class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return true;
    }

    public function delete(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
}
```

The factory makes an order for your tests:

```php title="database/factories/OrderFactory.php"
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Order> */
class OrderFactory extends Factory
{
    public function definition(): array
    {
        return [
            'customer_id' => Customer::factory(),
            'number' => Str::upper(Str::random(8)),
            'status' => OrderStatus::Pending,
            'total' => random_int(10, 900),
            'shipping_country' => 'United States',
            'placed_at' => now()->subDay()->startOfSecond(),
        ];
    }
}
```

The customer needs to know its orders, so that the list can count them. Add the relationship to `Customer`:

```php title="app/Models/Customer.php"
use Database\Factories\CustomerFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

class Customer extends Model
{
    /** @use HasFactory<CustomerFactory> */
    use HasFactory;

    /** @return HasMany<Order, $this> */
    public function orders(): HasMany
    {
        return $this->hasMany(Order::class);
    }
}
```

Do the same for `Product`, and import `HasMany` there:

```php title="app/Models/Product.php"
/** @return HasMany<OrderItem, $this> */
public function orderItems(): HasMany
{
    return $this->hasMany(OrderItem::class);
}
```

### Filling the store with sales

Copy [SalesSeeder.php](https://github.com/halogenhq/halogen/blob/main/php/examples/shop/database/seeders/SalesSeeder.php) to `database/seeders/`. It creates 60 customers and 320 orders. Then call it after the catalog:

```php title="database/seeders/DatabaseSeeder.php"
use Database\Seeders\CatalogSeeder;
use Database\Seeders\SalesSeeder;
use Database\Seeders\TeamSeeder;

public function run(): void
{
    $this->call([TeamSeeder::class, CatalogSeeder::class, SalesSeeder::class]);
}
```

Create everything again. This drops every table, so check that the `DB_` variables still point to your tutorial database. The customers you added by hand are deleted too:

```sh
php artisan migrate:fresh --seed
```

### Creating the order resource

Sam works through the orders by status, so the list has a [tab](../tables/tabs-and-saved-views.md) for each one. The first tabs also count how many orders wait:

```sh
php artisan make:halogen-resource Order
```

```php title="app/Admin/OrderResource.php" preview="An orders list with a tab for each status, customers with the country the order ships to, items, totals and dates."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Order> */
#[Navigation(icon: Icon::ShoppingCart, group: 'Sales', sort: 1)]
class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Section::make('Order')->columns(2)->schema([
                    TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
                    Select::relationship($order->customer->name)->label('Customer')->searchable()->required(),
                    TextInput::make($order->total)->prefix('$')->required()->minValue(0),
                    TextInput::make($order->shipping_country)->required()->maxLength(100),
                    DateTimePicker::make($order->placed_at)->required(),
                    Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
                ]),
                Section::make('Status')->withoutGrow()->schema([
                    ToggleButtons::enum($order->status)
                        ->icons(OrderStatus::icons())
                        ->default(OrderStatus::Pending)
                        ->columns(1),
                    DateTimePicker::make($order->shipped_at),
                ]),
            ]),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->label('Order')->prefix('#')->sortable()->searchable(),
            TextColumn::relationship($order->customer->name)
                ->label('Customer')
                ->description($order->shipping_country)
                ->sortable()
                ->searchable(),
            TextColumn::enum($order->status)
                ->badge()
                ->icons(OrderStatus::icons())
                ->sortable(),
            TextColumn::count($order->items)->label('Items'),
            TextColumn::make($order->total)->money('USD')->sortable(),
            TextColumn::make($order->placed_at)->label('Placed')->dateTime()->sortable(),
        ])
            ->tabs([
                Tab::make('all'),
                Tab::make('pending')
                    ->icon(Icon::Clock)
                    ->filter($order->status, OrderStatus::Pending)
                    ->badgeCount()
                    ->badgeColor(Color::Warning),
                Tab::make('processing')
                    ->icon(Icon::Package)
                    ->filter($order->status, OrderStatus::Processing)
                    ->badgeCount()
                    ->badgeColor(Color::Info),
                Tab::make('shipped')->icon(Icon::Truck)->filter($order->status, OrderStatus::Shipped),
                Tab::make('delivered')->icon(Icon::PackageCheck)->filter($order->status, OrderStatus::Delivered),
                Tab::make('cancelled')->icon(Icon::CircleX)->filter($order->status, OrderStatus::Cancelled),
            ])
            ->searchPlaceholder('Search by order number or customer')
            ->defaultSort($order->placed_at, SortDirection::Descending);
    }
}
```

In the form, a [relationship select](../forms/relationship-select.md) finds a customer by name and saves its ID. In the list, **Items** counts the lines of an order and not the units. One line with three pairs of headphones counts as one.

Next, show how many orders each customer has placed. Replace the `table` method of the customer resource:

```php title="app/Admin/CustomerResource.php" preview="A customer list with the country, a count of the orders and the date each customer joined."
public function table(Columns $customer): Table
{
    return Table::make([
        TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
        TextColumn::make($customer->country)->sortable(),
        TextColumn::count($customer->orders)->label('Orders')->sortable(),
        TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
    ]);
}
```

Register the orders in the panel:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use Halogen\Form\FormDefaults;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->brandName('Shop')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->favicon('/favicon.svg')
            ->pages([ShopDashboard::class])
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
            ]);
    }
}
```

Open **Orders** and choose **Pending**. The tab is part of the address, so Sam may bookmark it. Go back to **All** and search for `10320`, or for the name of a customer.

## The order page

So far, the list only offers Edit. Sam mostly reads an order, so in this section you add a page that shows the order and what to pack.

### Showing the order

Every order already has a View page, which shows its form without letting anyone type. The `view` method of the policy decides who opens it. An [infolist](../infolists/index.md) lets you choose what the page shows instead:

```php title="app/Admin/OrderResource.php" preview="An order page with the number, customer, total and notes, with a pending status that is not shipped."
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Flex;
use Halogen\Form\Section;
use Halogen\Schema\ContainerSize;

public function infolist(Columns $order): Infolist
{
    return Infolist::make([
        Flex::make()->from(ContainerSize::ThreeXl)->schema([
            Section::make('Order')->columns(2)->schema([
                TextEntry::make($order->number)->prefix('#'),
                TextEntry::relationship($order->customer->name)->label('Customer'),
                TextEntry::make($order->total)->money('USD'),
                TextEntry::make($order->shipping_country),
                TextEntry::make($order->placed_at)->label('Placed')->dateTime(),
                TextEntry::make($order->notes)->placeholder('No notes')->columnSpanFull(),
            ]),
            Section::make('Status')->withoutGrow()->schema([
                TextEntry::enum($order->status)
                    ->badge(),
                TextEntry::make($order->shipped_at)->label('Shipped')->since()->placeholder('Not shipped'),
            ]),
        ]),
    ]);
}
```

Add the method to `OrderResource`, and import `Infolist` and `TextEntry` from `Halogen\Entries`.

Then add **View** to the menu of each row. This call goes on the table, after `defaultSort`:

```php title="app/Admin/OrderResource.php"
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;

->recordActions([
    ActionGroup::make([ViewAction::make(), EditAction::make(), DeleteAction::make()]),
]);
```

Import `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `Halogen\Action`.

### Showing the items

The items of an order are records too, so they need a policy and a resource. Sam may remove a line even though he can't delete the order:

```php title="app/Policies/OrderItemPolicy.php"
use App\Models\OrderItem;
use App\Models\User;

class OrderItemPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, OrderItem $item): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, OrderItem $item): bool
    {
        return true;
    }

    public function delete(User $user, OrderItem $item): bool
    {
        return true;
    }
}
```

Fill in the factory of the items as well:

```php title="database/factories/OrderItemFactory.php"
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;

/** @extends Factory<OrderItem> */
class OrderItemFactory extends Factory
{
    public function definition(): array
    {
        return [
            'order_id' => Order::factory(),
            'product_id' => Product::factory(),
            'quantity' => 1,
            'unit_price' => random_int(5, 500),
        ];
    }
}
```

Nobody looks for an item outside its order, so `hasNavigation` keeps this resource out of the sidebar. Create it with `php artisan make:halogen-resource OrderItem`:

```php title="app/Admin/OrderItemResource.php"
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<OrderItem> */
final class OrderItemResource extends Resource
{
    public function hasNavigation(): bool
    {
        return false;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->order->number)->label('Order')->searchable()->required(),
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1)->default(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->order->number)->label('Order')->prefix('#'),
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ]);
    }
}
```

A [relation manager](../resources/managing-relationships.md) shows the items of one order under its page:

```sh
php artisan make:halogen-relation-manager Order items
```

```php title="app/Admin/RelationManagers/OrderItems.php"
use App\Models\Order;
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Order, OrderItem> */
final class OrderItems extends RelationManager
{
    public function relationship(Columns $order): Relation
    {
        return $order->items;
    }

    public function icon(): Icon
    {
        return Icon::Package;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1)->default(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ]);
    }
}
```

Then add it to your order resource:

```php title="app/Admin/OrderResource.php"
use App\Admin\RelationManagers\OrderItems;

public function relationManagers(): array
{
    return [OrderItems::class];
}
```

Finally, register the items in the panel:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use Halogen\Form\FormDefaults;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->brandName('Shop')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->favicon('/favicon.svg')
            ->pages([ShopDashboard::class])
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                OrderItemResource::class,
            ]);
    }
}
```

Open a pending order. You see **Not shipped** beside it and its lines under **Items**.

### Keeping the total up to date

Shop stores the total of an order in its own column. When Sam adds a line, the total has to follow. First, write a method that adds up the items:

```php title="app/Admin/RelationManagers/OrderItems.php"
use Illuminate\Support\Facades\DB;

public static function updateTotal(OrderItem $item): void
{
    $total = OrderItem::query()
        ->where('order_id', $item->order_id)
        ->sum(DB::raw('quantity * unit_price'));

    $item->order()->update(['total' => $total]);
}
```

Import `Illuminate\Support\Facades\DB` for the sum, and `Illuminate\Database\Eloquent\Model` for the next step.

Then call it from the [hooks](../resources/lifecycle-hooks.md) of the relation manager. They run after an item is stored or deleted, so the sum includes the change:

```php title="app/Admin/RelationManagers/OrderItems.php"
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function afterCreate(Model $item): void
{
    self::updateTotal($item);
}

#[\Override]
public function afterSave(Model $item): void
{
    self::updateTotal($item);
}

#[\Override]
public function afterDelete(Model $item): void
{
    self::updateTotal($item);
}
```

The items also have [a resource of their own](#showing-the-items). It isn't in the sidebar, but its pages answer at `/admin/order-items`, and it runs its own hooks. Add the same three hooks to `OrderItemResource`. There they call `OrderItems::updateTotal($item)`.

An item that moves to another order would leave the first one with an old total. An item never moves in Shop, so disable the order on the Edit page:

```php title="app/Admin/OrderItemResource.php"
use Halogen\Schema\Operation;

Select::relationship($item->order->number)
    ->label('Order')
    ->searchable()
    ->required()
    ->disabledOn(Operation::Edit),
```

Choose **Edit** on an order, add a line and open the order again. The total includes it.

Your team can still type another total in the form. To prevent this, [disable the field on the Edit page](../forms/fields.md#preventing-changes).

## Next steps

Sam can find every order and see what to pack. Next, give him [a button to ship them](actions-and-dashboard.md).
