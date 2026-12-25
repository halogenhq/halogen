<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ErrorChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'error'];

    public function __construct(public string $errorText) {}
}
