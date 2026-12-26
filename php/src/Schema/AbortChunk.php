<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AbortChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'abort'];

    public function __construct(public string|Absent $reason = Absent::Property) {}
}
