<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * JSON whose objects have no order of their own: MySQL keeps their members in another than they were written in. A list
 * has one.
 *
 * @internal
 */
final class JsonOrder
{
    public static function same(mixed $one, mixed $other): bool
    {
        return self::sorted($one) === self::sorted($other);
    }

    /** The value with the members of each object by name. */
    public static function sorted(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        if (! array_is_list($value)) {
            ksort($value, SORT_STRING);
        }

        return array_map(self::sorted(...), $value);
    }
}
