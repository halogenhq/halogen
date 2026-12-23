<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * What a component of an asset module draws.
 *
 * @internal
 */
interface DrawnByHost
{
    public string $component { get; }

    /** @var array<string, mixed> The same for every record. */
    public array $props { get; }
}
