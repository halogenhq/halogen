<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Halogen\Schema\BroadcastEvent;
use Illuminate\Broadcasting\InteractsWithSockets;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/**
 * A badge of the sidebar may have changed. It names no resource, since its channel is everybody's in the panel.
 *
 * @internal
 */
final class NavigationChanged implements ShouldBroadcast, ShouldRescue
{
    use InteractsWithSockets;

    public function __construct(public readonly string $channel) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel($this->channel);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::HalogenNavigationBadges->value;
    }

    /** @return array{} */
    public function broadcastWith(): array
    {
        return [];
    }
}
