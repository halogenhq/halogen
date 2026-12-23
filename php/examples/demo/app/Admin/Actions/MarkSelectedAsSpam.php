<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Comment> */
final class MarkSelectedAsSpam extends BulkAction
{
    use Moderation;

    protected string $model = Comment::class;

    public function definition(Definition $action): Definition
    {
        return $this->moderates($action, CommentStatus::Spam)->label(__('Mark as spam'))->pastLabel(__('Marked as spam'));
    }

    public function handle(Model $record, Input $input): void
    {
        $this->moderate($record, CommentStatus::Spam);
    }
}
