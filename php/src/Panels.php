<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Container\Attributes\Singleton;
use LogicException;

/** @internal */
#[Singleton]
final class Panels
{
    /** @var array<string, PanelDefinition> */
    private array $panels = [];

    public function add(PanelDefinition $panel): void
    {
        if (isset($this->panels[$panel->id])) {
            throw new LogicException("Two panels have the ID [{$panel->id}]. Give each its own in `Panel::make()`.");
        }
        $other = array_find($this->panels, fn (PanelDefinition $other): bool => $other->address() === $panel->address());
        if ($other !== null) {
            throw new LogicException("The panels [{$other->id}] and [{$panel->id}] have the same address [{$panel->address()}]. Give one another `path()`, or a `domain()`.");
        }
        $this->panels[$panel->id] = $panel;
    }

    public function get(string $id): PanelDefinition
    {
        return $this->panels[$id] ?? throw new LogicException("No panel has the ID [{$id}]. Is its provider in `bootstrap/providers.php`?");
    }

    /** @return list<PanelDefinition> */
    public function all(): array
    {
        return array_values($this->panels);
    }

    /** @return list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>|null What a panel's icon set draws under the name. */
    public function drawing(string $name): ?array
    {
        foreach ($this->panels as $panel) {
            foreach ($panel->look->iconSets as $set) {
                $drawing = $set->drawing($name);
                if ($drawing !== null) {
                    return $drawing;
                }
            }
        }

        return null;
    }

    public function renderer(string $id): ?RendererBundle
    {
        return array_find($this->panels, fn (PanelDefinition $panel): bool => $panel->renderer?->id === $id)?->renderer;
    }
}
