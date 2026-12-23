<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Collaboration\Yjs\Update;
use Halogen\Schema\BroadcastEvent;
use Halogen\Schema\CollaborationUpdated;
use Illuminate\Broadcasting\InteractsWithSockets;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcastNow;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/**
 * An update of a document, or word of one that is too long to send, which each browser then fetches.
 *
 * @internal
 */
final class DraftChanged implements ShouldBroadcastNow, ShouldRescue
{
    use InteractsWithSockets;

    // Reverb refuses a request over 10,000 bytes, and base64 makes a third more of these.
    private const int BYTES = 6_000;

    public function __construct(public readonly string $channel, public readonly CollaborationUpdated $updated) {}

    public static function of(string $channel, Update $update): self
    {
        $bytes = $update->encode();

        return new self($channel, new CollaborationUpdated(strlen($bytes) <= self::BYTES ? base64_encode($bytes) : null));
    }

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel($this->channel);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::HalogenCollaboration->value;
    }

    /** @return array{update: string|null} */
    public function broadcastWith(): array
    {
        return ['update' => $this->updated->update];
    }
}
