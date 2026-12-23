<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\Stage;
use App\Models\Post;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Post> */
final class PublishSelected extends BulkAction
{
    protected string $model = Post::class;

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
            ->modalDescription(__('Readers see the selected posts that are ready at once.'))
            ->deselectRecordsAfterCompletion()
            ->rateLimit(Limit::perMinute(10))
            ->visibleUsing(fn (Post $post): bool => ! $post->published)
            ->requiresVersion();
    }

    public function handle(Model $record, Input $input): void
    {
        if ($record->stage !== Stage::Ready) {
            throw new Skip(__('not ready'));
        }
        $record->forceFill(['published' => true, 'published_at' => now(), 'lock_version' => $record->lock_version + 1])->save();
    }
}
