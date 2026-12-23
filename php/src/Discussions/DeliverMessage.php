<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueueAfterCommit;
use Illuminate\Foundation\Queue\Queueable;

/**
 * Tells one user of a message, under the bell.
 *
 * @internal
 */
final class DeliverMessage implements ShouldBeEncrypted, ShouldQueueAfterCommit
{
    use Queueable;

    public function __construct(public readonly Delivery $delivery) {}

    public function handle(Deliveries $deliveries): void
    {
        $deliveries->store($this->delivery);
    }
}
