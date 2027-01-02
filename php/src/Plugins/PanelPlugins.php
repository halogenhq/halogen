<?php

declare(strict_types=1);

namespace Halogen\Plugins;

use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Plugin;
use Illuminate\Contracts\Container\Container;

/**
 * The plugins of a panel, and what each brought to it.
 *
 * @internal
 */
final class PanelPlugins
{
    /** @var array<string, Plugin> By ID. */
    public private(set) array $all = [];

    /** @var list<string> */
    public private(set) array $problems = [];

    /** The ID of the one that registers. */
    public private(set) ?string $current = null;

    /** @var array<class-string, true> The resources that a plugin brought. */
    public private(set) array $resources = [];

    /** @var array<string, ?string> Who set each setting that holds one value: a plugin, or null for the application. */
    private array $settings = [];

    public function add(Plugin $plugin, Panel $panel): void
    {
        [$id, $class, $built] = [$plugin->id(), $plugin::class, $plugin->schema()];
        $first = $this->all[$id] ?? null;
        $problem = match (true) {
            preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1 => "plugins(): the ID [{$id}] of {$class} isn't in kebab case, such as `redirects`.",
            $first !== null && $first::class === $class => "plugins(): [{$id}] is added twice. Add it once.",
            $first !== null => 'plugins(): '.$first::class." and {$class} have the ID [{$id}]. Keep one of them.",
            $built !== Panel::SCHEMA => "plugins(): [{$id}] was built for version {$built} of the schema, and this Halogen draws version ".Panel::SCHEMA.'. '.($built < Panel::SCHEMA ? 'Update the plugin.' : 'Update Halogen, or take an earlier release of the plugin.'),
            default => null,
        };
        if ($problem !== null) {
            $this->problems[] = $problem;

            return;
        }
        $this->all[$id] = $plugin;
        $outer = $this->current;
        $this->current = $id;
        try {
            $plugin->register($panel);
        } finally {
            $this->current = $outer;
        }
    }

    /** @param list<class-string> $resources */
    public function offers(array $resources): void
    {
        if ($this->current !== null) {
            $this->resources += array_fill_keys($resources, true);
        }
    }

    /** One value has one owner. The application may change its own. */
    public function sets(string $setting): void
    {
        if (! array_key_exists($setting, $this->settings)) {
            $this->settings[$setting] = $this->current;

            return;
        }
        $first = $this->settings[$setting];
        if ($first !== $this->current) {
            $by = $this->current ?? $first;
            $other = $this->current === null || $first === null ? 'the panel' : "[{$first}]";
            $this->problems[] = "plugins(): [{$by}] sets ".self::written($setting).", which {$other} sets too. Keep one of them.";
        }
    }

    /** Whether the application itself called the setting, rather than a plugin. */
    public function isSetByHost(string $setting): bool
    {
        return array_key_exists($setting, $this->settings) && $this->settings[$setting] === null;
    }

    /** Who enters the panel, and how they prove who they are, is the application's alone. */
    public function hostSets(string $setting): void
    {
        $this->settings[$setting] ??= $this->current;
        if ($this->current !== null) {
            $this->problems[] = "plugins(): [{$this->current}] sets ".self::written($setting).', which only the application may. Ask for it in the plugin\'s documentation.';
        }
    }

    private static function written(string $setting): string
    {
        return str_ends_with($setting, ')') ? $setting : "{$setting}()";
    }

    /**
     * Lets the plugins' own classes take them in their constructors, and nothing of another panel's.
     *
     * @param  list<PanelDefinition>  $others
     */
    public function bind(Container $container, array $others): void
    {
        foreach ($others as $other) {
            foreach ($other->plugins->all as $plugin) {
                $container->forgetInstance($plugin::class);
            }
        }
        foreach ($this->all as $plugin) {
            $container->instance($plugin::class, $plugin);
        }
    }
}
