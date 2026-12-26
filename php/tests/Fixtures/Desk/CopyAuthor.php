<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends Action<Post, CopyAuthorInput> */
final class CopyAuthor extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->accessSelectedRecords(CopyAuthorInput::class, fn (Columns $input): Column => $input->posts);
    }

    public function handle(Post $record, CopyAuthorInput $input): ActionResult
    {
        return ActionResult::success('To '.json_encode($input->posts));
    }
}
