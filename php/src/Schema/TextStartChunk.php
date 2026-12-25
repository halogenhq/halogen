<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextStartChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'text-start'];

    public function __construct(public string $id) {}
}
