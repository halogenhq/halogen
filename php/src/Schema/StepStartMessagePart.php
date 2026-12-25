<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StepStartMessagePart extends WireObject implements ConversationPart
{
    protected const array TAGS = ['type' => 'step-start'];
}
