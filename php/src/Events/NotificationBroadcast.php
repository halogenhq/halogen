<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Schema\BroadcastEvent;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;

/** A toast that `Notification::broadcast()` sent to the open pages of one user. */
final readonly class NotificationBroadcast implements ShouldBroadcast, ShouldDispatchAfterCommit, ShouldRescue
{
    /** @param array<string, mixed> $message */
    public function __construct(public string $channel, public array $message) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel($this->channel);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::HalogenNotification->value;
    }

    /** @return array<string, mixed> */
    public function broadcastWith(): array
    {
        return $this->message;
    }
}
