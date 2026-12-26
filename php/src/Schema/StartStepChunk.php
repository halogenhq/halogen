<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StartStepChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'start-step'];
}
