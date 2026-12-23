<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\AssetModule;

/**
 * The names of the components that a page's props hold, which decide the modules that it loads first. The renderer reads
 * a later page the same way.
 *
 * @internal
 */
final class ShownComponents
{
    /** @var array<string, true> */
    private array $names = [];

    /** @param array<mixed> $props As the page's JSON has them. */
    public function __construct(private readonly string $page, array $props)
    {
        // The shared panel names what every page may show, of which a render hook's component names its own pages.
        $hooks = array_filter((array) data_get($props, 'panel.renderHooks'), fn (mixed $hook): bool => $this->isHere($hook, data_get($props, 'resource.slug')));
        $props['panel'] = $hooks;
        array_walk_recursive($props, function (mixed $value, int|string $name): void {
            if ($name === 'component' && is_string($value)) {
                $this->names[$value] = true;
            }
        });
    }

    private function isHere(mixed $hook, mixed $resource): bool
    {
        [$pages, $resources] = [(array) data_get($hook, 'pages'), (array) data_get($hook, 'resources')];

        return ($pages === [] || in_array($this->page, $pages, true)) && ($resources === [] || in_array($resource, $resources, true));
    }

    public function needs(AssetModule $module): bool
    {
        return in_array($this->page, $module->pages, true) || array_any($module->components, fn (string $name): bool => isset($this->names[$name]));
    }
}
