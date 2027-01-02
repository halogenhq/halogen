<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\CommentResource;
use App\Models\Comment;
use App\Models\Post;
use Halogen\Action\UrlAction;

final class AddComment
{
    // As when a reader sends their comment by email and a moderator files it.
    public static function link(): UrlAction
    {
        return UrlAction::make('Add comment')
            ->label(__('Add comment'))
            ->urlUsing(fn (Post $post): string => CommentResource::createUrl(['fill' => ['post_id' => $post->id]]))
            ->visibleFor('create', Comment::class);
    }
}
