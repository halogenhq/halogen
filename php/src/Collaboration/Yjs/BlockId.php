<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/** @internal */
final readonly class BlockId
{
    public function __construct(public int $client, public int $clock) {}
}
