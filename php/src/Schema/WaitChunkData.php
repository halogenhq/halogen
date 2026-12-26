<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class WaitChunkData extends WireObject
{
    public function __construct(public int $seconds) {}
}
