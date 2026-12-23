<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Transfers\StopsOnRefusal;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\Middleware\WithoutOverlapping;

/** @internal */
final class FinishExport implements ShouldQueue
{
    use Queueable, StopsOnRefusal;

    public int $tries = 3;

    public int $backoff = 30;

    public int $timeout;

    public function __construct(private readonly ExportRun $run)
    {
        $this->timeout = $run->timeout;
    }

    /** @return list<object> A connection that hands the job out again after its `retry_after` gets no second file. */
    public function middleware(): array
    {
        return [(new WithoutOverlapping($this->run->id))->dontRelease()->expireAfter($this->timeout)];
    }

    public function handle(ExportQueue $exports): void
    {
        $this->attempt(fn () => $exports->finish($this->run));
    }

    public function failed(): void
    {
        app(ExportQueue::class)->fail($this->run);
    }
}
