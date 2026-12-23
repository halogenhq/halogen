<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * The keys of tabs or steps, and the one that opens first.
 *
 * @internal
 */
final class Position
{
    /**
     * @param  list<string>  $keys
     * @return list<string>
     */
    public static function problems(string $layout, string $pane, array $keys, int $position, string $setter): array
    {
        $twice = array_keys(array_filter(array_count_values($keys), fn (int $count): bool => $count > 1));

        return array_keys(array_filter([
            "{$layout} has no {$pane}." => $keys === [],
            "{$layout} has a {$pane} without a letter or a digit in its label: give it a `key()`." => in_array('', $keys, true),
            "{$layout} has two {$pane}s with the key [".implode('], [', $twice).']: give one a `key()`.' => $twice !== [] && $twice !== [''],
            "{$layout} opens at the {$pane} {$position}, and has ".count($keys).": give `{$setter}` a position from 1." => $keys !== [] && ! isset($keys[$position - 1]),
        ]));
    }
}
