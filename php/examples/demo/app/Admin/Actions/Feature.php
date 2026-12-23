<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, NoInput> */
final class Feature extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'feature';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Feature'))
            ->labelUsing(fn (Post $post): string => $post->featured ? __('Unfeature') : __('Feature'))
            ->iconUsing(fn (Post $post): Icon => $post->featured ? Icon::PinOff : Icon::Pin)
            ->colorUsing(fn (Post $post): Color => $post->featured ? Color::Gray : Color::Primary)
            ->authorizationNotification()
            ->authorizationMessage(__('An editor features posts on the home page.'))
            ->visibleUsing(fn (Post $post): bool => $post->published || $post->featured);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['featured' => ! $record->featured])->save();

        return ActionResult::success($record->featured ? __('Featured on the home page.') : __('Taken off the home page.'));
    }
}
