<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** @extends RelatedValue<Article, int|null> */
final class Quota extends RelatedValue
{
    public function cast(): string
    {
        return 'integer';
    }

    public function load(Collection $records): iterable
    {
        return array_map(fn (array $values): int => (int) $values[0], Extra::of($records, 'quota'));
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = Extra::of(new Collection([$record]), 'quota')[$record->id][0] ?? null;
        $old = $held === null ? null : (int) $held;
        Extra::put($record, 'quota', $value === null ? [] : [(string) $value]);

        return $old === $value ? null : new Change($old, $value);
    }
}
