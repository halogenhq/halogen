<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextEndChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'text-end'];

    public function __construct(public string $id) {}
}
