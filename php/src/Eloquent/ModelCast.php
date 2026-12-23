<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use BackedEnum;
use Illuminate\Database\Eloquent\Model;
use ReflectionEnum;

/** @internal */
final class ModelCast
{
    /** What the model casts a column to, which for its timestamps no `casts()` says. */
    public static function of(Model $model, string $column): ?string
    {
        $cast = $model->getCasts()[$column] ?? null;

        return is_string($cast) ? $cast : (in_array($column, $model->getDates(), true) ? 'datetime' : null);
    }

    /** Whether the model gives the value as a date rather than as digits. */
    public static function isDate(?string $cast): bool
    {
        return $cast !== null && in_array(
            strtolower(explode(':', $cast)[0]),
            ['date', 'datetime', 'immutable_date', 'immutable_datetime', 'custom_datetime', 'immutable_custom_datetime'],
            true,
        );
    }

    public static function isIntegerEnum(string $cast): bool
    {
        return is_a($cast, BackedEnum::class, true) && (string) (new ReflectionEnum($cast))->getBackingType() === 'int';
    }

    public static function isDay(?string $cast): bool
    {
        return $cast !== null && in_array(strtolower(explode(':', $cast)[0]), ['date', 'immutable_date'], true);
    }
}
