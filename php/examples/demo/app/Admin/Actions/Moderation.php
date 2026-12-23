<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;

/** What each of a moderator's decisions shares, on one comment and on a selection. */
trait Moderation
{
    protected string $model = Comment::class;

    public function ability(): string
    {
        return 'update';
    }

    /**
     * @param  Definition<Comment, NoInput>  $action
     * @return Definition<Comment, NoInput>
     */
    private function moderates(Definition $action, CommentStatus $status): Definition
    {
        return $action
            ->visibleUsing(fn (Comment $comment): bool => $comment->status !== $status)
            ->optimistic(fn (Columns $comment): RowPatch => RowPatch::make()->set($comment->status, $status));
    }

    /** It counts as a save, so an edit form opened before it is stale. */
    private function moderate(Comment $comment, CommentStatus $status): void
    {
        $comment->forceFill(['status' => $status, 'lock_version' => $comment->lock_version + 1])->save();
    }
}
