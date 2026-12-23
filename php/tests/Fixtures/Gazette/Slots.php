<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * @extends RelatedValue<Article, list<string>>
 *
 * @implements OffersOptions<Article>
 */
final class Slots extends RelatedValue implements OffersOptions
{
    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return Extra::of($records, 'slot');
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $old = Extra::of(new Collection([$record]), 'slot')[$record->id] ?? [];
        Extra::put($record, 'slot', $value);

        return $old === $value ? null : new Change($old, $value);
    }

    public function options(?Model $record): Options
    {
        $user = Auth::user();
        $front = Option::make('front', 'Front page');

        return Options::make([$user instanceof Editor && $user->role === 'chief' ? $front : $front->description('The chief gives it.')->disabled()])
            ->group('Inside', ['left' => 'Left', 'right' => $record === null ? 'Right' : "Right of {$record->title}"]);
    }
}
