<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Container\Attributes\Singleton;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Log\Context\Events\ContextHydrated;

/**
 * Gives a queued job of the host's the panel of the request that dispatched it.
 *
 * @internal
 */
#[Singleton]
final class CarriedPanel
{
    private bool $isGiven = false;

    public function __construct(private readonly Application $app, private readonly Panels $panels) {}

    public function handle(ContextHydrated $event): void
    {
        if ($this->isGiven) {
            $this->app->forgetInstance(PanelDefinition::class);
            PanelServices::forget($this->app);
            $this->isGiven = false;
        }
        $id = $event->context->getHidden(CurrentPanel::CONTEXT);
        $panel = is_string($id) ? array_find($this->panels->all(), fn (PanelDefinition $panel): bool => $panel->id === $id) : null;
        // The `sync` connection runs a job within the request, which has its own.
        if ($panel !== null && ! $this->app->bound(PanelDefinition::class)) {
            $this->app->instance(PanelDefinition::class, $panel);
            PanelServices::forget($this->app);
            $this->isGiven = true;
        }
    }
}
