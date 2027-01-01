<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Events\QueuedActionStarted;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\Middleware\WithoutOverlapping;

/**
 * Tells the user how the run went. The batch's callback runs once and its failure is only logged, so it queues this.
 *
 * @internal
 */
final class FinishAction implements ShouldQueue
{
    use Queueable;

    public int $tries = 3;

    public int $backoff = 30;

    public int $timeout = 60;

    // A run that an earlier release queued has none.
    private ?QueuedActionStarted $started = null;

    public function __construct(private readonly ActionRun $run, private readonly bool $isCancelled, ?QueuedActionStarted $started = null)
    {
        $this->started = $started;
    }

    /** @return list<object> A job that meets the lock of another try comes back past its end, since that worker may have died. */
    public function middleware(): array
    {
        return [(new WithoutOverlapping($this->run->id))->releaseAfter($this->timeout)->expireAfter($this->timeout)];
    }

    public function handle(ActionQueue $actions): void
    {
        $actions->finish($this->run, $this->isCancelled, $this->started);
    }
}
