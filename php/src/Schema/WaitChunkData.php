<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class WaitChunkData extends WireObject
{
    public function __construct(public int $seconds) {}
}
