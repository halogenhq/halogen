<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, CopyAuthorInput> */
final class CopyAuthor extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->accessSelectedRecords(CopyAuthorInput::class, fn (Columns $input): Column => $input->posts);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        return ActionResult::success('To '.json_encode($input->posts));
    }
}
