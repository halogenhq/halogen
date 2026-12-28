<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\PostResource;
use App\Models\Post;
use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Facades\Auth;

/** @extends Action<Post, ChangeAuthorInput> */
final class ChangeAuthor extends Action
{
    public function ability(): string
    {
        return 'changeAuthor';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Change author'))
            ->pastLabel(__('Changed the author'))
            ->icon(Icon::UserPen)
            // An admin who hands a leaver's posts over invites their successor first.
            ->schema(ChangeAuthorInput::class, fn (Columns $input, Columns $post): array => [
                Select::relationship($post->user->name)->label(__('New author'))->required()->createOptionForm(),
            ])
            ->fillUsing(fn (Post $post): ChangeAuthorInput => new ChangeAuthorInput($post->user_id))
            ->modalHeading(__('Change author'))
            ->modalDescription(__('The new author can edit, publish and delete it'))
            ->modalSubmitActionLabel(__('Change author'))
            ->modalIcon(Icon::UserPen)
            ->modalWidth(Width::Md)
            ->rateLimit(Limit::perMinute(5));
    }

    public function handle(Post $post, ChangeAuthorInput $input): ActionResult
    {
        $author = User::query()->findOrFail($input->user_id);
        abort_if($post->user_id === $author->id, 409, __(':name already writes this post', ['name' => $author->name]));
        $post->forceFill(['user_id' => $author->id])->save();

        if (! $author->is(Auth::user())) {
            PostResource::about($post, Notification::make(fn (): string => __('A post is yours'))->icon(Icon::UserPen))->sendToDatabase($author);
        }

        return ActionResult::success(__('Author changed'));
    }
}
