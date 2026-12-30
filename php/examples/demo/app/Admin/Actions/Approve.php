<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Comment, NoInput> */
final class Approve extends Action
{
    use Moderation;

    public function definition(Definition $action): Definition
    {
        return $this->moderates($action, CommentStatus::Approved)
            ->label(__('Approve'))
            ->pastLabel(__('Approved'))
            ->icon(Icon::Check)
            ->color(Color::Success)
            ->tooltip(__('Show on the website'))
            ->requiresConfirmation()
            ->modalHeadingUsing(fn (Comment $comment): string => __("Approve :author's comment?", ['author' => $comment->author_name]))
            ->content(fn (Columns $comment): Infolist => Infolist::make([
                TextEntry::make($comment->body)->markdown()->hiddenLabel(),
                TextEntry::make($comment->created_at)->label(__('Posted'))->since(),
            ]))
            ->modalSubmitActionLabel(__('Approve'))
            ->modalIcon(Icon::Check)
            ->modalIconColor(Color::Success)
            ->keyBindings(KeyBinding::make(Key::A))
            ->requiresVersion();
    }

    public function handle(Comment $comment): ActionResult
    {
        $this->moderate($comment, CommentStatus::Approved);

        return ActionResult::success(__('Comment approved'));
    }
}
