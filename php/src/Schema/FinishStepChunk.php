<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class FinishStepChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'finish-step'];
}
