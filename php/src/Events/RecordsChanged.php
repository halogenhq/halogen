<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Broadcasting\Channels;
use Halogen\Schema\BroadcastEvent;
use Illuminate\Broadcasting\InteractsWithSockets;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/**
 * What a panel with `broadcasting()` tells the open pages of a write: which records it changed, and who did. It holds no
 * value of a record, since everybody on the channel hears it.
 */
final class RecordsChanged implements ShouldBroadcast, ShouldRescue
{
    use InteractsWithSockets;

    /**
     * @param  string  $panel  Its path, such as `/admin`.
     * @param  string|null  $tenant  The tenant's part of the URL.
     * @param  string  $resource  Its slug.
     * @param  non-empty-list<int|string>  $keys  The records' primary keys, a hundred at most.
     */
    public function __construct(
        public readonly string $panel,
        public readonly ?string $tenant,
        public readonly string $resource,
        public readonly array $keys,
        public readonly int|string $actor,
        public readonly bool $deleted,
    ) {}

    /** @return list<PrivateChannel> The list's, and each record's. */
    public function broadcastOn(): array
    {
        $channels = Channels::under($this->panel, $this->tenant);
        $names = $channels === null ? [] : array_values(array_filter([$channels->resource($this->resource), ...array_map(fn (int|string $key): ?string => $channels->record($this->resource, $key), $this->keys)]));

        return array_map(fn (string $name): PrivateChannel => new PrivateChannel($name), $names);
    }

    public function broadcastAs(): string
    {
        return BroadcastEvent::RecordsChanged->value;
    }

    /** @return array<string, mixed> */
    public function broadcastWith(): array
    {
        return ['panel' => $this->panel, 'tenant' => $this->tenant, 'resource' => $this->resource, 'keys' => $this->keys, 'actor' => $this->actor, 'deleted' => $this->deleted];
    }
}
