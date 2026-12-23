<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueueAfterCommit;
use Illuminate\Foundation\Queue\Queueable;

/** Emails one user what the bell told them of a message, where the panel has `discussionMail()` and they may still read it. */
final class SendDiscussionEmail implements ShouldBeEncrypted, ShouldQueueAfterCommit
{
    use Queueable;

    public int $tries = 3;

    /** @var list<int> */
    public array $backoff = [10, 60];

    /** @internal */
    public function __construct(public readonly Delivery $delivery) {}

    public function handle(Deliveries $deliveries): void
    {
        $deliveries->mail($this->delivery);
    }
}
