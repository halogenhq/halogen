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

    /** @param bool $hasFailed Whether the user hears that there is no file. */
    public function __construct(private readonly ExportRun $run, private readonly bool $hasFailed = false)
    {
        $this->timeout = $run->timeout;
    }

    /** @return list<object> A job that meets the lock of another try comes back past its end, since that worker may have died. */
    public function middleware(): array
    {
        $key = $this->hasFailed ? "{$this->run->id}:failed" : $this->run->id;

        return [(new WithoutOverlapping($key))->releaseAfter($this->timeout)->expireAfter($this->timeout)];
    }

    public function handle(ExportQueue $exports): void
    {
        $this->attempt(fn () => $this->hasFailed ? $exports->fail($this->run) : $exports->finish($this->run));
    }

    public function failed(): void
    {
        if (! $this->hasFailed) {
            self::dispatch($this->run, hasFailed: true);
        }
    }
}
