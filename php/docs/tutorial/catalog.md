# Building the Catalog

Set up a store's admin panel and give it products, categories and two roles.

## Introduction

In this tutorial you build the admin panel of Shop, a small online store. Two people use it. Olivia runs the store and sets the prices. Sam packs the orders and looks things up.

![The product editor of Shop, with price, stock, photos and category.](../../art/product-light.webp)

### What you will build

The tutorial has four chapters, and each one ends with something you can use:

1. **The catalog**, on this page: products, categories and what each role may do.
2. [**Customers and orders**](customers-and-orders.md): a list the team works through, and a page for each order.
3. [**Actions and the dashboard**](actions-and-dashboard.md): a button that ships orders, and charts of the sales.
4. [**Testing and shipping**](testing-and-shipping.md): tests, health checks and a deployment.

If you only want to add one resource to a panel you already have, follow the [quickstart](../getting-started/quickstart.md) instead.

You may compare your code with the finished store at any time. [Try the example store](../getting-started/index.md#example-apps) explains how to run it.

## Setting up the shop

You need the [tools that Halogen requires](../getting-started/installation.md#requirements), the Laravel CLI and an empty PostgreSQL database named `shop`.

Create the application with [Pest](https://pestphp.com), which the last chapter uses for its tests. Then add Halogen:

```sh
laravel new shop --php --no-authentication --database pgsql --pest --no-node
cd shop
composer require halogen/halogen
```

Then set the name and the connection in `.env`, and keep the application key that is already there:

```ini
APP_NAME=Shop
DB_CONNECTION=pgsql
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=shop
DB_USERNAME=postgres
DB_PASSWORD=
```

In this tutorial you create most files with a command, and then replace what they hold. The samples leave out the `<?php` and `namespace` lines, so keep those that the command wrote.

### Adding a role to the user

Olivia and Sam may do different things, so each user needs a role. Create an enum for it:

```sh
php artisan make:enum Enums/Role --string
```

```php title="app/Enums/Role.php"
enum Role: string
{
    case Admin = 'admin';
    case Staff = 'staff';
}
```

Then replace the user model:

```php title="app/Models/User.php"
use App\Enums\Role;
use Database\Factories\UserFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

#[Fillable(['name', 'email', 'password', 'role'])]
#[Hidden(['password', 'remember_token'])]
class User extends Authenticatable
{
    /** @use HasFactory<UserFactory> */
    use HasFactory, Notifiable;

    public function isAdmin(): bool
    {
        return $this->role === Role::Admin;
    }

    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
            'role' => Role::class,
        ];
    }
}
```

Replace the user factory too. It makes an admin, unless a test asks for a member of the staff:

```php title="database/factories/UserFactory.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<User> */
class UserFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => 'Olivia Martin',
            'email' => Str::lower(Str::random(8)).'@example.com',
            'email_verified_at' => now(),
            'password' => 'password',
            'role' => Role::Admin,
        ];
    }

    public function staff(): static
    {
        return $this->state(['name' => 'Sam Rivera', 'role' => Role::Staff]);
    }
}
```

The table needs the column as well. Replace the call that creates the `users` table, and keep the other tables in the file:

```php title="database/migrations/0001_01_01_000000_create_users_table.php"
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

Schema::create('users', function (Blueprint $table) {
    $table->id();
    $table->string('name');
    $table->string('email')->unique();
    $table->timestamp('email_verified_at')->nullable();
    $table->string('password');
    $table->string('role');
    $table->rememberToken();
    $table->timestamps();
});
```

### Creating the panel

Run the installer:

```sh tab="React" tab-group="renderer"
php artisan halogen:install --renderer=react
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install --renderer=svelte
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install --renderer=vue
```

It writes the panel in `app/Providers/AdminPanelProvider.php` and a test, and registers the provider in `bootstrap/providers.php`.

Next, decide who may open the panel. Everyone in Shop's users table works for the store, so the rule lets every user in:

```php title="app/Providers/AppServiceProvider.php"
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('open-admin', fn (User $user): bool => true);
    }
}
```

:::warning
Shop keeps its customers in a table of their own. If your users table also holds customers, don't use this rule, because it would let them into the panel.
:::

### Creating the team

A seeder adds Olivia and Sam. Create it with `php artisan make:seeder TeamSeeder`:

```php title="database/seeders/TeamSeeder.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Database\Seeder;

/** Both log in with the password `password`. */
final class TeamSeeder extends Seeder
{
    public function run(): void
    {
        foreach ([
            ['Olivia Martin', 'admin@example.com', Role::Admin],
            ['Sam Rivera', 'staff@example.com', Role::Staff],
        ] as [$name, $email, $role]) {
            User::query()->create(['name' => $name, 'email' => $email, 'email_verified_at' => now(), 'password' => 'password', 'role' => $role]);
        }
    }
}
```

Call it from the `run` method of `DatabaseSeeder`, in place of what is there:

```php title="database/seeders/DatabaseSeeder.php"
use Database\Seeders\TeamSeeder;

public function run(): void
{
    $this->call([TeamSeeder::class]);
}
```

Next, create the tables and fill them. You will do this a few times in this tutorial.

:::warning
`migrate:fresh` drops every table first. Make sure that the `DB_` variables in `.env` point to a database that holds nothing you need.
:::

```sh
php artisan migrate:fresh --seed
```

Both accounts have the password `password`, so never seed them in production.

### Adding the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public files](https://github.com/halogenhq/halogen/tree/main/examples/shop/public) into `public/`.

Next, give the panel a home page of its own. Write a dashboard with an empty slug, which puts it at `/admin` itself. It has no widgets until the third chapter:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [];
    }
}
```

Then replace the provider that the installer wrote with this one. It asks the rule that you wrote in `AppServiceProvider`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Dashboards\ShopDashboard;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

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
            ->pages([ShopDashboard::class]);
    }
}
```

Start the application:

```sh
php artisan serve
```

Open `/admin` and sign in as Olivia, with `admin@example.com` and `password`. You see Shop's logo and an empty dashboard.

## Products and categories

Each product belongs to a category, and a category may sit under another one.

### Creating the tables

Create a migration for a database extension. Then create both models, each with a migration, a factory and a policy. The timestamp in each filename keeps the migrations in order, so the categories exist before the products that refer to them:

```sh
php artisan make:migration create_unaccent_extension
php artisan make:model Category --migration --factory --policy
php artisan make:model Product --migration --factory --policy
```

The first one lets a [search](../tables/searching.md) for "cafe" find "Café" on PostgreSQL. Your database user needs permission to install the extension:

```php title="database/migrations/create_unaccent_extension.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() === 'pgsql') {
            DB::statement('CREATE EXTENSION IF NOT EXISTS unaccent');
        }
    }
};
```

A category has a parent, which may be empty:

```php title="database/migrations/create_categories_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('categories', function (Blueprint $table) {
            $table->id();
            $table->foreignId('parent_id')->nullable()->constrained('categories')->nullOnDelete();
            $table->string('name');
            $table->string('slug')->unique();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('categories');
    }
};
```

A product has a price, a stock count and a status:

```php title="database/migrations/create_products_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('products', function (Blueprint $table) {
            $table->id();
            $table->foreignId('category_id')->constrained();
            $table->string('name')->index();
            $table->string('slug')->unique();
            $table->string('sku', 32)->unique();
            $table->text('description')->nullable();
            $table->decimal('price', 10, 2);
            $table->integer('stock')->default(0);
            $table->string('status')->default('draft');
            $table->boolean('featured')->default(false);
            $table->json('images')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('products');
    }
};
```

### Writing the models

The product's status is an enum with a label, a color and an icon for each case. The form uses all three, and the list uses the label and the color. Create it with `php artisan make:enum ProductStatus --string`:

```php title="app/Enums/ProductStatus.php"
use Halogen\HasColor;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum ProductStatus: string implements HasColor
{
    case Draft = 'draft';
    case Active = 'active';
    case Archived = 'archived';

    public function color(): Color
    {
        return match ($this) {
            self::Draft => Color::Gray,
            self::Active => Color::Success,
            self::Archived => Color::Warning,
        };
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Draft->value => Icon::Pencil,
            self::Active->value => Icon::CircleCheck,
            self::Archived->value => Icon::Archive,
        ];
    }
}
```

The product casts its status to the enum:

```php title="app/Models/Product.php"
use App\Enums\ProductStatus;
use Database\Factories\ProductFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class Product extends Model
{
    /** @use HasFactory<ProductFactory> */
    use HasFactory;

    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    /** @return BelongsTo<Category, $this> */
    public function category(): BelongsTo
    {
        return $this->belongsTo(Category::class);
    }

    protected function casts(): array
    {
        return [
            'price' => 'decimal:2',
            'stock' => 'integer',
            'status' => ProductStatus::class,
            'featured' => 'boolean',
            'images' => 'array',
        ];
    }
}
```

The product uses its slug in addresses, as in `/admin/products/aria-headphones/edit`. This is the category:

```php title="app/Models/Category.php"
use Database\Factories\CategoryFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

class Category extends Model
{
    /** @use HasFactory<CategoryFactory> */
    use HasFactory;

    /** @return BelongsTo<Category, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(Category::class);
    }

    /** @return HasMany<Product, $this> */
    public function products(): HasMany
    {
        return $this->hasMany(Product::class);
    }
}
```

Fill in both factories, which the tests will use. This is the product's:

```php title="database/factories/ProductFactory.php"
use App\Models\Category;
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Product> */
class ProductFactory extends Factory
{
    public function definition(): array
    {
        $code = Str::random(8);

        return [
            'category_id' => Category::factory(),
            'name' => "Product {$code}",
            'slug' => 'product-'.Str::lower($code),
            'sku' => 'SKU-'.Str::upper($code),
            'price' => random_int(5, 500),
        ];
    }
}
```

And this is the category's:

```php title="database/factories/CategoryFactory.php"
use App\Models\Category;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Category> */
class CategoryFactory extends Factory
{
    public function definition(): array
    {
        $code = Str::random(8);

        return ['name' => "Category {$code}", 'slug' => 'category-'.Str::lower($code)];
    }
}
```

The policies that the command wrote refuse everyone. In both, return `true` from `viewAny`, `view`, `create`, `update` and `delete`. You change them at the end of this chapter.

### Filling the catalog

Copy [CatalogSeeder.php](https://github.com/halogenhq/halogen/blob/main/php/examples/shop/database/seeders/CatalogSeeder.php) to `database/seeders/`. It holds eight categories and eighteen products. Call it after the team:

```php title="database/seeders/DatabaseSeeder.php"
use Database\Seeders\CatalogSeeder;
use Database\Seeders\TeamSeeder;

public function run(): void
{
    $this->call([TeamSeeder::class, CatalogSeeder::class]);
}
```

Then create everything again. This deletes what you added by hand:

```sh
php artisan migrate:fresh --seed
```

### Creating the product resource

Most of this file is the form. A wide column holds the details, the price and the photos, and a narrow one holds the status and the category. On a small screen, the narrow column goes below the wide one:

```sh
php artisan make:halogen-resource Product
```

The command writes a form and a table from the columns of the product. Replace the whole class with this one:

```php title="app/Admin/ProductResource.php" preview="A product form with sections for the details, the price, the photos, the status and the category."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Group;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Schema\RichEditorTool;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
#[Navigation(icon: Icon::Package, group: 'Catalog', sort: 1)]
class ProductResource extends Resource
{
    // The letters and numbers of any alphabet, with single hyphens between them.
    private const string SLUG = '^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$';

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Group::make()->schema([
                    Section::make('Details')->columns(2)->schema([
                        TextInput::make($product->name)->required()->maxLength(255),
                        TextInput::make($product->slug)
                            ->deriveFrom($product->name, Derive::Slug)
                            ->required()
                            ->maxLength(255)
                            ->regex(self::SLUG)
                            ->unique(),
                        RichEditor::make($product->description)
                            ->nullable()
                            ->toolbarButtons([
                                [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                                [RichEditorTool::H2, RichEditorTool::H3, RichEditorTool::BulletList, RichEditorTool::OrderedList],
                                [RichEditorTool::Undo, RichEditorTool::Redo],
                            ])
                            ->columnSpanFull(),
                    ]),
                    Section::make('Pricing & inventory')->columns(3)->schema([
                        TextInput::make($product->price)->prefix('$')->required()->minValue(0)->moneyMask(),
                        TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
                        TextInput::make($product->stock)
                            ->minValue(0)
                            ->default(0)
                            ->suffix('units')
                            ->helperText('Reordered below 10 units.'),
                    ]),
                    Section::make('Media')->schema([
                        FileUpload::make($product->images)
                            ->hiddenLabel()
                            ->image()
                            ->disk('public')
                            ->directory('products')
                            ->reorderable()
                            ->maxFiles(8),
                    ]),
                ]),
                Group::make()->withoutGrow()->schema([
                    Section::make('Status')->schema([
                        ToggleButtons::enum($product->status)
                            ->icons(ProductStatus::icons())
                            ->default(ProductStatus::Draft)
                            ->grouped()
                            ->hiddenLabel(),
                        Toggle::make($product->featured)->helperText("Shown on the store's home page."),
                    ]),
                    Section::make('Organization')->schema([
                        TreeSelect::relationship($product->category->name, $product->category->parent_id)
                            ->label('Category')
                            ->required(),
                    ]),
                ]),
            ]),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric(0)->sortable(),
            TextColumn::enum($product->status)
                ->badge()
                ->sortable(),
        ])->filters([
            SelectFilter::enum($product->status),
            SelectFilter::relationship($product->category->name)->label('Category'),
        ]);
    }
}
```

These parts of the file may be unfamiliar:

- The status tells its own label, color and icon. `ToggleButtons::enum` and `TextColumn::enum` read the label and the color, and `icons` puts the icons on the buttons alone. The [enums page](../resources/enums.md) says what else reads them.
- `deriveFrom` writes the slug while Olivia types the name, until she changes the slug herself.
- The [file upload](../forms/file-upload.md) takes up to eight photos, which she may drag into order. They are stored on the `public` disk. Run `php artisan storage:link` once, so that the browser can open them.
- The [tree select](../forms/relationship-select.md#tree-selects) shows the categories under their parents.
- A product starts as a draft, until Olivia changes its status.
- The two [filters](../tables/filters.md) narrow the list to a status or a category.

### Creating the category resource

A category has three fields, so it doesn't need pages of its own. Use `isSimple` to open the create and edit forms in a [modal](../resources/listing-records.md#simple-resources) over the list:

```sh
php artisan make:halogen-resource Category
```

```php title="app/Admin/CategoryResource.php" preview="A category list with parents and product counts, and the open row menu for Headphones."
use App\Models\Category;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
#[Navigation(icon: Icon::FolderTree, group: 'Catalog', sort: 2)]
class CategoryResource extends Resource
{
    public function isSimple(): bool
    {
        return true;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)
                ->deriveFrom($category->name, Derive::Slug)
                ->required()
                ->maxLength(255)
                ->unique(),
            TreeSelect::relationship($category->parent->name, $category->parent->parent_id)
                ->label('Parent')
                ->nullable()
                ->ignoreRecord(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::relationship($category->parent->name)->label('Parent')->placeholder('Top level'),
            TextColumn::count($category->products)->label('Products')->sortable(),
        ]);
    }
}
```

A category can't be its own parent. The `ignoreRecord` method leaves it out of the list of parents, along with everything under it.

### Adding both to the panel

Register both resources in the panel, under a group in the sidebar. This is the whole file:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\ProductResource;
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
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->resources([
                ProductResource::class,
                CategoryResource::class,
            ]);
    }
}
```

Try it out:

1. Open **Products** and search for "Aria".
2. Edit the product, change its price and save.
3. Filter the list by status, and sort it by price.
4. Open **Categories**, edit **Audio** and look at **Parent**. Audio isn't offered, and neither is Headphones, which sits under it.

## Giving each role its permissions

So far, Sam can change a price. Only Olivia should do that, so the staff may read the catalog but not change it.

Start with the category's policy:

```php title="app/Policies/CategoryPolicy.php"
use App\Models\Category;
use App\Models\User;

class CategoryPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Category $category): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, Category $category): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Category $category): bool
    {
        return $user->isAdmin();
    }
}
```

The product's policy says the same:

```php title="app/Policies/ProductPolicy.php"
use App\Models\Product;
use App\Models\User;

class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Product $product): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }
}
```

Sign in as Sam, with `staff@example.com` and `password`. He can search and read both lists, and the buttons to create, edit and delete are gone.

Then let him open `/admin/products/create` directly. The answer is `403`, because the [policy](../users/policies.md) checks every request and not only the buttons.

## Next steps

The store has something to sell. Next, give it [customers and orders](customers-and-orders.md).
