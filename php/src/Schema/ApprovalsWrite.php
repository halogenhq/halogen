<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ApprovalsWrite extends WireObject
{
    /** @param  list<ApprovalAnswer>  $answers */
    public function __construct(
        public array $answers,
    ) {}
}
