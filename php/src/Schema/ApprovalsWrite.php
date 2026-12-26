<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ApprovalsWrite extends WireObject
{
    /** @param  list<ApprovalAnswer>  $answers */
    public function __construct(
        public array $answers,
    ) {}
}
