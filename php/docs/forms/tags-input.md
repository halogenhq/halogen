# Tags Input

Let your team type a list of short words, such as labels or keywords.

## Introduction

A tags input lets your team type several short values into one field. Each value becomes a tag:

```php title="app/Admin/CustomerResource.php" preview="A Tags input holding the tags wholesale and vip."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TagsInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TagsInput::make($customer->tags),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
```

The tags are saved as a JSON list. In your model, cast the column to `array`.

Your team presses Enter to add a tag. If they leave the input with some text still in it, that text becomes a tag as well. The input skips a tag that is already in the list.

If each tag is a record that your team chooses by its title, use a [relationship select](relationship-select.md). The [Tags plugin](https://halogenhq.dev/plugins/tags) uses this input for the tags of Spatie's laravel-tags.

Like every field, a tags input has methods for its [label, help and required mark](fields.md).

## Saving the tags as text

If you keep the tags in a text column, you may join them with a separator. Pass it to `TagsInput::separated`:

```php title="app/Admin/ProductResource.php" preview="A Keywords input holding over-ear, noise cancelling, bluetooth and travel."
use Halogen\Form\TagsInput;

TagsInput::separated($product->keywords, ',')
    ->nullable()
    ->helperText('Words shoppers search for, such as "earbuds".'),
```

The column then holds text such as `over-ear,bluetooth`. If there are no tags, Halogen saves `null` when you call the `nullable` method.

Typing the separator also adds a tag, so a tag can't contain it. If yours might, save a JSON list instead. The separator can't be empty or only spaces, or the panel doesn't start.

## Suggesting tags

You may offer the tags that your team uses most with the `suggestions` method:

```php title="app/Admin/CustomerResource.php" preview="An open Tags input suggesting wholesale, vip and press."
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press'),
```

Your team may still type any other tag. If someone types a suggested tag with other capitals, such as `VIP`, the input adds it as you wrote it.

## Taking only suggested tags

If your team shouldn't add other tags, call the `withoutNewTags` method:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press')->withoutNewTags(),
```

While someone types a tag that you don't suggest, the list says that nothing matches, and Enter adds nothing. The server checks each tag again when the form is saved. A record keeps the tags that it already has, even if you don't suggest them.

The input needs `suggestions` or [a search of your own](#store-related-values), or the panel doesn't start.

### Letting some users add a tag

Sometimes only a few people should add a tag. You may name the ability that decides using `newTagsFor`:

```php title="app/Admin/CustomerResource.php"
use App\Models\Tag;

TagsInput::make($customer->tags)->suggestions('wholesale', 'vip', 'press')->newTagsFor('create', Tag::class),
```

The second argument is the model whose policy has the ability. Leave it out to ask the policy of the record's own model. In this example, an admin may add any tag, and everyone else chooses from the three.

### Changing the message

You may replace the message that shows when nothing matches using `emptyMessage`:

```php title="app/Admin/CustomerResource.php"
TagsInput::make($customer->tags)
    ->suggestions('wholesale', 'vip', 'press')
    ->withoutNewTags()
    ->emptyMessage('No such tag. Ask an admin to add it.'),
```

Someone who may add a tag never sees this message.

## Setting the default tags

You may start the create page with some tags using the `default` method:

```php title="app/Admin/CustomerResource.php" preview="A Tags input that starts with wholesale."
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->default('wholesale'),
```

If the tags depend on who is creating the record, pass a function to [`defaultUsing`](fields.md#setting-a-default).

## Adding a tag with other keys

Some people separate tags with a comma or a space. You may let those keys add a tag using `splitKeys`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TagsInput;
use Halogen\Schema\SplitKey;

TagsInput::make($customer->tags)->splitKeys(SplitKey::Comma, SplitKey::Space),
```

You may choose from a comma, a semicolon, a space and Tab. Enter always works. If you include a space, nobody can type a tag of two words.

## Changing how the tags look

You may show some text before each tag using `tagPrefix`:

```php title="app/Admin/CustomerResource.php" preview="The tags wholesale and vip, each with a hash before it."
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->tagPrefix('#'),
```

To show text after each tag, use `tagSuffix`:

```php title="app/Admin/CustomerResource.php" preview="The tags wholesale and vip, each followed by the word customer."
TagsInput::make($customer->tags)->tagSuffix(' customer'),
```

This text is only for display. The saved tag is still `wholesale`.

By default, the tags are gray. You may choose another color using the `color` method:

```php title="app/Admin/CustomerResource.php" preview="The tags wholesale and vip in light blue."
use Halogen\Schema\Color;

TagsInput::make($customer->tags)->color(Color::Info),
```

## Checking the tags

### Limiting the number of tags

