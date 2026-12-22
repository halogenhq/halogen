<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class CollaborationSync extends WireObject
{
    public function __construct(public ?string $update) {}
}
