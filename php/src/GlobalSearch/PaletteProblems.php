<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Container\Container;

/** @internal */
final class PaletteProblems
{
    /** @return list<string> */
    public static function of(PanelDefinition $panel, Container $container): array
    {
        $settings = $panel->globalSearch;
        $problems = $settings->isDisabled && $settings->providers !== [] ? ['globalSearchProviders() search in a panel that is withoutGlobalSearch(): drop one of the two.'] : [];
        $ids = [];
        foreach ($settings->providers as $class) {
            /** @var GlobalSearchProvider $provider */
            $provider = $container->make($class);
            $id = $provider->id();
            if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1) {
                $problems[] = "{$class} has the ID [{$id}], which isn't in kebab case.";
            }
            if (isset($ids[$id])) {
                $problems[] = "{$class} and {$ids[$id]} both have the ID [{$id}]. Give each its own.";
            }
            $ids[$id] = $class;
        }

        return $problems;
    }
}
