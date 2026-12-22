<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class MultiFactorChallengeInputPasskey extends WireObject implements MultiFactorChallengeInput
{
    protected const array TAGS = ['type' => 'passkey'];
}
