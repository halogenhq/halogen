<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** @extends RelatedValue<Festival, int|null> */
final class Allowance extends RelatedValue
{
    /** @var array<array-key, int|null> What another service keeps, by the festival's key. */
    public static array $kept = [];

    public function cast(): string
    {
        return 'integer';
    }

    public function load(Collection $records): iterable
    {
        return self::$kept;
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $old = self::$kept[$record->id] ?? null;
        self::$kept[$record->id] = $value;

        return $old === $value ? null : new Change($old, $value);
    }
}
