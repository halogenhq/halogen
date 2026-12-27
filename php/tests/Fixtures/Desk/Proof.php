<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, NoInput> */
final class Proof extends Action implements FooterAction
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads();
    }

    public function handle(Post $record): ActionResult
    {
        return ActionResult::download(response()->streamDownload(fn () => print $record->title, 'proof.txt'));
    }

    public function fillFrom(Model $record, Input $parent): NoInput
    {
        return new NoInput;
    }
}
