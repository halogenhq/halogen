<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

/**
 * A tool that reads the application's panels, which the agent changes while the server runs.
 *
 * @internal
 */
abstract class PanelTool extends DevTool
{
    /**
     * @param  array<string, string>  $arguments
     * @return array<string, mixed>
     *
     * @throws Refusal
     */
    abstract protected function read(DevelopedPanels $panels, array $arguments): array;

    final protected function answer(array $arguments): array
    {
        return app()->bound(FreshProcess::class)
            ? app(FreshProcess::class)->answer(static::class, $arguments)
            : $this->read(app(DevelopedPanels::class), $arguments);
    }
}
