<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class StepStartMessagePart extends WireObject implements ConversationPart
{
    protected const array TAGS = ['type' => 'step-start'];
}
