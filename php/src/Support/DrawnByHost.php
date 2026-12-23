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
}
