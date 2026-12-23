<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Transfers\StopsOnRefusal;
use Illuminate\Bus\Batchable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

/** @internal */
final class WriteExportPart implements ShouldQueue
{
    use Batchable, Queueable, StopsOnRefusal;

    public int $tries = 3;

    public int $backoff = 30;

    /** @param list<int|string> $keys */
    public function __construct(private readonly ExportRun $run, private readonly int $at, private readonly array $keys) {}

    public function handle(ExportQueue $exports): void
    {
        if (! $this->batch()?->cancelled()) {
            $this->attempt(fn () => $exports->write($this->run, $this->at, $this->keys));
        }
    }
}
