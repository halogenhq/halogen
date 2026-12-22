<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class CollaborationAccepted extends WireObject
{
    public function __construct(public bool $accepted) {}
}
