<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Illuminate\Contracts\Console\Kernel;
use Illuminate\Queue\Failed\FailedJobProviderInterface;
use Illuminate\Support\Facades\Cache;

/** Queues a failed job again as `queue:retry` does, with all its tries, and forgets the failure. */
final readonly class Retries
{
    public function __construct(private FailedJobProviderInterface $failer, private Kernel $artisan) {}

    /**
     * Whether the job was queued. One that another request retries at the same time, or that is gone, isn't: the command
     * finds and forgets a job in two steps, between which a second retry would run its work twice.
     */
    public function retry(string $id): bool
    {
        return (bool) Cache::lock("halogen-operations.retry.{$id}", 60)->get(function () use ($id): bool {
            if ($this->failer->find($id) === null) {
                return false;
            }
            $this->artisan->call('queue:retry', ['id' => [$id]]);

            return true;
        });
    }
}
