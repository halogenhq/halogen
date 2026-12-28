<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Transfers\StopsOnRefusal;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\Middleware\WithoutOverlapping;

/** @internal */
final class FinishImport implements ShouldQueue
{
    use Queueable, StopsOnRefusal;

    public int $tries = 3;

    public int $backoff = 30;

    public int $timeout = 60;

    public function __construct(private readonly ImportRun $run) {}

    /** @return list<object> */
    public function middleware(): array
    {
        return [(new WithoutOverlapping($this->run->id))->releaseAfter($this->timeout)->expireAfter($this->timeout)];
    }

    public function handle(ImportQueue $imports): void
    {
        $this->attempt(fn () => $imports->finish($this->run));
    }

    public function failed(): void
    {
        app(ImportQueue::class)->fail($this->run);
    }
}
