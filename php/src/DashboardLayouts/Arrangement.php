<?php

declare(strict_types=1);

namespace Halogen\DashboardLayouts;

/**
 * A user's layout against the widgets that the application declares, which change after it was stored. Those come in their
 * order, and one that is hidden by default is hidden.
 *
 * @internal
 */
final class Arrangement
{
    /**
     * @param  list<PlacedWidget>  $declared
     * @param  list<PlacedWidget>  $stored
     * @return list<PlacedWidget> Every declared widget, the shown ones in the user's order.
     */
    public static function of(array $declared, array $stored): array
    {
        $placed = self::known($declared, $stored);
        $names = array_column($placed, 'name');
        foreach ($declared as $index => $widget) {
            if (! in_array($widget->name, $names, true)) {
                $placed = self::insert($placed, $widget, array_slice($declared, 0, $index));
            }
        }

        return $placed;
    }

    /**
     * What a write stores. A widget that the user may not see is in none of the page's lists, and keeps its place.
     *
     * @param  list<PlacedWidget>  $declared
     * @param  list<string>  $denied
     * @param  list<PlacedWidget>  $stored
     * @param  list<PlacedWidget>  $sent
     * @return list<PlacedWidget>
     */
    public static function kept(array $declared, array $denied, array $stored, array $sent): array
    {
        $stored = self::known($declared, $stored);
        $widths = array_column($stored, 'columnSpan', 'name');
        $placed = [];
        foreach (self::known($declared, $sent) as $widget) {
            if (! in_array($widget->name, $denied, true)) {
                $placed[] = new PlacedWidget($widget->name, $widget->columnSpan ?? $widths[$widget->name] ?? null, $widget->isHidden);
            }
        }
        foreach ($stored as $index => $widget) {
            if (in_array($widget->name, $denied, true)) {
                $placed = self::insert($placed, $widget, array_slice($stored, 0, $index));
            }
        }

        return $placed;
    }

    /**
     * @param  list<PlacedWidget>  $declared
     * @param  list<PlacedWidget>  $widgets
     * @return list<PlacedWidget>
     */
    private static function known(array $declared, array $widgets): array
    {
        $names = array_column($declared, 'name');

        return array_values(array_filter($widgets, fn (PlacedWidget $widget): bool => in_array($widget->name, $names, true)));
    }

    /**
     * Places a shown widget after the last of those before it that shows, or first.
     *
     * @param  list<PlacedWidget>  $placed
     * @param  list<PlacedWidget>  $before
     * @return list<PlacedWidget>
     */
    private static function insert(array $placed, PlacedWidget $widget, array $before): array
    {
        if ($widget->isHidden) {
            return [...$placed, $widget];
        }
        $shown = array_map(fn (PlacedWidget $one): ?string => $one->isHidden ? null : $one->name, $placed);
        $at = 0;
        foreach (array_reverse($before) as $one) {
            $index = array_search($one->name, $shown, true);
            if ($index !== false) {
                $at = $index + 1;
                break;
            }
        }
        array_splice($placed, $at, 0, [$widget]);

        return $placed;
    }
}
