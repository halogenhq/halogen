<?php

declare(strict_types=1);

namespace Halogen\Support;

use InvalidArgumentException;
use Stringable;

/**
 * A key as the wire holds it.
 *
 * @internal
 */
final class RecordKey
{
    // The integers that JavaScript reads exactly.
    private const int EXACT = 2 ** 53 - 1;

    public static function of(mixed $key): int|string
    {
        return match (true) {
            is_int($key) && abs($key) <= self::EXACT => $key,
            is_int($key), is_string($key), $key instanceof Stringable => (string) $key,
            default => throw new InvalidArgumentException('A record has no key, or one that is neither a number nor text.'),
        };
    }
}
