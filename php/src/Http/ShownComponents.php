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
        // The shared panel names what every page may show.
        unset($props['panel']);
        array_walk_recursive($props, function (mixed $value, int|string $name): void {
            if ($name === 'component' && is_string($value)) {
                $this->names[$value] = true;
            }
        });
    }

    public function needs(AssetModule $module): bool
    {
        return in_array($this->page, $module->pages, true) || array_any($module->components, fn (string $name): bool => isset($this->names[$name]));
    }
}
