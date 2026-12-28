<?php

declare(strict_types=1);

namespace Halogen\Runs;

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

    public function __construct(private readonly ActionRun $run, private readonly bool $isCancelled) {}

    /** @return list<object> A job that meets the lock of another try comes back past its end, since that worker may have died. */
    public function middleware(): array
    {
        return [(new WithoutOverlapping($this->run->id))->releaseAfter($this->timeout)->expireAfter($this->timeout)];
    }

    public function handle(ActionQueue $actions): void
    {
        $actions->finish($this->run, $this->isCancelled);
    }
}