You may set the lowest and highest number of tags using `minItems` and `maxItems`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->minItems(1)->maxItems(5),
```

Once the field holds the highest number, the input adds no more. If someone removes every tag, `minItems(1)` refuses the empty list. To mark the field as required too, use `required`.

### Checking each tag

You may check every tag with the same validation rules using the `tagRules` method. These tags may only have letters, numbers, dashes and underscores, up to 20 characters:

```php title="app/Admin/CustomerResource.php"
TagsInput::make($customer->tags)->tagRules(['alpha_dash', 'max:20']),
```

### Accepting very long lists

By default, the server refuses more than 500 tags in one field. You may change this number using `maxItemsForProcessing`:

```php title="app/Admin/CustomerResource.php"
TagsInput::make($customer->tags)->maxItemsForProcessing(1000),
```

## Cleaning the tags

If people type characters that you don't want to save, you may remove them using `stripCharacters`. Here `#vip` is saved as `vip`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->stripCharacters('#'),
```

The input always trims the spaces around a tag that someone types. By default, the server trims each tag too, unless your [panel's defaults](fields.md#setting-panel-defaults) turn this off. You may decide it for one field using `trim` or `withoutTrim`, as on a [text input](text-input.md#cleaning-text-before-validation).

## Reordering tags

Tags are saved in the order they appear. You may let your team change that order using the `reorderable` method, which adds a handle and two arrow buttons to each tag:

```php title="app/Admin/CustomerResource.php" preview="The tags wholesale and vip, each with a handle and two arrow buttons."
use Halogen\Form\TagsInput;

TagsInput::make($customer->tags)->reorderable(),
```

The handles also work from the keyboard. Press Space to pick up a tag, move it with the arrow keys and press Space again.

You may leave out the arrow buttons using `withoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters:

```php title="app/Admin/CustomerResource.php" preview="The tags wholesale and vip, each with a handle to drag it by."
TagsInput::make($customer->tags)->reorderable()->withoutReorderingButtons(),
```

## Loading and saving the tags yourself

Sometimes no column holds the tags. For example, they may be rows of a table that several models share. You may then write a [related value](../customization/custom-components.md#storing-a-value-in-another-table), which loads the tags of each record, searches them and saves them.

Extend `RelatedValue`, and implement the `SearchesOptions` interface to suggest tags from its `search` method. Then pass a name and your value to `TagsInput::related`:

```php title="app/Admin/TagNames.php"
use App\Models\Product;
use App\Models\Tag;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * A product's tags by name, which its `product_tag` rows hold.
 *
 * @extends RelatedValue<Product, array<int, string>>
 */
final class TagNames extends RelatedValue implements SearchesOptions
{
    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        foreach ($records->load('tags') as $product) {
            yield $product->id => $product->tags->map(fn (Tag $tag): string => $tag->name)->all();
        }
    }

    public function search(string $search): array
    {
        /** @var array<string> */
        return Tag::query()
            ->whereLike('name', "%{$search}%")
            ->orderBy('name')
            ->limit(20)
            ->pluck('name', 'name')
            ->all();
    }

    public function labels(array $values): array
    {
        /** @var array<string> */
        return Tag::query()->whereIn('name', $values)->pluck('name', 'name')->all();
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $record->tags()->sync(array_map(fn (string $name): int => Tag::query()->where('name', $name)->orWhere('slug', Str::slug($name))
            ->firstOr(fn (): Tag => Tag::query()->forceCreate(['name' => $name, 'slug' => Str::slug($name)]))->id, $value));

        return null;
    }
}
```

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TagsInput;

TagsInput::related($product->input('tag_names'), new TagNames),
```

The value of each option is the tag. The input doesn't show the option's label.

`save` receives every tag in the input, in order. Here it creates the tags that don't exist. Halogen saves them in the same transaction as the record, so a failure undoes both.

If you also call `withoutNewTags` or `newTagsFor`, the server passes each tag that the record doesn't have to `labels`. It refuses the ones that aren't in the answer.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow, you may wait longer using the `searchDebounce` method:

```php title="app/Admin/ProductResource.php"
TagsInput::related($product->input('tag_names'), new TagNames)->searchDebounce(500),
```

## Available methods

A tags input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Tags | `TagsInput::make` | Edit a list of short values. |
| Text column | `TagsInput::separated` | Join the tags with a separator. |
| Custom storage | `TagsInput::related` | Load, search and save the tags in your own code. |
| Suggestions | `suggestions` | Offer tags without limiting the choices. |
| Other tags | `withoutNewTags`, `newTagsFor` | Take only suggested tags, from everyone or from those without an ability. |
| Empty message | `emptyMessage` | Change the text that shows when nothing matches. |
| Search delay | `searchDebounce` | Wait longer before a search. |
| Keys | `splitKeys` | Add a tag with other keys besides Enter. |
| Text | `tagPrefix`, `tagSuffix` | Show text before or after each tag. |
| Color | `color` | Color the tags. |
| Count | `minItems`, `maxItems` | Limit the number of tags. |
| Rules | `tagRules` | Check each tag. |
| Request limit | `maxItemsForProcessing` | Change the limit of 500. |
| Cleaning | `stripCharacters`, `trim`, `withoutTrim` | Remove characters or surrounding spaces. |
| Order | `reorderable`, `withoutReorderingButtons` | Move the tags, or by their handles alone. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |
