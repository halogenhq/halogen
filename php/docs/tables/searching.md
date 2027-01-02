# Searching

Choose what the search box looks through and keep it fast on large tables.

## Introduction

To add a search box to your [table](index.md), call `searchable` on the columns you want to search. Here, your team can find an order by its number or its customer's name:

```php title="app/Admin/OrderResource.php" preview="A Search by Number or Customer box above orders 10263, 10264 and 10265 with their customers and totals."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
            TextColumn::relationship($order->customer->name)->label('Customer')->searchable(),
            TextColumn::make($order->total)->money('USD'),
        ]);
    }
}
```

The search looks for text anywhere in a value, so "264" finds order 10264. It ignores capital letters and, on most databases, [accents](#accents-and-capital-letters).

Your team may press `/` to go to the search box and `Esc` to empty it.

You may also search numbers and dates. Halogen looks for the typed text inside those values too.

## Searching several words

By default, Halogen looks for each word on its own, and every word must match somewhere. For example, "carter 10263" finds order 10263 when its customer is Ethan Carter. To keep some words together, your team may put them in double quotes.

To always look for the whole phrase, use `withoutSplitSearchTerms`:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$phrases = Table::make([
    TextColumn::make($order->notes)->searchable(),
])->withoutSplitSearchTerms();
```

Halogen reads the first 1,000 characters of a search. If it holds more than 50 words, Halogen looks for the whole phrase.

## Searching fields without a column

You may search a field that your table doesn't show. Pass the fields to `searchable` on the table itself:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$extraFields = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->shipping_country]);
```

The table still searches its own searchable columns.

### Searching a related record's column

You may also search a field of a related record by passing the relationship and the field together. In this example, your team can find an order by its customer's email address:

```php title="app/Admin/OrderResource.php"
$byCustomer = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->customer->email]);
```

The relationship can't be a morph-to, since its records come from several tables.

If the table shows the related field, make its [relationship column](relationship-columns.md) searchable instead.

## Giving a column its own search box

If one search box finds too much, you may give a column its own using `searchableIndividually`:

```php title="app/Admin/CustomerResource.php" preview="A Search by Phone box above two more, Search by Email and Search by Phone, over two customers’ emails and phones."
use Halogen\Table\TextColumn;

TextColumn::make($customer->email)->searchableIndividually()->withoutListSearch(),
TextColumn::make($customer->phone)->searchableIndividually(),
```

By default, the main search box still searches the column. To keep a column out of the main box, add `withoutListSearch`, as the email column does.

## Customizing the search box

If the box searches one or two columns, its placeholder names them. You may write your own using `searchPlaceholder`:

```php title="app/Admin/OrderResource.php" preview="A Search by order number or note box above orders 10263, 10264 and 10265 with their notes."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$worded = Table::make([
    TextColumn::make($order->number)->searchable(),
    TextColumn::make($order->notes)->searchable(),
])->searchPlaceholder('Search by order number or note');
```

### Choosing when the search runs

By default, the table searches 500 milliseconds after the last key. You may change this delay using `searchDebounce`:

```php title="app/Admin/OrderResource.php"
$quick = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchDebounce(250);
```

If a search takes a while, you may wait until the user has finished typing. With `searchOnBlur`, the table searches when the user presses `Enter` or leaves the box:

```php title="app/Admin/OrderResource.php"
$onceTyped = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchOnBlur();
```

## Accents and capital letters

Your team doesn't need to type accents, so "pho" finds "Phở". How this works depends on your database:

- MySQL and MariaDB do this on their own. They compare one letter with one letter, so "strasse" doesn't find "Straße".
- PostgreSQL needs its `unaccent` extension.
- SQLite needs nothing from you. Halogen gives it a comparison written in PHP.

You may enable the PostgreSQL extension in a migration:

```php title="database/migrations/0001_01_01_000009_enable_unaccent.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (Schema::getConnection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
```

If capital letters and accents matter in a column, such as one that holds codes, use `withoutSearchFolding`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\TextColumn;

TextColumn::make($product->sku)->searchable()->withoutSearchFolding(),
```

## Searching large tables

By default, the database reads every row to answer a search. If your searches become slow, you may choose a search mode that uses an index:

| To search for | Use |
|---|---|
| Part of a name, an email address or a code | [Trigram](#trigram), on PostgreSQL |
| Words in longer text | [Full text](#fulltext) |
| Anything, when you already run a search engine | [Your engine](#engine) |

Pass the mode to `searchMode`. The default is `SearchMode::Contains`.

### Trigram search

A trigram index helps PostgreSQL find part of a value without reading the whole table. The results are the same as in the default mode:

```php title="app/Admin/CustomerResource.php"
use Halogen\Schema\SearchMode;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$byPart = Table::make([
    TextColumn::make($customer->email)->searchable(),
])->searchMode(SearchMode::Trigram);
```

Then, create the index in a migration. The `immutable_unaccent` function lets the index ignore accents, as the search does:

```php title="database/migrations/2026_12_24_000003_index_customers_email_trigram.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() !== 'pgsql') {
            return;
        }

        Schema::ensureExtensionExists('pg_trgm');
        Schema::ensureExtensionExists('unaccent');
        DB::statement(<<<'SQL'
            create or replace function immutable_unaccent(text) returns text
            language sql immutable parallel safe strict
            as $$ select public.unaccent('public.unaccent'::regdictionary, $1) $$
            SQL);
        DB::statement('create index customers_email_trigram on customers using gin (immutable_unaccent(email) gin_trgm_ops)');
        DB::statement('analyze customers');
    }
};
```

Create an index like this for each column you search. `ANALYZE` tells PostgreSQL what the index holds, and until it runs, the database may not use the index. On other databases, this mode works like the default one.

The command palette and a [relationship select](../forms/relationship-select.md) use the same indexes when they search these columns.

### Full-text search

Full-text search looks for words and puts the best matches first, until the user sorts the table. On PostgreSQL, MySQL and MariaDB, it finds a word by its start, so "head" finds "headphones" and "phones" doesn't. A quoted phrase, such as "head phones", matches whole words. On PostgreSQL the search also knows the language, so "running" finds "run". You may set the language using `searchLanguage`:

```php title="app/Admin/ProductResource.php"
$byWord = Table::make([TextColumn::make($product->name)])
    ->searchable([$product->name, $product->sku])
    ->searchMode(SearchMode::FullText)
    ->searchLanguage('english');
