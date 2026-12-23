<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use BackedEnum;
use Illuminate\Database\Eloquent\Casts\AsEnumArrayObject;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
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

    /**
     * The enum of a column's cases, or of those in its list.
     *
     * @return class-string<BackedEnum>|null
     */
    public static function enum(?string $cast): ?string
    {
        $class = Str::before((string) $cast, ':');
        $enum = is_a($class, AsEnumCollection::class, true) || is_a($class, AsEnumArrayObject::class, true) ? Str::after((string) $cast, ':') : $class;

        return is_a($enum, BackedEnum::class, true) ? $enum : null;
    }

    /** Whether the model gives the value as PHP's rather than as the text that JSON is. A class of the host's own may. */
    public static function isJson(?string $cast): bool
    {
        return $cast !== null && in_array(ValueKind::ofCast($cast), [ValueKind::Json, null], true);
    }

    public static function isInteger(?string $cast): bool
    {
        return in_array(strtolower((string) $cast), ['int', 'integer'], true);
    }

    public static function isDay(?string $cast): bool
    {
        return $cast !== null && in_array(strtolower(explode(':', $cast)[0]), ['date', 'immutable_date'], true);
    }
}
