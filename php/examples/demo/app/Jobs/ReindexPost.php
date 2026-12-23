<?php

declare(strict_types=1);

namespace App\Jobs;

use App\Admin\PostResource;
use App\Models\Post;
use App\Models\User;
use Halogen\ActivityLog\ActivityLog;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Queue\Attributes\DeleteWhenMissingModels;

/** Puts a saved post into the website's search, which the post's history shows under whoever saved it. */
#[DeleteWhenMissingModels]
final class ReindexPost implements ShouldQueue
{
    use Queueable;

    public function __construct(public readonly Post $post, public readonly ?User $actor) {}

    public function handle(ActivityLog $activity): void
    {
        $activity->record('reindexed', PostResource::class, $this->post, $this->actor?->id, $this->post->publication, 'admin');
    }
}
