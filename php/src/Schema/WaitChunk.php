<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class WaitChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['transient' => true, 'type' => 'data-wait'];

    public function __construct(public WaitChunkData $data) {}
}
