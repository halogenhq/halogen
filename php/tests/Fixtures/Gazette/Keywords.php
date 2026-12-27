<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @extends RelatedValue<Article, list<string>> */
final class Keywords extends RelatedValue implements SearchesOptions
{
    private const array KNOWN = ['Bridges' => 'Bridges', 'Boats' => 'Boats'];

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return Extra::of($records, 'keyword');
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $old = Extra::of(new Collection([$record]), 'keyword')[$record->id] ?? [];
        Extra::put($record, 'keyword', $value);

        return $old === $value ? null : new Change($old, $value);
    }

    public function search(string $search): array
    {
        return array_filter(self::KNOWN, fn (string $keyword): bool => Str::contains($keyword, $search, true));
    }

    public function labels(array $values): array
    {
        return array_intersect_key(self::KNOWN, array_flip($values));
    }
}
