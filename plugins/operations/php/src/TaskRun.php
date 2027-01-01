<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Halogen\Action\Input;

/** A run of a task. */
final readonly class TaskRun implements Input
{
    public function __construct(
        public RunOutcome $outcome,
        public ?CarbonImmutable $started_at,
        public ?string $took,
        public ?string $started_by,
    ) {}
}
