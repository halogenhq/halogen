<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Http\BulkOutcome;

/**
 * The part of a queued bulk action that a job runs.
 *
 * @internal
 */
final readonly class QueuedChunk
{
    /** @param string $run The ID that the records of one run share in its events. */
    public function __construct(public string $run, public BulkOutcome $outcome, private ChunkOutcome $kept) {}

    public function advance(string $next): void
    {
        $this->kept->advance($this->outcome, $next);
    }
}
