<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\Stage;
use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, NoInput> */
final class SubmitForReview extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'submitForReview';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Submit for review'))
            ->pastLabel(__('Submitted it for review'))
            ->requiresConfirmation()
            ->modalDescriptionUsing(fn (Post $post): string => __('The editors review “:title” before it\'s published.', ['title' => $post->title]));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['stage' => Stage::InReview])->save();

        return ActionResult::notify(Notification::make(__('Sent for review.'))->body($record->title)->status(Status::Success));
    }
}
