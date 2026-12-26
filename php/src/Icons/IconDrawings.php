<?php

declare(strict_types=1);

namespace Halogen\Icons;

use Halogen\Panels;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconElement;
use Halogen\Schema\IconOptions;
use Halogen\Schema\Map;
use Halogen\Schema\WireObject;
use Halogen\Support\JsonFiles;
use stdClass;

/**
 * Lucide's drawings, from the copy of its `icon-nodes.json` that the package ships.
 *
 * @internal
 */
final class IconDrawings
{
    public const string FILE = __DIR__.'/../../resources/icon-nodes.json';

    private const int PER_PAGE = 120;

    /** @return Map<list<IconElement>>|null Null where the value names no icon. */
    public static function of(mixed $value): ?Map
    {
        $icon = is_string($value) ? self::icon($value) : ($value instanceof Icon ? $value : null);

        return $icon === null ? null : self::named([$icon]);
    }

    /** The icon of a name on the wire, such as `house` or `custom:shop-icons-mark`. */
    public static function icon(string $name): Icon|CustomIcon|null
    {
        return str_starts_with($name, 'custom:') ? new CustomIcon(substr($name, strlen('custom:'))) : Icon::tryFrom($name);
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
     * The icons that a decoded response names and draws nowhere, though Lucide or an icon set has their drawings. An
     * icon is a property named `icon` or `..Icon`, or a value of a map named `icons`.
     *
     * @return list<string>
     */
    public static function undrawn(mixed $response): array
    {
        $names = $drawn = [];
        self::read($response, $names, $drawn);
        $undrawn = array_filter(array_map(self::icon(...), array_values(array_diff(array_unique($names), $drawn))));
        $undrawn = array_keys(self::named(array_values($undrawn))->entries ?? []);
        sort($undrawn);

        return array_map(strval(...), $undrawn);
    }

    /**
     * @param  list<string>  $names
     * @param  list<string>  $drawn
     */
    private static function read(mixed $value, array &$names, array &$drawn): void
    {
        foreach ($value instanceof stdClass || is_array($value) ? (array) $value : [] as $name => $held) {
            $name = (string) $name;
            $children = $held instanceof stdClass ? (array) $held : [];
            if (is_string($held) && ($name === 'icon' || str_ends_with($name, 'Icon'))) {
                $names[] = $held;
            } elseif ($name === 'icons' && $children !== []) {
                $names = [...$names, ...array_values(array_filter($children, is_string(...)))];
            } elseif ($name === 'iconNodes' || $name === 'recordIconNodes') {
                $drawn = [...$drawn, ...array_map(strval(...), array_keys($children))];
            } elseif ($name === 'optionLabels') {
                foreach ($children as $label) {
                    $drawn = [...$drawn, ...array_map(strval(...), array_keys($label instanceof stdClass ? (array) $label : []))];
                }
            } else {
                self::read($held, $names, $drawn);
            }
        }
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

        return new IconOptions(self::named($icons) ?? new Map, $icons, count($found));
    }

    /** @param array<string, Icon|CustomIcon> $icons */
    private static function collect(mixed $value, array &$icons): void
    {
        if ($value instanceof Icon || $value instanceof CustomIcon) {
            $icons[self::name($value)] = $value;

            return;
        }
        foreach ($value instanceof WireObject || is_array($value) ? (array) $value : ($value instanceof Map ? $value->entries : []) as $held) {
            self::collect($held, $icons);
        }
    }

    /**
     * @param  list<Icon|CustomIcon>  $icons  One of the host's that no set draws is left to the browser's registry.
     * @return Map<list<IconElement>>|null Null where none is drawn.
     */
    private static function named(array $icons): ?Map
    {
        $named = [];
        foreach ($icons as $icon) {
            $drawing = $icon instanceof CustomIcon ? app(Panels::class)->drawing($icon->name) : self::drawings()[$icon->value] ?? null;
            if ($drawing !== null) {
                $named[self::name($icon)] = array_map(fn (array $element): IconElement => new IconElement($element[0], new Map($element[1])), $drawing);
            }
        }

        return $named === [] ? null : new Map($named);
    }

    private static function name(Icon|CustomIcon $icon): string
    {
        return $icon instanceof Icon ? $icon->value : $icon->jsonSerialize();
    }

    /** @return array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>> */
    private static function drawings(): array
    {
        /** @var array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>> */
        return is_file(self::FILE) ? app(JsonFiles::class)->read(self::FILE) : [];
    }
}
