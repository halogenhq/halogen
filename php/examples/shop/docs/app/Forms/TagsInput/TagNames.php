<?php

declare(strict_types=1);

namespace Docs\Forms\TagsInput;

// #region forms/tags-input/related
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
// #endregion forms/tags-input/related
