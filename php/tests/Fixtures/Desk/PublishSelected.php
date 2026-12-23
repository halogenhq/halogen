<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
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
            ->visibleUsing(fn (Post $post): bool => $post->status !== Status::Published)
            ->deselectRecordsAfterCompletion();
    }

    public function handle(Model $record, Input $input): void
    {
        if ($record->title === 'Skipped') {
            throw new Skip('Already in print.');
        }
        $record->forceFill(['status' => Status::Published])->save();
        if ($record->title === 'Failing') {
            throw new Fail('The feed is down.');
        }
    }
}