```

The default language is `english`, and only PostgreSQL uses it. It compares the roots of words, and "plan" is the root of "planning". A search for "planning" therefore finds "planet" too, and the unfinished "plannin" finds neither. To compare words as your team types them, set the language to `simple`, here and in the index below.

Next, create one index over all the text columns you search. Leave out any that use `withoutSearchFolding`. On PostgreSQL, none of them may be `null`:

```php title="database/migrations/2026_12_24_000004_index_products_full_text.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() === 'sqlite') {
            return;
        }

        Schema::table('products', function (Blueprint $table): void {
            $table->fullText(['name', 'sku'])->language('english');
        });
    }
};
```

On PostgreSQL, the index and the table must use the same language. If they differ, the database can't use the index. On SQLite, this mode works like the default one.

A few searches still look for part of a value, without the index:

- A related record's column always does, and so does a column outside the index.
- MySQL and MariaDB do for short words. They skip common words, such as "the", when you search for others too.
- The whole table does when a policy hides one of the indexed columns from the user.

Full-text search needs numbered or simple pages. The panel won't start if you combine it with [cursor pagination or infinite scroll](sorting-and-pagination.md#skipping-the-count).

### Storing the search vector

To rank the matches, PostgreSQL reads the text of each one again. If the text is long or may be `null`, you may store the result in a column of its own using `searchVector`:

```php title="app/Admin/ProductResource.php"
$byStoredWords = Table::make([TextColumn::make($product->name)])
    ->searchable([$product->name, $product->description])
    ->searchMode(SearchMode::FullText)
    ->searchLanguage('english')
    ->searchVector($product->search_vector);
```

Create the column in a migration with its own index:

```php title="database/migrations/2026_12_24_000005_store_products_search_vector.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() !== 'pgsql') {
            return;
        }

        DB::statement(<<<'SQL'
            alter table products add column search_vector tsvector generated always as (
                to_tsvector('english', coalesce(name, '')) || to_tsvector('english', coalesce(description, ''))
            ) stored
            SQL);
        DB::statement('create index products_search_vector on products using gin (search_vector)');
    }
};
```

This method only works with full-text search, and other databases ignore it.

### Using a search engine

If Laravel already indexes your model in a search engine, your table may use the same index.

Pass a function to `searchEngine`. It receives the search and a limit, and returns the primary keys of the matches. With [Laravel Scout](https://laravel.com/docs/scout), you may pass `fn (string $search, int $limit) => Product::search($search)->take($limit)->keys()`. This also chooses `SearchMode::Engine` for you.

Pass the columns that your index holds to `searchable`, so Halogen can check that the user may see them.

The table reads the first 1,000 matches from the engine. If there are more, a message asks the user to refine the search. If a policy hides an indexed column from the user, the table searches the database instead.

## Writing your own search

If you need full control, use `searchUsing`. It gives you the query, the user and the text they typed. In this example, an order number must match exactly, while a note may match in part:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

$byNumber = Table::make([TextColumn::make($order->number)])
    ->searchable([$order->number, $order->notes])
    ->searchPlaceholder('Search by order number or note')
    ->searchUsing(fn (Builder $query, string $search) => $query
        ->where('number', $search)
        ->orWhereLike('notes', "%{$search}%"));
```

Your function replaces the search over columns, so say in the placeholder what the box finds. To accept either of two conditions, use a method such as `orWhereLike`, as above. The resource's scope still applies.

If the panel has guests, their searches find nothing, since the function needs a user.

Pass the columns that your function reads to `searchable`. If a policy hides one of them from the user, the table searches the others in the default way instead.

Your own search only works with the default search mode.

## Testing the search

You may check that a search finds one order and leaves out another:

```php title="tests/Feature/OrderSearchTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its number', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $wanted = Order::query()->where('number', '10263')->firstOrFail();
    $other = Order::query()->where('number', '10264')->firstOrFail();
    actingAs($staff);

    $this->panel()->resource(OrderResource::class)
        ->search('10263')
        ->index()
        ->assertCanSeeTableRecords($wanted)
        ->assertCanNotSeeTableRecords($other);
});
```

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Extra fields | `searchable` | Search fields without a column, or a related record's fields. |
| Whole phrase | `withoutSplitSearchTerms` | Look for the typed text as one phrase. |
| Placeholder | `searchPlaceholder` | Change the text inside the search box. |
| Timing | `searchDebounce`, `searchOnBlur` | Change the delay, or wait for `Enter` or for the user to leave the box. |
| Mode | `searchMode` | Choose how the database finds matches. |
| Full text | `searchLanguage`, `searchVector` | Set the PostgreSQL language or read a stored search vector. |
| Engine | `searchEngine` | Search through Laravel's search engine. |
| Your own search | `searchUsing` | Write the query yourself. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Search | `searchable` | Include the column in the table's search box. |
| Own box | `searchableIndividually` | Give the column a search box of its own. |
| Main box | `withoutListSearch` | Keep the column out of the main search box. |
| Exact text | `withoutSearchFolding` | Tell capital letters and accents apart. |
