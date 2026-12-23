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
        if ($this->batch()?->cancelled()) {
            return;
        }
        $this->attempt(function () use ($exports): void {
            foreach (array_chunk($exports->plan($this->run), 50) as $parts) {
                $this->batch()?->add($parts);
            }
        });
    }
}
