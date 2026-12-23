<?php

declare(strict_types=1);

namespace App\Events;

use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/** An issue on its way to its readers reached another percent of them. */
final readonly class IssueReachedReaders implements ShouldBroadcast, ShouldRescue
{
    /** @param string $publication The title's slug. */
    public function __construct(public string $publication, public int $issue) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel("issues.{$this->publication}");
    }

    public function broadcastAs(): string
    {
        return 'IssueReachedReaders';
    }

    /** @return array{issue: int} */
    public function broadcastWith(): array
    {
        return ['issue' => $this->issue];
    }
}
