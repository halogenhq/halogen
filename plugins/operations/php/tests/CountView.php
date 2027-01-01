<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

/** Runs for every view of a page, so the finished jobs leave it out. */
final class CountView implements ShouldQueue
{
    use Queueable;

    public function handle(): void {}
}
