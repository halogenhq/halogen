<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextDeltaChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'text-delta'];

    public function __construct(
        public string $delta,
        public string $id,
    ) {}
}
