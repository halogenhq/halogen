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
