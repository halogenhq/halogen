<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Events\QueuedActionStarted;
use Illuminate\Bus\Batchable;
use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\InteractsWithQueue;
use SensitiveParameter;
use Throwable;

/**
 * One job of a queued action's run. It runs once: a second try would run its records again.
 *
 * @internal
 */
final class RunAction implements ShouldBeEncrypted, ShouldQueue
{
    use Batchable, InteractsWithQueue, Queueable;

    public int $tries = 1;

    // A run that an earlier release queued has none.
    private ?QueuedActionStarted $started = null;

    /**
     * @param  list<string>  $keys  The route keys of its records.
     * @param  array<string>  $versions  Those of the records as the list or the page showed them, by key.
     * @param  array<mixed>  $input  What the browser sent of the modal.
     */
    public function __construct(
        private readonly ActionRun $run,
        private readonly int $chunk,
        private readonly array $keys,
        private readonly array $versions,
        #[SensitiveParameter] private readonly array $input,
        public int $timeout,
        ?QueuedActionStarted $started = null,
    ) {
        $this->started = $started;
    }

    public function handle(ActionQueue $actions): void
    {
        $batch = $this->batch();
        // Every job of a run that is over has run, and `queue:retry` can still hand one out.
        if ($batch === null || $batch->cancelled() || $batch->pendingJobs <= $batch->failedJobs) {
            return;
        }
        try {
            $actions->run($this->run, $this->chunk, $this->keys, $this->versions, $this->input, $this->started);
        } catch (Throwable $failure) {
            report($failure);
            // Thrown, it would fail the request of the `sync` connection.
            $this->fail($failure);
        }
    }
}
