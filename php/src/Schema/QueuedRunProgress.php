<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueuedRunProgress extends WireObject
{
    public function __construct(public string $id) {}
}
