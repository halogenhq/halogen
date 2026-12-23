<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use Halogen\Resource;
use Halogen\Schema\CustomColor;
use SplObjectStorage;
use UnitEnum;

/**
 * The colors of the host's own that a declaration names.
 *
 * @internal
 */
final class CustomColors
{
    /** @return list<string> */
    public static function in(object $declared): array
    {
        /** @var SplObjectStorage<object, null> $seen */
        $seen = new SplObjectStorage;
        $names = [];
        self::collect($declared, $seen, $names);

        return array_keys($names);
    }

    /**
     * @param  SplObjectStorage<object, null>  $seen
     * @param  array<string, true>  $names
     */
    private static function collect(mixed $value, SplObjectStorage $seen, array &$names): void
    {
        if ($value instanceof CustomColor) {
            $names[$value->name] = true;

            return;
        }
        if (is_object($value)) {
            // What isn't a builder holds the application, such as its container.
            if (! str_starts_with($value::class, 'Halogen\\') || $value instanceof UnitEnum || $value instanceof Resource || $seen->contains($value)) {
                return;
            }
            $seen->attach($value);
        } elseif (! is_array($value)) {
            return;
        }
        foreach ((array) $value as $held) {
            self::collect($held, $seen, $names);
        }
    }
}
