<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Transfers\StopsOnRefusal;
use Illuminate\Bus\Batchable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

/** @internal */
final class PlanExport implements ShouldQueue
{
    use Batchable, Queueable, StopsOnRefusal;

    public int $tries = 3;

    public int $backoff = 30;

    public int $timeout;

    public function __construct(private readonly ExportRun $run)
    {
        $this->timeout = $run->timeout;
    }

    public function handle(ExportQueue $exports): void
    {
        $batch = $this->batch();
        if ($batch !== null && ! $batch->cancelled()) {
            $this->attempt(fn () => $exports->plan($this->run, $batch));
        }
    }
}
