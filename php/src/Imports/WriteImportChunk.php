<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Transfers\StopsOnRefusal;
use Illuminate\Bus\Batchable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

/** @internal */
final class WriteImportChunk implements ShouldQueue
{
    use Batchable, Queueable, StopsOnRefusal;

    public int $tries = 3;

    public int $backoff = 30;

    public function __construct(private readonly ImportRun $run, private readonly int $at) {}

    public function handle(ImportQueue $imports): void
    {
        if (! $this->batch()?->cancelled()) {
            $this->attempt(fn () => $imports->write($this->run, $this->at));
        }
    }
}
