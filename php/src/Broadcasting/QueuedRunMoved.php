<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Halogen\Schema\BroadcastEvent;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcastNow;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/**
 * A queued run of the user's is further. The worker sends it itself: on the queue it would wait behind the run's own jobs.
 *
 * @internal
 */
final readonly class QueuedRunMoved implements ShouldBroadcastNow, ShouldRescue
{
    public function __construct(public string $channel, public string $id) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel($this->channel);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::HalogenQueuedRun->value;
    }

    /** @return array{id: string} */
    public function broadcastWith(): array
    {
        return ['id' => $this->id];
    }
}
