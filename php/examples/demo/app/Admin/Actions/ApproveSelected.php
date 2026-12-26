<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;

/** @extends BulkAction<Comment> */
final class ApproveSelected extends BulkAction
{
    use Moderation;

    public function definition(Definition $action): Definition
    {
        return $this->moderates($action, CommentStatus::Approved)->label(__('Approve'))->pastLabel(__('Approved'));
    }

    public function handle(Comment $comment): void
    {
        $this->moderate($comment, CommentStatus::Approved);
    }
}
