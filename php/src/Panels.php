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
            throw new LogicException("Two panels have the ID [{$panel->id}].");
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

    public function renderer(string $id): ?RendererBundle
    {
        return array_find($this->panels, fn (PanelDefinition $panel): bool => $panel->renderer?->id === $id)?->renderer;
    }
}
