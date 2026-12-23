<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Schema\BroadcastEvent;
use Illuminate\Broadcasting\InteractsWithSockets;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/**
 * A message of a discussion that was posted, edited or deleted. It holds the message's ID alone, since everybody on the
 * channel hears it.
 */
final class DiscussionChanged implements ShouldBroadcast, ShouldRescue
{
    use InteractsWithSockets;

    public function __construct(public readonly string $channel, public readonly string $message) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel($this->channel);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::DiscussionChanged->value;
    }

    /** @return array{message: string} */
    public function broadcastWith(): array
    {
        return ['message' => $this->message];
    }
}
