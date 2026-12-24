<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

use App\Models\Product;
use App\Models\Tag;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\ImportsValue;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/**
 * A product's tags by slug, which its `product_tag` rows hold.
 *
 * @extends RelatedValue<Product, array<int, string>>
 *
 * @implements ImportsValue<array<int, string>>
 */
final class TagSlugs extends RelatedValue implements ImportsValue, SearchesOptions
{
    public function __construct(private readonly int $limit) {}

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        foreach ($records->load('tags') as $product) {
            yield $product->id => $product->tags->map(fn (Tag $tag): string => $tag->slug)->all();
        }
    }

    // #region extending/custom-components/related-check
    public function check(?Model $record, mixed $value, Check $check): void
    {
        $errors = [];
        if (count($value) > $this->limit) {
            $errors[$check->field] = "Choose up to {$this->limit} tags.";
        }
        $known = Tag::query()->whereIn('slug', $value)->pluck('slug');
        foreach ($value as $place => $slug) {
            if (! $known->contains($slug)) {
                $errors["{$check->field}.{$place}"] = "This tag doesn't exist.";
            }
        }
        if ($errors !== []) {
            throw ValidationException::withMessages($errors);
        }
    }
    // #endregion extending/custom-components/related-check

    // #region extending/custom-components/related-version
    public function version(mixed $value): mixed
    {
        sort($value);

        return $value;
    }
    // #endregion extending/custom-components/related-version

    // #region extending/custom-components/related-problems
    public function problems(): array
    {
        return $this->limit === 0 ? ['the tag limit is 0, so nobody could add a tag'] : [];
    }
    // #endregion extending/custom-components/related-problems

    // #region extending/custom-components/related-search
    public function search(string $search): array
    {
        /** @var array<string> */
        return Tag::query()
            ->whereLike('name', "%{$search}%")
            ->orderBy('name')
            ->limit(20)
            ->pluck('name', 'slug')
            ->all();
    }

    public function labels(array $values): array
    {
        /** @var array<string> */
        return Tag::query()->whereIn('slug', $values)->pluck('name', 'slug')->all();
    }
    // #endregion extending/custom-components/related-search

    // #region extending/custom-components/related-save
    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $before = $record->tags()->orderBy('name')->pluck('name')->all();
        $tags = Tag::query()->whereIn('slug', $value)->orderBy('name')->get();
        $record->tags()->sync($tags);
        $after = $tags->pluck('name')->all();

        return $save->created || $before === $after ? null : new Change($before, $after);
    }
    // #endregion extending/custom-components/related-save

    // #region extending/custom-components/related-replicate
    public function replicate(Model $source, Model $copy, Save $save): void
    {
        $copy->tags()->sync($source->tags()->get());
    }
    // #endregion extending/custom-components/related-replicate

    // #region extending/custom-components/related-import
    public function import(string $cell, Check $check): array
    {
        return array_values(array_filter(array_map(trim(...), explode(',', $cell))));
    }
    // #endregion extending/custom-components/related-import
}
