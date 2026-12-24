<?php

declare(strict_types=1);

namespace Docs\RelatedValues\Options;

// #region forms/checkbox-list/related
use App\Models\Product;
use App\Models\Tag;
use App\Models\User;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * A product's tags by slug, which its `product_tag` rows hold. Only an admin adds the On sale tag.
 *
 * @extends RelatedValue<Product, array<int, string>>
 *
 * @implements OffersOptions<Product>
 */
final class TagSlugs extends RelatedValue implements OffersOptions
{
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

    public function options(?Model $record): Options
    {
        $user = Auth::user();
        $isAdmin = $user instanceof User && $user->isAdmin();

        return Options::make(Tag::query()->orderBy('name')->get()->map(function (Tag $tag) use ($isAdmin): Option {
            $option = Option::make($tag->slug, $tag->name);

            return $tag->slug === 'sale' && ! $isAdmin
                ? $option->description('Only an admin adds this tag.')->disabled()
                : $option;
        })->all());
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $record->tags()->sync(Tag::query()->whereIn('slug', $value)->get());

        return null;
    }
}
// #endregion forms/checkbox-list/related
