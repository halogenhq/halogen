<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\Stage;
use App\Models\Post;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Skip;
use Illuminate\Cache\RateLimiting\Limit;

/** @extends BulkAction<Post> */
final class PublishSelected extends BulkAction
{
    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Publish'))
            ->pastLabel(__('Published'))
            ->requiresConfirmation()
            ->modalDescription(__('Only posts that are ready are published'))
            ->deselectRecordsAfterCompletion()
            ->rateLimit(Limit::perMinute(10))
            ->visibleUsing(fn (Post $post): bool => ! $post->published)
            ->requiresVersion();
    }

    public function handle(Post $post): void
    {
        if ($post->stage !== Stage::Ready) {
            throw new Skip(__('not ready'));
        }
        $post->forceFill(['published' => true, 'published_at' => now(), 'lock_version' => $post->lock_version + 1])->save();
    }
}
