<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Comment, NoInput> */
final class MarkAsSpam extends Action
{
    use Moderation;

    protected string $model = Comment::class;

    public function definition(Definition $action): Definition
    {
        return $this->moderates($action, CommentStatus::Spam)
            ->label(__('Mark as spam'))
            ->pastLabel(__('Marked as spam'))
            ->icon(Icon::ShieldX)
            ->color(Color::Warning)
            ->tooltip(__('Hide from the website as spam'))
            ->authorizationTooltip()
            ->requiresVersion();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $this->moderate($record, CommentStatus::Spam);

        return ActionResult::success(__('Comment marked as spam'));
    }
}
