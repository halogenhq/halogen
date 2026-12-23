<?php

declare(strict_types=1);

namespace Halogen\Icons;

use Halogen\Schema\Icon;
use Halogen\Schema\IconElement;
use Halogen\Schema\IconOptions;
use Halogen\Schema\Map;
use Halogen\Schema\WireObject;

/**
 * Lucide's drawings, from the copy of its `icon-nodes.json` that the package ships.
 *
 * @internal
 */
final class IconDrawings
{
    public const string FILE = __DIR__.'/../../resources/icon-nodes.json';

    private const int PER_PAGE = 120;

    /** @var array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>>|null */
    private static ?array $drawings = null;

    /** @return Map<list<IconElement>>|null Null where the value names no icon. */
    public static function of(mixed $value): ?Map
    {
        $icon = $value instanceof Icon ? $value : (is_string($value) ? Icon::tryFrom($value) : null);

        return $icon === null ? null : self::named([$icon]);
    }

    /**
     * The drawings of the icons that what a response holds names, since the browser draws no other.
     *
     * @return Map<list<IconElement>>|null Null where it names none.
     */
    public static function in(mixed ...$values): ?Map
    {
        $icons = [];
        foreach ($values as $value) {
            self::collect($value, $icons);
        }

        return $icons === [] ? null : self::named(array_values($icons));
    }

    /**
     * A page of the icons that match the search, the closest names first.
     *
     * @param  list<Icon>  $offered  Every icon, where it is empty.
     */
    public static function options(array $offered, string $search, int $page): IconOptions
    {
        $names = array_map(fn (Icon $icon): string => $icon->value, $offered === [] ? Icon::cases() : $offered);
        $found = IconSearch::find($names, $search);
        $icons = array_map(Icon::from(...), array_slice($found, (min($page, count($found) + 1) - 1) * self::PER_PAGE, self::PER_PAGE));

        return new IconOptions(self::named($icons), $icons, count($found));
    }

    /** @param array<string, Icon> $icons */
    private static function collect(mixed $value, array &$icons): void
    {
        if ($value instanceof Icon) {
            $icons[$value->value] = $value;

            return;
        }
        foreach ($value instanceof WireObject || is_array($value) ? (array) $value : ($value instanceof Map ? $value->entries : []) as $held) {
            self::collect($held, $icons);
        }
    }

    /**
     * @param  list<Icon>  $icons
     * @return Map<list<IconElement>>
     */
    private static function named(array $icons): Map
    {
        $drawings = $icons === [] ? [] : self::drawings();
        $named = [];
        foreach ($icons as $icon) {
            if (isset($drawings[$icon->value])) {
                $named[$icon->value] = array_map(fn (array $element): IconElement => new IconElement($element[0], new Map($element[1])), $drawings[$icon->value]);
            }
        }

        return new Map($named);
    }

    /** @return array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>> */
    private static function drawings(): array
    {
        if (self::$drawings === null) {
            /** @var array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>> $drawings */
            $drawings = is_file(self::FILE) ? json_decode((string) file_get_contents(self::FILE), true, flags: JSON_THROW_ON_ERROR) : [];
            self::$drawings = $drawings;
        }

        return self::$drawings;
    }
}
