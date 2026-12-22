<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class MultiFactorChallengeProvider extends WireObject
{
    public function __construct(
        public string $id,
        public MultiFactorChallengeInput $input,
        public string $label,
    ) {}
}
