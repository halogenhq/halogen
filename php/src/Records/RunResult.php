<?php

declare(strict_types=1);

namespace Halogen\Records;

/** What a run did, or the batch that does it. */
final readonly class RunResult
{
    /**
     * @internal
     *
     * @param  list<RunOutcome>  $outcomes  One for each record. None for a run on no record, and for a queued one.
     * @param  mixed  $data  What the action's `ActionResult` gives a program.
     * @param  string|null  $batch  Of a queued action's jobs, which `Bus::findBatch()` finds.
     */
    public function __construct(public array $outcomes, public mixed $data = null, public ?string $batch = null) {}
}
