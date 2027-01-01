<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Container\Attributes\Singleton;
use LogicException;

/** The plugin as each panel added it, for the jobs, which run outside every panel. */
#[Singleton]
final class Installed
{
    /** @var list<array{bool, Webhooks}> Each with whether its panel has tenants. */
    private array $panels = [];

    /** @var array<string, true> */
    private array $events = [];

    public function add(bool $hasTenants, Webhooks $plugin): void
    {
        $this->panels[] = [$hasTenants, $plugin];
    }

    /** Whether nobody listens to the event yet. Two panels that declare it send it once. */
    public function claims(string $event): bool
    {
        $isNew = ! isset($this->events[$event]);
        $this->events[$event] = true;

        return $isNew;
    }

    public function hasOneWithoutTenants(): bool
    {
        return array_any($this->panels, fn (array $panel): bool => ! $panel[0]);
    }

    /** The settings of the first panel that keeps webhooks of the same kind, a tenant's or the application's. */
    public function of(?string $tenant): Webhooks
    {
        $panel = array_find($this->panels, fn (array $panel): bool => $panel[0] === ($tenant !== null)) ?? $this->panels[0] ?? null;

        return $panel[1] ?? throw new LogicException('No panel has the Webhooks plugin.');
    }
}
