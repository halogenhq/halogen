<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * What a refusal says that it takes instead.
 *
 * @internal
 */
final class Offered
{
    // A program reads a longer list in the resource's description.
    private const int MOST_VALUES = 20;

    /** @param array<string> $names */
    public static function names(string $kind, array $names): string
    {
        return $names === [] ? " There are no {$kind}." : self::listed($kind, $names);
    }

    /** @param array<string> $values Those of a filter, or none for one that takes others too. */
    public static function values(array $values): string
    {
        return $values === [] || count($values) > self::MOST_VALUES ? '' : self::listed('values', $values);
    }

    /** @param array<string> $names */
    private static function listed(string $kind, array $names): string
    {
        return " The {$kind} are `".implode('`, `', $names).'`.';
    }
}
