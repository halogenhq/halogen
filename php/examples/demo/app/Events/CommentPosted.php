<?php

declare(strict_types=1);

namespace App\Events;

use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Broadcasting\ShouldRescue;

/** A reader wrote a comment on the website, which waits for a moderator. */
final readonly class CommentPosted implements ShouldBroadcast, ShouldRescue
{
    /** @param string $publication The title's slug. */
    public function __construct(public string $publication, public int $comment) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel("comments.{$this->publication}");
    }

    public function broadcastAs(): string
    {
        return 'CommentPosted';
    }

    /** @return array{comment: int} */
    public function broadcastWith(): array
    {
        return ['comment' => $this->comment];
    }
}
