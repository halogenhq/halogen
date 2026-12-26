<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MultiFactorChallengeInputCode extends WireObject implements MultiFactorChallengeInput
{
    protected const array TAGS = ['type' => 'code'];

    public function __construct(public int $length) {}
}
