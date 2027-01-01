<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\RevealedValues;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\URL;

/**
 * Makes a signed link to an unpublished post that works for a week, which its writer sends to whoever they interviewed to
 * check their quotes. The link shows once, in a dialog that copies it, and no log keeps it: whoever holds it reads the post.
 *
 * @extends Action<Post, NoInput>
 */
final class SharePreview extends Action
{
    public function ability(): string
    {
        return 'sharePreview';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Share preview'))
            ->pastLabel(__('Shared a preview'))
            ->icon(Icon::Link)
            ->visibleUsing(fn (Post $post): bool => ! $post->published)
            ->reveals();
    }

    public function handle(Post $post): ActionResult
    {
        return ActionResult::reveal(
            RevealedValues::make(__('Preview link'))
                ->description(__('Anyone with the link can read the post for a week'))
                ->value(__('Link'), URL::temporarySignedRoute('posts.preview', now()->addWeek(), ['post' => $post])),
        );
    }
}
