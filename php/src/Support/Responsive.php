<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Schema\ContainerSize;
use Halogen\Schema\Map;
use InvalidArgumentException;

/**
 * A count that follows the container's size.
 *
 * @internal
 */
final class Responsive
{
    private const int COLUMN_REM = 14;

    private const array SIZES_REM = [
        'xs' => 20, 'sm' => 24, 'md' => 28, 'lg' => 32, 'xl' => 36, '2xl' => 42, '3xl' => 48, '4xl' => 56, '5xl' => 64, '6xl' => 72, '7xl' => 80,
    ];

    /**
     * As many columns as fit the container, each at least 14rem wide, and all of them in the widest.
     *
     * @return Map<int>
     */
    public static function columns(int $columns): Map
    {
        $counts = ['default' => $shown = 1];
        foreach (self::SIZES_REM as $size => $rem) {
            $fits = $size === '7xl' ? $columns : min(intdiv($rem, self::COLUMN_REM), $columns);
            if ($fits > $shown) {
                $counts[$size] = $shown = $fits;
            }
        }

        return new Map($counts);
    }

    /**
     * @param  int|array<string, int>  $counts
     * @return Map<int>
     */
    public static function counts(int|array $counts): Map
    {
        $counts = is_int($counts) ? ['default' => $counts] : $counts;
        foreach (array_keys($counts) as $size) {
            if ($size !== 'default' && ContainerSize::tryFrom($size) === null) {
                throw new InvalidArgumentException("[{$size}] is no container size: use `default`, or one from `xs` to `7xl`.");
            }
        }

        return new Map($counts);
    }
}
