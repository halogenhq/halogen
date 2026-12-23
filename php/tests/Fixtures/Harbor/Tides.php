<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Illuminate\Database\Eloquent\Collection;

/** What a tide gauge holds of each pier. */
final class Tides
{
    /** @var list<list<int|string>> The keys of each call. */
    public static array $asked = [];

    /**
     * @param  Collection<int, Pier>  $piers
     * @return array<int, list<float>>
     */
    public static function of(Collection $piers): array
    {
        self::$asked[] = array_values($piers->modelKeys());

        return $piers->where('name', '!=', 'Dry')->mapWithKeys(fn (Pier $pier): array => [$pier->id => [1.5, 0.5, 2]])->all();
    }
}
